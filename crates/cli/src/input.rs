use super::{
    output::{Rich, Show, Style},
    paths::Rules,
    plain::{Answer, Plain},
};
use memmap2::Mmap;
use std::os::windows::fs::{FileExt, MetadataExt, OpenOptionsExt};
use std::{
    fs::{File, read_dir},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{Mutex, mpsc},
    thread,
};

pub fn parallelism(cpus: usize, directory: bool, len: u64) -> usize {
    if directory {
        cpus.clamp(1, 24)
    } else {
        cpus.min((len / (4 * 1024 * 1024)) as usize).clamp(1, 8)
    }
}

pub(crate) fn collect(
    path: &Path,
    files: &mut impl FnMut(PathBuf, &std::fs::Metadata) -> io::Result<()>,
) -> io::Result<()> {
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
            files(entry.path(), &meta)?;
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

pub enum Search {
    Native(Box<Plain>),
    Rich(Box<Rich>),
    Files,
}

impl Search {
    pub fn compile(
        options: &super::flags::Options,
        backend: engine::Backend,
        strategy: engine::Strategy,
    ) -> io::Result<Self> {
        if options.files {
            Ok(Self::Files)
        } else if let Some(pattern) = options.pattern() {
            let query = engine::Query::new(&pattern, backend, strategy)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
            Ok(Self::Native(Box::new(Plain {
                query,
                binary: options.binary,
                style: options.style.clone(),
            })))
        } else {
            let rich =
                Rich::new(options).map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
            Ok(Self::Rich(Box::new(rich)))
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Schedule {
    Static,
    Queue,
    Walk,
    Feed,
}

pub fn schedule(
    workers: usize,
    filter: &super::paths::Filter,
    search: &Search,
    style: &Style,
) -> Schedule {
    if matches!(search, Search::Files) || style.show == Show::Quiet {
        Schedule::Walk
    } else if workers > 1 && filter.no_ignore {
        Schedule::Queue
    } else if (2..=8).contains(&workers) && filter.globs.is_empty() && filter.types.is_empty() {
        Schedule::Feed
    } else {
        Schedule::Walk
    }
}

pub struct Job<'a> {
    pub search: Search,
    pub style: &'a Style,
    pub rules: Rules<'a>,
    pub size: usize,
    pub workers: usize,
    pub auto: bool,
    pub schedule: Schedule,
    pub mapping: bool,
}

struct Scratch {
    bytes: Vec<u8>,
    rich: Option<grep_searcher::Searcher>,
}

struct ResultFile {
    path: PathBuf,
    hit: bool,
    bytes: Vec<u8>,
}

impl Job<'_> {
    fn scratch(&self) -> Scratch {
        match &self.search {
            Search::Native(_) => Scratch {
                bytes: vec![0; self.size],
                rich: None,
            },
            Search::Rich(rich) => Scratch {
                bytes: vec![],
                rich: Some(rich.worker()),
            },
            Search::Files => Scratch {
                bytes: vec![],
                rich: None,
            },
        }
    }

    fn search_stream(
        &self,
        path: &Path,
        explicit: bool,
        reader: impl Read,
        scratch: &mut Scratch,
        out: &mut impl Write,
    ) -> io::Result<bool> {
        match &self.search {
            Search::Native(plan) => {
                let prefix = plan.prefix(path);
                let reply = plan.stream(
                    reader,
                    &mut scratch.bytes,
                    prefix.as_bytes(),
                    explicit,
                    0,
                    out,
                )?;
                plan.finish(reply, path, out)
            }
            Search::Rich(rich) => {
                rich.stream(scratch.rich.as_mut().unwrap(), path, explicit, reader, out)
            }
            Search::Files => unreachable!(),
        }
    }

    fn filtered(&self, path: PathBuf, scratch: &mut Scratch) -> io::Result<Option<ResultFile>> {
        let mut bytes = Vec::new();
        let hit = if matches!(self.search, Search::Files) {
            self.style.file(&path, &mut bytes)?;
            true
        } else {
            self.search_stream(&path, false, File::open(&path)?, scratch, &mut bytes)?
        };
        Ok(
            (hit || (!bytes.is_empty() && matches!(self.search, Search::Rich(_))))
                .then_some(ResultFile { path, hit, bytes }),
        )
    }

    fn batch(&self, paths: impl Iterator<Item = PathBuf>) -> io::Result<Vec<ResultFile>> {
        let mut results = vec![];
        let mut scratch = self.scratch();
        for path in paths {
            if let Some(record) = self.filtered(path, &mut scratch)? {
                let done = record.hit && self.style.show == Show::Quiet;
                results.push(record);
                if done {
                    break;
                }
            }
        }
        Ok(results)
    }

    fn walk(&self, root: &Path) -> io::Result<Vec<ResultFile>> {
        let walker = self
            .rules
            .builder(root)?
            .threads(self.workers)
            .build_parallel();
        let (tx, rx) = mpsc::channel();
        walker.run(|| {
            let mut scratch = self.scratch();
            let tx = &tx;
            Box::new(move |entry| {
                use ignore::WalkState::{Continue, Quit};
                let result = self.rules.regular(entry).and_then(|path| match path {
                    None => Ok(None),
                    Some(p) => self.filtered(p, &mut scratch),
                });
                match result {
                    Ok(None) => Continue,
                    Ok(Some(record)) => {
                        let stop = record.hit && self.style.show == Show::Quiet;
                        if tx.send(Ok(record)).is_err() || stop {
                            Quit
                        } else {
                            Continue
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Err(e));
                        Quit
                    }
                }
            })
        });
        drop(tx);
        let mut rows = rx.into_iter().collect::<io::Result<Vec<ResultFile>>>()?;
        rows.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        Ok(rows)
    }

    fn queue(&self, root: &Path) -> io::Result<Vec<ResultFile>> {
        let (tx, rx) = mpsc::channel::<PathBuf>();
        let queue = Mutex::new(rx);
        let consume = || self.batch(std::iter::from_fn(|| queue.lock().ok()?.recv().ok()));
        let mut results = thread::scope(move |scope| -> io::Result<_> {
            let mut workers = Vec::new();
            for _ in 1..self.workers {
                workers.push(thread::Builder::new().spawn_scoped(scope, consume)?);
            }
            if self.schedule == Schedule::Feed {
                let errors = Mutex::new(None);
                self.rules
                    .builder(root)?
                    .threads(1)
                    .build_parallel()
                    .run(|| {
                        Box::new(|entry| {
                            use ignore::WalkState::{Continue, Quit};
                            match self.rules.regular(entry) {
                                Ok(Some(path)) => {
                                    if tx.send(path).is_ok() {
                                        Continue
                                    } else {
                                        Quit
                                    }
                                }
                                Ok(None) => Continue,
                                Err(e) => {
                                    *errors.lock().unwrap() = Some(e);
                                    Quit
                                }
                            }
                        })
                    });
                if let Some(e) = errors.into_inner().unwrap() {
                    return Err(e);
                }
            } else {
                self.rules.walk(root, |path| {
                    tx.send(path)
                        .map_err(|_| io::Error::other("worker queue closed"))
                })?;
            }
            drop(tx);
            let mut results = consume()?;
            for worker in workers {
                results.extend(
                    worker
                        .join()
                        .map_err(|_| io::Error::other("worker failed"))??,
                );
            }
            Ok(results)
        })?;
        results.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        Ok(results)
    }

    fn directory(&self, root: &Path, out: &mut impl Write, printed: &mut bool) -> io::Result<bool> {
        let mut hit = false;
        let mut deliver = |result: ResultFile| -> io::Result<()> {
            hit |= result.hit;
            if !result.bytes.is_empty() {
                if *printed {
                    self.style.between(out)?;
                }
                out.write_all(&result.bytes)?;
                *printed = true;
            }
            Ok(())
        };
        if self.schedule == Schedule::Walk || self.schedule == Schedule::Feed && self.workers == 1 {
            for result in self.walk(root)? {
                deliver(result)?;
            }
            return Ok(hit);
        }
        if self.schedule != Schedule::Static
            && self.workers > 1
            && !matches!(self.search, Search::Files)
        {
            for result in self.queue(root)? {
                deliver(result)?;
            }
            return Ok(hit);
        }
        let mut paths = vec![];
        self.rules.walk(root, |p| {
            paths.push(p);
            Ok(())
        })?;
        paths.sort_unstable();
        if self.workers == 1 || paths.len() < 2 || matches!(self.search, Search::Files) {
            let mut scratch = self.scratch();
            for path in paths {
                if let Some(record) = self.filtered(path, &mut scratch)? {
                    let done = record.hit && self.style.show == Show::Quiet;
                    deliver(record)?;
                    if done {
                        break;
                    }
                }
            }
        } else {
            thread::scope(|scope| -> io::Result<()> {
                let mut workers = vec![];
                for chunk in paths.chunks(paths.len().div_ceil(self.workers)) {
                    workers.push(
                        thread::Builder::new()
                            .spawn_scoped(scope, move || self.batch(chunk.iter().cloned()))?,
                    );
                }
                for worker in workers {
                    for result in worker
                        .join()
                        .map_err(|_| io::Error::other("worker failed"))??
                    {
                        deliver(result)?;
                    }
                }
                Ok(())
            })?;
        }
        Ok(hit)
    }

    fn parallel(
        &self,
        plan: &Plain,
        file: &File,
        path: &Path,
        out: &mut impl Write,
    ) -> io::Result<bool> {
        let len = file.metadata()?.len();
        let parts = ranges(file, len, self.workers)?;
        let prefix = plan.prefix(path);
        let chunks = thread::scope(|scope| -> io::Result<Vec<_>> {
            let mut handles = Vec::new();
            for (start, end) in parts {
                let prefix = prefix.as_bytes();
                handles.push(thread::Builder::new().spawn_scoped(scope, move || {
                    let mut reader = File::open(path)?;
                    reader.seek(SeekFrom::Start(start))?;
                    let mut bytes = Vec::new();
                    let answer = plan.stream(
                        reader.take(end - start),
                        &mut vec![0; self.size],
                        prefix,
                        true,
                        start,
                        &mut bytes,
                    )?;
                    Ok::<_, io::Error>((answer, bytes))
                })?);
            }
            handles
                .into_iter()
                .map(|h| h.join().map_err(|_| io::Error::other("worker failed"))?)
                .collect()
        })?;
        let mut reply = Answer::default();
        for (part, _) in &chunks {
            reply.count += part.count;
            reply.nul = reply.nul.or(part.nul);
        }
        if reply.nul.is_none() {
            for (_, bytes) in chunks {
                out.write_all(&bytes)?;
            }
        }
        plan.finish(reply, path, out)
    }

    fn single(&self, path: &Path, out: &mut impl Write) -> io::Result<bool> {
        if matches!(self.search, Search::Files) {
            if path == Path::new("-") {
                self.style.file(Path::new("<stdin>"), out)?;
            } else {
                path.metadata()?;
                self.style.file(path, out)?;
            }
            return Ok(true);
        }
        if path == Path::new("-") {
            if self.mapping {
                return Err(io::Error::other("--mmap needs one file"));
            }
            return self.search_stream(
                Path::new("<stdin>"),
                true,
                io::stdin().lock(),
                &mut self.scratch(),
                out,
            );
        }
        let split =
            self.workers > 1 && !self.style.numbered && matches!(self.search, Search::Native(_));
        if self.mapping || split {
            let file = match File::options().read(true).share_mode(1).open(path) {
                Err(e)
                    if self.auto
                        && !self.mapping
                        && e.raw_os_error()
                            == Some(
                                windows_sys::Win32::Foundation::ERROR_SHARING_VIOLATION as i32,
                            ) =>
                {
                    return self.search_stream(
                        path,
                        true,
                        File::open(path)?,
                        &mut self.scratch(),
                        out,
                    );
                }
                other => other?,
            };
            if !file.metadata()?.is_file() {
                return Err(io::Error::other("expected regular file"));
            }
            if self.mapping {
                if self.workers != 1 {
                    return Err(io::Error::other("--mmap requires -j1"));
                }
                if file.metadata()?.len() == 0 {
                    return self.search_stream(path, true, io::empty(), &mut self.scratch(), out);
                }
                let map = unsafe { Mmap::map(&file) }?;
                if let Search::Native(plan) = &self.search {
                    let reply = plan.slice(&map, plan.prefix(path).as_bytes(), out)?;
                    return plan.finish(reply, path, out);
                }
                return self.search_stream(path, true, &map[..], &mut self.scratch(), out);
            }
            if let Search::Native(plan) = &self.search {
                return self.parallel(plan, &file, path, out);
            }
        }
        let file = File::options()
            .read(true)
            .custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_SEQUENTIAL_SCAN)
            .open(path)?;
        self.search_stream(path, true, file, &mut self.scratch(), out)
    }

    pub fn run(&self, paths: &[std::ffi::OsString], out: &mut impl Write) -> io::Result<bool> {
        if self.mapping && (paths.len() != 1 || Path::new(&paths[0]).is_dir()) {
            return Err(io::Error::other("--mmap needs one file"));
        }
        let mut hit = false;
        let mut printed = false;
        let mut error = None;
        for name in paths {
            let path = Path::new(name);
            let result = if path.is_dir() {
                self.directory(path, out, &mut printed)
            } else if self.style.separate() && paths.len() > 1 {
                let mut bytes = vec![];
                let found = self.single(path, &mut bytes)?;
                if !bytes.is_empty() {
                    if printed {
                        self.style.between(out)?;
                    }
                    out.write_all(&bytes)?;
                    printed = true;
                }
                Ok(found)
            } else {
                self.single(path, out)
            };
            match result {
                Ok(found) => hit |= found,
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => return Err(e),
                Err(e) => {
                    error = Some(io::Error::new(e.kind(), format!("{}: {e}", path.display())))
                }
            }
            if hit && self.style.show == Show::Quiet {
                return Ok(true);
            }
        }
        if let Search::Rich(rich) = &self.search {
            rich.finish(out)?;
        }
        if let Some(err) = error {
            return Err(err);
        }
        Ok(hit)
    }
}
#[test]
fn worker_budget() {
    assert_eq!(parallelism(64, true, 0), 24);
    assert_eq!(parallelism(2, true, 0), 2);
    assert_eq!(parallelism(24, false, 8 * 1024 * 1024 - 1), 1);
    assert_eq!(parallelism(24, false, 8 * 1024 * 1024), 2);
    assert_eq!(parallelism(1, false, 1 << 30), 1);
    assert_eq!(parallelism(24, false, 1 << 30), 8);
}
