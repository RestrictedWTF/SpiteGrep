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
    Tree(super::tree::Options),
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
    Tree(Box<super::tree::Tree>),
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
            Mode::Tree(options) => super::tree::Tree::open(path, options)
                .map(Box::new)
                .map(Self::Tree),
        }
    }
}
fn chunk(out: &mut ipc::Sink<'_>, pending: &mut Vec<u8>) -> io::Result<()> {
    if !pending.is_empty() {
        out(pending, None)?;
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

pub(super) struct Queries {
    backend: Backend,
    strategy: Strategy,
    capacity: usize,
    queries: VecDeque<(String, Arc<Query>)>,
}

impl Queries {
    pub(super) fn new(backend: Backend, strategy: Strategy, capacity: usize) -> Self {
        Self {
            backend,
            strategy,
            capacity,
            queries: VecDeque::new(),
        }
    }
    pub(super) fn get(&mut self, pattern: &str) -> io::Result<&Arc<Query>> {
        let queries = &mut self.queries;
        if let Some(i) = queries.iter().position(|(key, _)| key == pattern) {
            let hit = queries.remove(i).unwrap();
            queries.push_front(hit);
        } else {
            let q = Query::new(pattern, self.backend, self.strategy)
                .map_err(|_| io::Error::other("invalid regex"))?;
            if queries.len() == self.capacity {
                queries.pop_back();
            }
            queries.push_front((pattern.to_owned(), Arc::new(q)));
        }

        Ok(&queries[0].1)
    }
}

pub struct Session<'a> {
    path: &'a Path,
    mode: Mode,
    source: Option<Source>,
    queries: Queries,
    buf: Vec<u8>,
    pending: Vec<u8>,
}

impl<'a> Session<'a> {
    pub fn open(
        path: &'a Path,
        mode: Mode,
        backend: Backend,
        strategy: Strategy,
        size: usize,
        capacity: usize,
    ) -> io::Result<Self> {
        let source = Some(Source::open(path, mode)?);
        let buf = if matches!(mode, Mode::Live) {
            vec![0; size]
        } else {
            vec![]
        };
        Ok(Self {
            path,
            mode,
            source,
            queries: Queries::new(backend, strategy, capacity),
            buf,
            pending: Vec::with_capacity(128 * 1024),
        })
    }

    pub fn events(&self) -> io::Result<Vec<std::os::windows::io::OwnedHandle>> {
        match &self.source {
            Some(Source::Tree(tree)) => tree.events(),
            _ => Ok(vec![]),
        }
    }
    pub fn idle(&mut self, interrupted: &dyn Fn() -> bool) -> io::Result<u64> {
        match &mut self.source {
            Some(Source::Tree(tree)) => tree.idle(interrupted),
            _ => Err(io::Error::other("tree unavailable")),
        }
    }
    fn refresh(&mut self, path: Option<&str>) -> io::Result<(usize, usize, u64)> {
        match &mut self.source {
            Some(Source::Tree(tree)) => tree.refresh(path.map(Path::new)),
            _ => Err(io::Error::other("expected an active tree snapshot")),
        }
    }

    pub fn serve(&mut self, input: impl BufRead, out: &mut impl Write) -> io::Result<()> {
        writeln!(out, "ready")?;
        out.flush()?;
        for line in input.lines() {
            let line = line?;
            match line.as_str() {
                "quit" => break,
                "layout" => match &self.source {
                    Some(Source::Tree(tree)) => writeln!(out, "{}", tree.layout())?,
                    _ => writeln!(out, "error\texpected an active tree")?,
                },
                "release" => {
                    self.source = None;
                    writeln!(out, "released")?;
                }
                "reload" => {
                    drop(self.source.take());
                    match Source::open(self.path, self.mode) {
                        Ok(next) => {
                            self.source = Some(next);
                            writeln!(out, "ready")?;
                        }
                        Err(e) => answer(Err(e), out)?,
                    }
                }
                cmd if cmd == "refresh" || cmd.starts_with("refresh\t") => {
                    match self.refresh(cmd.strip_prefix("refresh\t")) {
                        Ok((loaded, removed, bytes)) => {
                            writeln!(out, "refreshed\t{loaded}\t{removed}\t{bytes}")?
                        }
                        Err(e) => answer(Err(e), out)?,
                    }
                }
                cmd => self.respond(cmd, out)?,
            }
            out.flush()?;
        }
        Ok(())
    }

    pub fn respond(&mut self, request: &str, out: &mut impl Write) -> io::Result<()> {
        let result = self.search(request, &mut |bytes, patch| {
            ipc::slices(bytes, patch.as_ref())
                .into_iter()
                .try_for_each(|part| ipc::frames(out, part))
        });
        answer(result, out)
    }

    pub fn search(&mut self, request: &str, out: &mut ipc::Sink<'_>) -> io::Result<u64> {
        let request = if let Some(cmd) = request.strip_prefix("auto\t") {
            match &mut self.source {
                Some(Source::Tree(tree)) => tree.automatic()?,
                _ => return Err(io::Error::other("expected an active tree snapshot")),
            }
            cmd
        } else if let Some(rest) = request.strip_prefix("changed\t") {
            let (path, cmd) = rest
                .split_once('\t')
                .ok_or_else(|| io::Error::other("expected file and query"))?;
            self.refresh(Some(path))?;
            cmd
        } else {
            request
        };
        if let Some(update) = request.strip_prefix("blocks-v1\t") {
            let (base, pattern) = update
                .split_once('\t')
                .ok_or_else(|| io::Error::other("missing update pattern"))?;
            let base = base.parse().map_err(io::Error::other)?;
            let Some(Source::Tree(tree)) = &mut self.source else {
                return Err(io::Error::other("line updates require a tree"));
            };
            return tree.update_lines(self.queries.get(pattern)?, base, out);
        }
        let (op, pattern) = request
            .split_once('\t')
            .filter(|(op, _)| matches!(*op, "count" | "lines"))
            .ok_or_else(|| io::Error::other("unknown command"))?;
        let src = self
            .source
            .as_mut()
            .ok_or_else(|| io::Error::other("reload required"))?;
        let q = self.queries.get(pattern)?;
        let count = op == "count";
        let pending = &mut self.pending;
        pending.clear();
        let mut emit = |s: &[u8]| {
            pending.extend_from_slice(s);
            pending.push(b'\n');
            if pending.len() >= 128 * 1024 {
                chunk(out, pending)?;
            }
            Ok(())
        };
        let n = match src {
            Source::Tree(tree) => return tree.search(q, count, out),
            Source::Mapped(m) if count => q.count(m.data()),
            Source::Mapped(m) => q.search(m.data(), &mut emit),
            Source::Live => File::open(self.path).and_then(|file| {
                if count {
                    q.buffered::<true>(file, &mut self.buf, |_| Ok(()))
                } else {
                    q.buffered::<false>(file, &mut self.buf, &mut emit)
                }
            }),
        }?;
        chunk(out, pending)?;
        Ok(n)
    }
}

pub fn client(
    mut channel: ipc::Channel,
    input: impl BufRead,
    out: &mut impl Write,
) -> io::Result<()> {
    writeln!(out, "ready")?;
    out.flush()?;
    for line in input.lines() {
        let line = line?;
        if line == "quit" {
            break;
        }
        let result = if line.starts_with("lines\t") || line.starts_with("count\t") {
            match channel.request(&format!("auto\t{line}")) {
                Ok(reply) => {
                    ipc::frames(out, reply.bytes)?;
                    Ok(reply.matches)
                }
                Err(e) => Err(e),
            }
        } else {
            Err(io::Error::other("expected count or lines"))
        };
        answer(result, out)?;
        out.flush()?;
    }
    Ok(())
}
