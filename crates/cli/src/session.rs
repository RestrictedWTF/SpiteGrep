use engine::{Backend, Query, Strategy};
use memmap2::Mmap;
use std::{
    collections::VecDeque,
    fs::File,
    io::{self, BufRead, Write},
    os::windows::fs::OpenOptionsExt,
    path::Path,
    sync::Arc,
};

#[derive(Clone, Copy)]
pub enum Mode {
    Live,
    Mapped,
    Tree { workers: usize, mapping: bool },
}

pub struct Mapping {
    bytes: Option<Mmap>,
    _guard: File,
}

impl Mapping {
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = File::options().read(true).share_mode(1).open(path)?;
        let meta = file.metadata()?;
        if !meta.is_file() {
            return Err(io::Error::other("expected regular file"));
        }
        let bytes = if meta.len() == 0 {
            None
        } else {
            Some(unsafe { Mmap::map(&file) }?)
        };
        Ok(Self {
            bytes,
            _guard: file,
        })
    }

    pub fn data(&self) -> &[u8] {
        self.bytes.as_deref().unwrap_or_default()
    }
}

enum Source {
    Mapped(Mapping),
    Live,
    Tree(super::tree::Tree),
}

impl Source {
    fn open(path: &Path, mode: Mode) -> io::Result<Self> {
        match mode {
            Mode::Live => {
                if !File::open(path)?.metadata()?.is_file() {
                    return Err(io::Error::other("expected regular file"));
                }
                Ok(Self::Live)
            }
            Mode::Mapped => Mapping::open(path).map(Self::Mapped),
            Mode::Tree { workers, mapping } => {
                super::tree::Tree::open(path, workers, mapping).map(Self::Tree)
            }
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
    mode: Mode,
    backend: Backend,
    strategy: Strategy,
    size: usize,
    input: impl BufRead,
    out: &mut impl Write,
) -> io::Result<()> {
    let mut source = Some(Source::open(path, mode)?);
    let mut queries = VecDeque::<(String, Arc<Query>)>::new();
    let mut buf = if matches!(mode, Mode::Live) {
        vec![0; size]
    } else {
        vec![]
    };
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
                match Source::open(path, mode) {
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
                let Some(src) = &mut source else {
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
                    queries.push_front((pattern.to_owned(), Arc::new(q)));
                }
                let q = &queries[0].1;
                let count = op == "count";
                pending.clear();
                let mut emit = |s: &[u8]| {
                    pending.extend_from_slice(s);
                    pending.push(b'\n');
                    if pending.len() >= 128 * 1024 {
                        chunk(out, &mut pending)?;
                    }
                    Ok(())
                };
                let result = match src {
                    Source::Tree(tree) => tree.search(q, count, |bytes| {
                        for part in bytes.chunks(128 * 1024) {
                            writeln!(out, "data\t{}", part.len())?;
                            out.write_all(part)?;
                        }
                        Ok(())
                    }),
                    Source::Mapped(m) if count => q.count(m.data()),
                    Source::Mapped(m) => q.search(m.data(), &mut emit),
                    Source::Live => File::open(path).and_then(|file| {
                        if count {
                            q.buffered::<true>(file, &mut buf, |_| Ok(()))
                        } else {
                            q.buffered::<false>(file, &mut buf, &mut emit)
                        }
                    }),
                };
                if result.is_ok() {
                    chunk(out, &mut pending)?;
                }
                answer(result, out)?;
            }
        }
        out.flush()?;
    }
    Ok(())
}
