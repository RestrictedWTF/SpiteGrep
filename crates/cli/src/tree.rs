use super::{
    input::collect,
    results::{Part, ResultSet, Results},
    session::Mapping,
    watch::{Changes, Watch},
};
use engine::Query;
use std::{
    fs::{self, File, Metadata},
    io::{self, Read, Write},
    ops::Range,
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
};

enum Contents {
    Owned(Vec<u8>),
    Mapped(Mapping),
}

struct Document {
    prefix: String,
    contents: Contents,
}

impl Document {
    fn read(path: &Path, mut bytes: Vec<u8>) -> io::Result<(Self, Stamp)> {
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        let mut file = File::options()
            .read(true)
            .share_mode(1)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)?;
        let meta = file.metadata()?;
        if !meta.is_file() || meta.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("expected a regular file, use refresh"));
        }
        let stamp = Stamp::from(&meta);
        bytes.resize(stamp.len.try_into().map_err(io::Error::other)?, 0);
        file.read_exact(&mut bytes)?;
        if Stamp::from(&file.metadata()?) != stamp {
            return Err(io::Error::other(
                "file changed while loading, retry refresh",
            ));
        }
        Ok((
            Self {
                prefix: format!("{}:", path.display()),
                contents: Contents::Owned(bytes),
            },
            stamp,
        ))
    }

    fn load(path: &Path, stamp: Stamp, mapping: bool) -> io::Result<Self> {
        if mapping {
            return Ok(Self {
                prefix: format!("{}:", path.display()),
                contents: Contents::Mapped(Mapping::open(path)?),
            });
        }
        let (document, loaded) = Self::read(path, vec![])?;
        if loaded != stamp {
            return Err(io::Error::other(
                "file changed while loading, retry refresh",
            ));
        }
        Ok(document)
    }

    fn search(&self, query: &Arc<Query>, count: bool, out: &mut Vec<u8>) -> io::Result<u64> {
        let bytes = match &self.contents {
            Contents::Owned(v) => v.as_slice(),
            Contents::Mapped(m) => m.data(),
        };
        if count {
            let n = query.count(bytes)?;
            if n != 0 {
                writeln!(out, "{}{n}", self.prefix)?;
            }
            Ok(n)
        } else {
            query.search(bytes, |line| {
                out.extend_from_slice(self.prefix.as_bytes());
                out.extend_from_slice(line);
                out.push(b'\n');
                Ok(())
            })
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Stamp {
    len: u64,
    created: u64,
    modified: u64,
}

impl From<&Metadata> for Stamp {
    fn from(m: &Metadata) -> Self {
        Self {
            len: m.len(),
            created: m.creation_time(),
            modified: m.last_write_time(),
        }
    }
}

#[derive(Clone)]
struct Entry {
    path: PathBuf,
    stamp: Stamp,
    document: Arc<Document>,
}

type Files = Vec<(PathBuf, Stamp)>;

fn reparse(path: &Path) -> io::Result<bool> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_REPARSE_POINT, GetFileAttributesW, INVALID_FILE_ATTRIBUTES,
    };
    let mut name = path.as_os_str().encode_wide().collect::<Vec<_>>();
    if name.len() >= 248 || name.contains(&0) {
        return Ok(
            fs::symlink_metadata(path)?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0,
        );
    }
    name.push(0);
    let attrs = unsafe { GetFileAttributesW(name.as_ptr()) };
    if attrs == INVALID_FILE_ATTRIBUTES {
        return Err(io::Error::last_os_error());
    }
    Ok(attrs & FILE_ATTRIBUTE_REPARSE_POINT != 0)
}

fn inventory(root: &Path) -> io::Result<Files> {
    let mut files = vec![];
    collect(root, &mut |p, m| {
        files.push((p, Stamp::from(m)));
        Ok(())
    })?;
    files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

fn partition(
    lengths: impl Iterator<Item = u64>,
    workers: usize,
    balanced: bool,
) -> Vec<Range<usize>> {
    let mut prefix = vec![0u64];
    for n in lengths {
        prefix.push(prefix.last().unwrap() + n);
    }
    let len = prefix.len() - 1;
    let count = workers.min(len);
    if count == 0 {
        return vec![];
    }
    if !balanced || prefix[len] == 0 {
        let size = len.div_ceil(count);
        return (0..len)
            .step_by(size)
            .map(|i| i..len.min(i + size))
            .collect();
    }
    let mut start = 0;
    let mut ranges = Vec::with_capacity(count);
    for cut in 1..count {
        let target = (prefix[len] as u128 * cut as u128 / count as u128) as u64;
        let upper = len - (count - cut);
        let mut end = prefix
            .partition_point(|&x| x < target)
            .clamp(start + 1, upper);
        if end > start + 1 && prefix[end - 1].abs_diff(target) < prefix[end].abs_diff(target) {
            end -= 1;
        }
        ranges.push(start..end);
        start = end;
    }
    ranges.push(start..len);
    ranges
}

struct Request {
    docs: Arc<Vec<Entry>>,
    range: Range<usize>,
    query: Arc<Query>,
    count: bool,
    capture: bool,
    out: Vec<u8>,
}

type Reply = io::Result<(u64, Vec<u8>, Vec<Part>)>;

struct Worker {
    requests: Option<Sender<Request>>,
    replies: Receiver<Reply>,
    handle: Option<JoinHandle<()>>,
    buffer: Vec<u8>,
}

fn closed() -> io::Error {
    io::Error::other("tree worker disconnected")
}

impl Worker {
    fn start() -> io::Result<Self> {
        let (requests, rx) = mpsc::channel::<Request>();
        let (tx, replies) = mpsc::channel::<Reply>();
        let handle = thread::Builder::new().spawn(move || {
            for Request {
                docs,
                mut range,
                query,
                count,
                capture,
                mut out,
            } in rx
            {
                out.clear();
                let mut parts = vec![];
                let n = range.try_fold(0u64, |n, index| -> io::Result<_> {
                    let matches = docs[index].document.search(&query, count, &mut out)?;
                    if capture && matches != 0 {
                        parts.push(Part {
                            index,
                            matches,
                            end: out.len(),
                        });
                    }
                    Ok(n + matches)
                });
                drop(docs);
                if tx.send(n.map(|n| (n, out, parts))).is_err() {
                    break;
                }
            }
        })?;
        Ok(Self {
            requests: Some(requests),
            replies,
            handle: Some(handle),
            buffer: vec![],
        })
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        drop(self.requests.take());
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

#[derive(Clone, Copy)]
pub struct Options {
    pub workers: usize,
    pub mapping: bool,
    pub balanced: bool,
    pub counts: bool,
    pub lines: bool,
    pub limit: usize,
    pub watch: bool,
}

pub struct Tree {
    root: PathBuf,
    options: Options,
    watch: Option<Watch>,
    pending: Changes,
    results: Results,
    scratch: Vec<u8>,
    spare: Vec<Vec<u8>>,
    pool: Vec<Worker>,
    docs: Arc<Vec<Entry>>,
    ranges: Vec<Range<usize>>,
}

impl Tree {
    pub fn open(root: &Path, options: Options) -> io::Result<Self> {
        let Options {
            workers,
            mapping,
            balanced,
            ..
        } = options;
        let watch = options.watch.then(|| Watch::open(root)).transpose()?;
        let files = inventory(root)?;
        let ranges = partition(files.iter().map(|e| e.1.len), workers, balanced);
        let docs = thread::scope(|scope| -> io::Result<Vec<Entry>> {
            let mut jobs = vec![];
            for range in &ranges {
                let group = &files[range.clone()];
                jobs.push(thread::Builder::new().spawn_scoped(scope, move || {
                    group
                        .iter()
                        .map(|(path, stamp)| {
                            Ok(Entry {
                                document: Arc::new(Document::load(path, *stamp, mapping)?),
                                path: path.clone(),
                                stamp: *stamp,
                            })
                        })
                        .collect::<io::Result<Vec<_>>>()
                })?);
            }
            let mut docs = Vec::with_capacity(files.len());
            for job in jobs {
                docs.extend(job.join().map_err(|_| closed())??);
            }
            Ok(docs)
        })?;
        let pool = (0..ranges.len())
            .map(|_| Worker::start())
            .collect::<io::Result<_>>()?;
        Ok(Self {
            root: root.into(),
            options,
            watch,
            pending: Changes::default(),
            results: Results::default(),
            scratch: vec![],
            spare: vec![],
            pool,
            docs: Arc::new(docs),
            ranges,
        })
    }

    fn ranges(&self, docs: &[Entry]) -> Vec<Range<usize>> {
        partition(
            docs.iter().map(|e| e.stamp.len),
            self.options.workers,
            self.options.balanced,
        )
    }

    pub fn automatic(&mut self) -> io::Result<()> {
        if let Some(watch) = self.watch.as_mut() {
            if let Err(e) = watch.drain(&mut self.pending) {
                eprintln!("spitegrep: watch failed ({e}), switching to metadata refresh");
                self.watch = None;
                self.pending.lost = true;
            }
        } else if !self.pending.lost {
            return self.refresh(None).map(drop);
        }
        if self.pending.lost || !self.pending.paths.is_empty() {
            let changes = std::mem::take(&mut self.pending);
            if let Err(e) = self.apply(&changes) {
                self.pending = changes;
                return Err(e);
            }
        }
        Ok(())
    }

    fn apply(&mut self, changes: &Changes) -> io::Result<()> {
        if changes.lost {
            return self.reconcile(changes).map(drop);
        }
        let mut known = vec![];
        let mut parents = vec![];
        for path in &changes.paths {
            let full = self.root.join(path);
            match self.docs.binary_search_by(|e| e.path.cmp(&full)) {
                Ok(i) => known.push((i, path.as_path())),
                Err(pos)
                    if self
                        .docs
                        .get(pos)
                        .is_some_and(|e| e.path.starts_with(&full))
                        && !changes.structural.contains(path) =>
                {
                    parents.push(path)
                }
                Err(pos)
                    if changes.structural.contains(path)
                        && !self
                            .docs
                            .get(pos)
                            .is_some_and(|e| e.path.starts_with(&full))
                        && fs::symlink_metadata(&full)
                            .is_err_and(|e| e.kind() == io::ErrorKind::NotFound) => {}
                _ => return self.reconcile(changes).map(drop),
            }
        }
        if !known.is_empty()
            && parents
                .iter()
                .all(|dir| known.iter().any(|(_, path)| path.starts_with(dir)))
        {
            match self.update(&known) {
                Ok(_) => return Ok(()),
                Err(e)
                    if e.raw_os_error()
                        == Some(windows_sys::Win32::Foundation::ERROR_SHARING_VIOLATION as i32) =>
                {
                    return Err(e);
                }
                Err(_) => (),
            }
        }
        self.reconcile(changes).map(drop)
    }

    pub fn refresh(&mut self, known: Option<&Path>) -> io::Result<(usize, usize, u64)> {
        if self.options.mapping {
            return Err(io::Error::other("refresh needs an owned tree snapshot"));
        }
        if let Some(relative) = known {
            let path = self.root.join(relative);
            if relative.as_os_str().is_empty()
                || relative
                    .components()
                    .any(|c| !matches!(c, std::path::Component::Normal(_)))
            {
                return Err(io::Error::other("expected a relative file path"));
            }
            let i = self
                .docs
                .binary_search_by(|e| e.path.cmp(&path))
                .map_err(|_| io::Error::other("unknown file, use refresh"))?;
            return self.update(&[(i, relative)]);
        }
        self.reconcile(&Changes::default())
    }

    fn update(&mut self, known: &[(usize, &Path)]) -> io::Result<(usize, usize, u64)> {
        let mut batch = Vec::with_capacity(known.len());
        let mut resized = false;
        let mut bytes = 0;
        for &(i, relative) in known {
            let mut current = self.root.clone();
            let parent = relative
                .parent()
                .ok_or_else(|| io::Error::other("no parent"))?;
            for part in parent.components() {
                current.push(part);
                if reparse(&current)? {
                    return Err(io::Error::other("reparse point, use refresh"));
                }
            }
            let reusable = self.spare.pop().unwrap_or_default();
            let (doc, stamp) = Document::read(&self.docs[i].path, reusable)?;
            resized |= stamp.len != self.docs[i].stamp.len;
            bytes += stamp.len;
            batch.push((i, Arc::new(doc), stamp));
        }
        let docs = Arc::make_mut(&mut self.docs);
        for (i, document, stamp) in batch {
            let old = std::mem::replace(&mut docs[i].document, document);
            if self.spare.len() < 4
                && let Ok(Document {
                    contents: Contents::Owned(bytes),
                    ..
                }) = Arc::try_unwrap(old)
                && bytes.capacity() <= 1024 * 1024
            {
                self.spare.push(bytes);
            }
            docs[i].stamp = stamp;
            self.results.mark(i);
        }
        if resized {
            self.ranges = self.ranges(&self.docs);
        }
        Ok((known.len(), 0, bytes))
    }

    fn reconcile(&mut self, changes: &Changes) -> io::Result<(usize, usize, u64)> {
        let files = inventory(&self.root)?;
        let mut dirty = vec![];
        let mut next = Vec::with_capacity(files.len());
        let mut loaded = 0;
        let mut bytes = 0;
        let mut retained = 0;
        let mut old = self.docs.iter().peekable();
        for (path, stamp) in files {
            while old.peek().is_some_and(|e| e.path < path) {
                old.next();
            }
            let previous = old.next_if(|e| e.path == path);
            if previous.is_some() {
                retained += 1;
            }
            let document = if let Some(e) = previous.filter(|e| {
                if changes.lost || e.stamp != stamp {
                    return false;
                }
                if changes.paths.is_empty() {
                    return true;
                }
                let relative = path.strip_prefix(&self.root).unwrap();
                !changes.paths.contains(relative)
                    && !relative.ancestors().any(|p| changes.structural.contains(p))
            }) {
                e.document.clone()
            } else {
                let doc = Document::load(&path, stamp, false)?;
                dirty.push(next.len());
                loaded += 1;
                bytes += stamp.len;
                Arc::new(doc)
            };
            next.push(Entry {
                path,
                stamp,
                document,
            });
        }
        let removed = self.docs.len() - retained;
        if loaded != 0 || removed != 0 {
            let ranges = self.ranges(&next);
            while self.pool.len() < ranges.len() {
                self.pool.push(Worker::start()?);
            }
            self.ranges = ranges;
            if changes.lost || removed != 0 || retained != next.len() {
                self.results = Results::default();
            } else {
                for index in dirty {
                    self.results.mark(index);
                }
            }
            self.docs = Arc::new(next);
        }
        Ok((loaded, removed, bytes))
    }

    pub fn layout(&self) -> String {
        let mut output = String::from("layout");
        for range in &self.ranges {
            let bytes = self.docs[range.clone()]
                .iter()
                .map(|e| e.stamp.len)
                .sum::<u64>();
            output.push_str(&format!("\t{}:{bytes}", range.len()));
        }
        output
    }

    pub fn search(
        &mut self,
        q: &Arc<Query>,
        count: bool,
        mut emit: impl FnMut(&[u8], Option<ipc::Patch>) -> io::Result<()>,
    ) -> io::Result<u64> {
        let enabled = if count {
            self.options.counts
        } else {
            self.options.lines
        };
        let limit = self.options.limit;
        if enabled && let Some(mut set) = self.results.take(q, count) {
            let mut fits = true;
            for index in std::mem::take(&mut set.dirty) {
                self.scratch.clear();
                let n = self.docs[index]
                    .document
                    .search(q, count, &mut self.scratch)?;
                if !set.replace(index, n, &self.scratch, limit) {
                    self.scratch = vec![];
                    fits = false;
                    break;
                }
            }
            if fits {
                let patch = set.patch();
                emit(&set.bytes, Some(patch))?;
                let n = set.total;
                self.results.save(set, limit);
                return Ok(n);
            }
        }
        let mut capture = enabled.then(|| ResultSet::new(q, count));
        let mut sent = 0;
        let mut result = Ok(0u64);
        for (worker, range) in self.pool.iter_mut().zip(&self.ranges) {
            let r = Request {
                docs: self.docs.clone(),
                range: range.clone(),
                query: q.clone(),
                count,
                capture: enabled,
                out: std::mem::take(&mut worker.buffer),
            };
            if worker.requests.as_ref().unwrap().send(r).is_err() {
                result = Err(closed());
                break;
            }
            sent += 1;
        }
        for worker in &mut self.pool[..sent] {
            let response = worker.replies.recv().map_err(|_| closed()).and_then(|v| v);
            result = result.and_then(|total| {
                let (n, bytes, parts) = response?;
                if let Some(set) = &mut capture
                    && !set.append(parts, &bytes, limit)
                {
                    capture = None;
                }
                worker.buffer = bytes;
                emit(&worker.buffer, None)?;
                Ok(total + n)
            });
        }
        if result.is_ok()
            && let Some(set) = capture
        {
            self.results.save(set, limit);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::{Backend, Strategy};
    #[test]
    fn lost_events_replace_equal_stamp_and_cached_bytes() {
        let root = std::env::temp_dir().join(format!("b9-lost-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let file = root.join("a");
        fs::write(&file, b"ab\n").unwrap();
        let time = fs::metadata(&file).unwrap().modified().unwrap();
        let mut tree = Tree::open(
            &root,
            Options {
                workers: 1,
                mapping: false,
                balanced: true,
                counts: true,
                lines: true,
                limit: 1024,
                watch: false,
            },
        )
        .unwrap();
        let query = Arc::new(Query::new("a", Backend::default(), Strategy::Auto).unwrap());
        let read = |tree: &mut Tree| {
            let mut out = vec![];
            assert_eq!(
                tree.search(&query, false, |b, _| {
                    out.extend_from_slice(b);
                    Ok(())
                })
                .unwrap(),
                1
            );
            out
        };
        assert!(read(&mut tree).ends_with(b":ab\n"));
        fs::write(&file, b"ac\n").unwrap();
        File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(time)
            .unwrap();
        assert_eq!(tree.refresh(None).unwrap(), (0, 0, 0));
        tree.pending.lost = true;
        tree.automatic().unwrap();
        assert!(read(&mut tree).ends_with(b":ac\n"));
        fs::remove_file(&file).unwrap();
        fs::remove_dir(&root).unwrap();
    }
}
