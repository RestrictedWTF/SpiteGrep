use engine::{Backend, Query, Strategy};
use memmap2::Mmap;
use std::{
    collections::VecDeque,
    fs::File,
    io::{self, BufRead, Write},
    os::windows::fs::OpenOptionsExt,
    path::Path,
};

enum Source {
    Mapped { bytes: Option<Mmap>, _guard: File },
    Live,
}

impl Source {
    fn open(path: &Path, mapping: bool) -> io::Result<Self> {
        let mut options = File::options();
        options.read(true);
        if mapping {
            options.share_mode(1);
        }
        let file = options.open(path)?;
        let meta = file.metadata()?;
        if !meta.is_file() {
            return Err(io::Error::other("expected regular file"));
        }
        if !mapping {
            return Ok(Self::Live);
        }
        let bytes = if meta.len() == 0 {
            None
        } else {
            Some(unsafe { Mmap::map(&file) }?)
        };
        Ok(Self::Mapped {
            bytes,
            _guard: file,
        })
    }

    fn search<const COUNT: bool>(
        &self,
        path: &Path,
        q: &Query,
        buf: &mut Vec<u8>,
        emit: impl FnMut(&[u8]) -> io::Result<()>,
    ) -> io::Result<u64> {
        match self {
            Self::Mapped { bytes, .. } => {
                let data = bytes.as_deref().unwrap_or_default();
                if COUNT {
                    q.count(data)
                } else {
                    q.search(data, emit)
                }
            }
            Self::Live => q.buffered::<COUNT>(File::open(path)?, buf, emit),
        }
    }
}

fn chunk(out: &mut impl Write, pending: &mut Vec<u8>) -> io::Result<()> {
    if !pending.is_empty() {
        writeln!(out, "data\t{}", pending.len())?;
        out.write_all(pending)?;
        pending.clear();
    }
    Ok(())
}

fn answer(result: io::Result<u64>, out: &mut impl Write) -> io::Result<()> {
    match result {
        Ok(n) => writeln!(out, "ok\t{n}"),
        Err(e) => writeln!(
            out,
            "error\t{}",
            e.to_string().replace(['\r', '\n', '\t'], " ")
        ),
    }
}

pub fn serve(
    path: &Path,
    mapping: bool,
    backend: Backend,
    strategy: Strategy,
    size: usize,
    input: impl BufRead,
    out: &mut impl Write,
) -> io::Result<()> {
    let mut source = Some(Source::open(path, mapping)?);
    let mut queries = VecDeque::<(String, Query)>::new();
    let mut buf = if mapping { vec![] } else { vec![0; size] };
    let mut pending = Vec::with_capacity(128 * 1024);
    writeln!(out, "ready")?;
    out.flush()?;
    for request in input.lines() {
        let request = request?;
        match request.as_str() {
            "quit" => break,
            "release" => {
                source = None;
                writeln!(out, "released")?;
            }
            "reload" => {
                drop(source.take());
                match Source::open(path, mapping) {
                    Ok(next) => {
                        source = Some(next);
                        writeln!(out, "ready")?;
                    }
                    Err(e) => answer(Err(e), out)?,
                }
            }
            _ => {
                let Some((op, pattern)) = request
                    .split_once('\t')
                    .filter(|(op, _)| matches!(*op, "count" | "lines"))
                else {
                    writeln!(out, "error\tunknown command")?;
                    out.flush()?;
                    continue;
                };
                let Some(src) = &source else {
                    writeln!(out, "error\treload required")?;
                    out.flush()?;
                    continue;
                };
                if let Some(i) = queries.iter().position(|(key, _)| key == pattern) {
                    let hit = queries.remove(i).unwrap();
                    queries.push_front(hit);
                } else {
                    let Ok(q) = Query::new(pattern, backend, strategy) else {
                        writeln!(out, "error\tinvalid regex")?;
                        out.flush()?;
                        continue;
                    };
                    if queries.len() == 8 {
                        queries.pop_back();
                    }
                    queries.push_front((pattern.to_owned(), q));
                }
                let q = &queries[0].1;
                if op == "count" {
                    answer(src.search::<true>(path, q, &mut buf, |_| Ok(())), out)?;
                } else {
                    pending.clear();
                    let result = src.search::<false>(path, q, &mut buf, |s| {
                        pending.extend_from_slice(s);
                        pending.push(b'\n');
                        if pending.len() >= 128 * 1024 {
                            chunk(out, &mut pending)?;
                        }
                        Ok(())
                    });
                    if result.is_ok() {
                        chunk(out, &mut pending)?;
                    }
                    answer(result, out)?;
                }
            }
        }
        out.flush()?;
    }
    Ok(())
}
