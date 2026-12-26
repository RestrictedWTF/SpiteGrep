use engine::Query;
use memmap2::Mmap;
use std::os::windows::fs::{FileExt, MetadataExt, OpenOptionsExt};
use std::{
    fs::{File, read_dir},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    thread,
};

pub struct Job {
    pub query: Query,
    pub count: bool,
    pub size: usize,
    pub workers: usize,
    pub mapping: bool,
}

fn collect(path: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for result in read_dir(path)? {
        let entry = result?;
        if entry.file_name().as_encoded_bytes().starts_with(b".") {
            continue;
        }
        let meta = entry.metadata()?;
        if meta.file_attributes() & 0x400 != 0 {
            continue;
        }
        if meta.is_dir() {
            collect(&entry.path(), files)?;
        } else if meta.is_file() {
            files.push(entry.path());
        }
    }
    Ok(())
}

fn ranges(file: &File, len: u64, jobs: usize) -> io::Result<Vec<(u64, u64)>> {
    let mut result = vec![];
    let mut start = 0;
    let mut buf = [0; 16384];
    for i in 1..jobs {
        let mut pos = len / jobs as u64 * i as u64;
        if pos <= start {
            continue;
        }
        while pos < len {
            let n = file.seek_read(&mut buf, pos)?;
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            if let Some(at) = memchr::memchr(10, &buf[..n]) {
                pos += at as u64 + 1;
                break;
            }
            pos += n as u64;
        }
        result.push((start, pos));
        start = pos;
    }
    if start < len {
        result.push((start, len));
    }
    Ok(result)
}

fn ordered<T: Send>(
    parts: Vec<T>,
    out: &mut impl Write,
    run: impl Fn(T, &mut Vec<u8>) -> io::Result<u64> + Sync,
) -> io::Result<u64> {
    thread::scope(|scope| {
        let mut handles = vec![];
        let run = &run;
        for part in parts {
            handles.push(thread::Builder::new().spawn_scoped(scope, move || {
                let mut bytes = Vec::new();
                let n = run(part, &mut bytes)?;
                Ok::<_, io::Error>((n, bytes))
            })?);
        }
        let mut total = 0;
        for handle in handles {
            let (n, bytes) = handle
                .join()
                .map_err(|_| io::Error::other("search worker failed"))??;
            out.write_all(&bytes)?;
            total += n;
        }
        Ok(total)
    })
}

impl Job {
    fn stream(
        &self,
        reader: impl Read,
        scratch: &mut Vec<u8>,
        prefix: &[u8],
        out: &mut impl Write,
    ) -> io::Result<u64> {
        if self.count {
            self.query.buffered::<true>(reader, scratch, |_| Ok(()))
        } else {
            self.query.buffered::<false>(reader, scratch, |line| {
                out.write_all(prefix)?;
                out.write_all(line)?;
                out.write_all(b"\n")
            })
        }
    }

    fn files(&self, files: &[PathBuf], out: &mut impl Write) -> io::Result<u64> {
        let mut buf = vec![0; self.size];
        let mut total = 0;
        for path in files {
            let prefix = format!("{}:", path.display());
            let n = self.stream(File::open(path)?, &mut buf, prefix.as_bytes(), out)?;
            if self.count && n != 0 {
                writeln!(out, "{prefix}{n}")?;
            }
            total += n;
        }
        Ok(total)
    }

    pub fn run(&self, path: Option<&Path>, out: &mut impl Write) -> io::Result<u64> {
        let n = if let Some(path) = path {
            if path.is_dir() {
                if self.mapping {
                    return Err(io::Error::other("--mmap needs one file"));
                }
                let mut paths = vec![];
                collect(path, &mut paths)?;
                paths.sort_unstable();
                if self.workers == 1 || paths.len() < 2 {
                    return self.files(&paths, out);
                }
                let chunks = paths.chunks(paths.len().div_ceil(self.workers)).collect();
                return ordered(chunks, out, |chunk, bytes| self.files(chunk, bytes));
            }
            if self.mapping || self.workers > 1 {
                let file = File::options().read(true).share_mode(1).open(path)?;
                let meta = file.metadata()?;
                if !meta.is_file() {
                    return Err(io::Error::other("expected regular file"));
                }
                if meta.len() == 0 {
                    return Ok(0);
                }
                if self.mapping {
                    if self.workers != 1 {
                        return Err(io::Error::other("--mmap requires -j1"));
                    }
                    let map = unsafe { Mmap::map(&file) }?;
                    if self.count {
                        self.query.count(&map)?
                    } else {
                        self.query.search(&map, |line| {
                            out.write_all(line)?;
                            out.write_all(b"\n")
                        })?
                    }
                } else {
                    let chunks = ranges(&file, meta.len(), self.workers)?;
                    ordered(chunks, out, |(start, end), bytes| {
                        let mut reader = File::open(path)?;
                        reader.seek(SeekFrom::Start(start))?;
                        self.stream(
                            reader.take(end - start),
                            &mut vec![0; self.size],
                            b"",
                            bytes,
                        )
                    })?
                }
            } else {
                self.stream(File::open(path)?, &mut vec![0; self.size], b"", out)?
            }
        } else {
            if self.mapping {
                return Err(io::Error::other("--mmap needs one file"));
            }
            self.stream(io::stdin().lock(), &mut vec![0; self.size], b"", out)?
        };
        if self.count && n > 0 {
            writeln!(out, "{n}")?;
        }
        Ok(n)
    }
}
