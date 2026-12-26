use super::{
    blocks,
    input::collect,
    results::{Part, ResultSet, Results},
    session::Mapping,
    watch::{Changes, Watch},
};
use engine::Query;
use std::{
    fs::{self, File, Metadata},
    io::{self, Write},
    ops::Range,
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::{
        Arc, OnceLock,
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
};

enum Contents {
    Owned(Vec<u8>),
    Mapped(Mapping),
}

struct Document {
    signature: OnceLock<engine::Signature>,
    prefix: String,
    contents: Contents,
}

impl Document {
    fn read(path: &Path, bytes: Vec<u8>) -> io::Result<(Self, Stamp)> {
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        let file = File::options()
            .read(true)
            .share_mode(1)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)?;
        Self::read_handle(path, bytes, &file, false)
    }

    fn read_handle(
        path: &Path,
        mut bytes: Vec<u8>,
        file: &File,
        rooted: bool,
    ) -> io::Result<(Self, Stamp)> {
        phase!(Open);
        let stamp = Stamp::query(file, rooted)?;
        phase!(Stat);
        bytes.resize(stamp.len.try_into().map_err(io::Error::other)?, 0);
        use std::os::windows::fs::FileExt;
        let mut done = 0;
        while done < bytes.len() {
            let n = file.seek_read(&mut bytes[done..], done as u64)?;
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            done += n;
        }
        phase!(Read);
        if Stamp::query(file, rooted)? != stamp {
            return Err(io::Error::other(
                "file changed while loading, retry refresh",
            ));
        }
        phase!(Verify);
        Ok((
            Self {
                signature: OnceLock::new(),
                prefix: format!("{}:", path.display()),
                contents: Contents::Owned(bytes),
            },
            stamp,
        ))
    }

    fn load(path: &Path, stamp: Stamp, mapping: bool) -> io::Result<Self> {
        if mapping {
            return Ok(Self {
                signature: OnceLock::new(),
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

    fn bytes(&self) -> &[u8] {
        match &self.contents {
            Contents::Owned(v) => v.as_slice(),
            Contents::Mapped(m) => m.data(),
        }
    }

    fn index(&self) -> &engine::Signature {
        self.signature
            .get_or_init(|| engine::Signature::build(self.bytes()))
    }

    fn search(
        &self,
        bytes: &[u8],
        query: &Arc<Query>,
        count: bool,
        out: &mut Vec<u8>,
    ) -> io::Result<u64> {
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

impl Stamp {
    fn query(file: &File, rooted: bool) -> io::Result<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::{
            Wdk::Storage::FileSystem::{
                FILE_NETWORK_OPEN_INFORMATION, FileNetworkOpenInformation, NtQueryInformationFile,
            },
            Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT},
        };
        if rooted {
            let mut data = FILE_NETWORK_OPEN_INFORMATION::default();
            let mut iosb = Default::default();
            let status = unsafe {
                NtQueryInformationFile(
                    file.as_raw_handle(),
                    &mut iosb,
                    std::ptr::from_mut(&mut data).cast(),
                    size_of_val(&data) as u32,
                    FileNetworkOpenInformation,
                )
            };
            if status == 0
                && iosb.Information >= size_of_val(&data)
                && data.FileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT)
                    == 0
                && data.EndOfFile >= 0
            {
                return Ok(Self {
                    len: data.EndOfFile as u64,
                    created: data.CreationTime as u64,
                    modified: data.LastWriteTime as u64,
                });
            }
        }
        let meta = file.metadata()?;
        if !meta.is_file() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::other("expected a regular file, use refresh"));
        }
        Ok(Self::from(&meta))
    }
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
    if balanced && prefix[len] == 0 {
        return (0..count)
            .map(|i| i * len / count..(i + 1) * len / count)
            .collect();
    }
    if !balanced {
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

fn weights(docs: &[Entry], ranges: &[Range<usize>]) -> Vec<u64> {
    ranges
        .iter()
        .map(|r| docs[r.clone()].iter().map(|e| e.stamp.len).sum())
        .collect()
}

fn stable(ranges: &[Range<usize>], weights: &[u64], length: impl Fn(usize) -> u64) -> bool {
    if ranges.len() < 2 {
        return true;
    }
    let total: u64 = weights.iter().sum();
    if total == 0 {
        return false;
    }
    let len = ranges.last().unwrap().end;
    let count = ranges.len();
    let mut prefix = 0;
    for (i, r) in ranges[..count - 1].iter().enumerate() {
        prefix += weights[i];
        let target = (total as u128 * (i + 1) as u128 / count as u128) as u64;
        let d = prefix.abs_diff(target);
        if r.len() > 1 && (prefix - length(r.end - 1)).abs_diff(target) <= d
            || r.end < len - (count - i - 1) && (prefix + length(r.end)).abs_diff(target) <= d
        {
            return false;
        }
    }
    true
}

struct Request {
    docs: Arc<Vec<Entry>>,
    range: Range<usize>,
    query: Arc<Query>,
    count: bool,
    capture: bool,
    indexed: bool,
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
                indexed,
                mut out,
            } in rx
            {
                out.clear();
                let mut parts = vec![];
                let n = range.try_fold(0u64, |n, index| -> io::Result<_> {
                    if indexed && !docs[index].document.index().candidate(&query) {
                        return Ok(n);
                    }
                    let doc = &docs[index].document;
                    let bytes = doc.bytes();
                    let mut total = n;
                    let mut scan = |slot, data: &[u8]| -> io::Result<()> {
                        let matches = doc.search(data, &query, count, &mut out)?;
                        if capture && matches != 0 {
                            parts.push(Part {
                                index: blocks::key(index, slot),
                                matches,
                                end: out.len(),
                            });
                        }
                        total += matches;
                        Ok(())
                    };
                    if capture && !count {
                        blocks::visit(bytes, blocks::active(bytes), &mut scan)?;
                    } else {
                        scan(0, bytes)?;
                    }
                    Ok(total)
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
    pub index: bool,
    pub counts: bool,
    pub lines: bool,
    pub limit: usize,
    pub watch: bool,
    pub retain: bool,
    pub eager: bool,
}

pub struct Tree {
    root: PathBuf,
    options: Options,
    watch: Option<Watch>,
    pending: Changes,
    handles: Vec<(usize, PathBuf, File)>,
    results: Results,
    scratch: Vec<u8>,
    spare: Vec<(usize, Vec<u8>)>,
    pool: Vec<Worker>,
    docs: Arc<Vec<Entry>>,
    ranges: Vec<Range<usize>>,
    weights: Vec<u64>,
}

impl Tree {
    pub fn open(root: &Path, options: Options) -> io::Result<Self> {
        let Options {
            workers,
            mapping,
            balanced,
            ..
        } = options;
        let watch = options
            .watch
            .then(|| {
                if options.retain {
                    Watch::queued(root, 5)
                } else {
                    Watch::open(root)
                }
            })
            .transpose()?;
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
                            let document = Arc::new(Document::load(path, *stamp, mapping)?);
                            if options.index {
                                document.index();
                            }
                            Ok(Entry {
                                document,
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
            handles: vec![],
            results: Results::default(),
            scratch: vec![],
            spare: vec![],
            pool,
            weights: weights(&docs, &ranges),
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

    pub fn events(&self) -> io::Result<Vec<std::os::windows::io::OwnedHandle>> {
        self.watch
            .as_ref()
            .map_or_else(|| Ok(vec![]), Watch::events)
    }

    pub fn rearm(&mut self) -> io::Result<()> {
        if let Some(watch) = &mut self.watch {
            watch.fill()?;
        }
        Ok(())
    }

    pub fn idle(&mut self, interrupted: &dyn Fn() -> bool) -> io::Result<u64> {
        let watch = self
            .watch
            .as_mut()
            .ok_or_else(|| io::Error::other("watch unavailable"))?;
        if watch.needs_refill() {
            watch.fill()?;
            return Ok(0);
        }
        let known = self.pending.paths.len();
        watch.collect(&mut self.pending)?;
        if known == self.pending.paths.len()
            || self.pending.lost
            || !self.pending.structural.is_empty()
        {
            return Ok(1);
        }
        for (i, path, _) in &self.handles {
            if self.pending.paths.contains(path) {
                let old = self.docs[*i].document.bytes();
                let spare = self
                    .spare
                    .iter()
                    .find(|(slot, _)| slot == i)
                    .map_or(&[][..], |(_, v)| v.as_slice());
                for buf in [old, spare] {
                    for chunk in buf[..buf.len().min(512 * 1024)].chunks(16384) {
                        if interrupted() {
                            return Ok(1);
                        }
                        blocks::prefetch::<64>(chunk);
                    }
                }
            }
        }
        Ok(1)
    }

    pub fn automatic(&mut self) -> io::Result<()> {
        if let Some(watch) = self.watch.as_mut() {
            let result = if self.options.eager {
                watch.collect(&mut self.pending)
            } else {
                watch.drain(&mut self.pending)
            };
            if let Err(e) = result {
                eprintln!("spitegrep: watch failed ({e}), switching to metadata refresh");
                self.watch = None;
                self.pending.lost = true;
            }
        } else if !self.pending.lost {
            return self.refresh(None).map(drop);
        }
        phase!(Watch);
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
        if !changes.structural.is_empty() {
            self.handles.clear();
        }
        if changes.lost {
            return self.reconcile(changes).map(drop);
        }
        let mut known = vec![];
        let mut parents = vec![];
        for path in &changes.paths {
            if let Some((i, _, _)) = self.handles.iter().find(|(_, p, _)| p == path) {
                known.push((*i, path.as_path()));
                continue;
            }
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
        self.handles.clear();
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

    pub(super) fn editor_files(&self) -> io::Result<std::collections::HashMap<PathBuf, usize>> {
        self.docs
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let relative = entry
                    .path
                    .strip_prefix(&self.root)
                    .map_err(io::Error::other)?;
                Ok((relative.to_owned(), index))
            })
            .collect()
    }

    pub(super) fn edit(&mut self, index: usize, changes: &[ipc::Edit]) -> io::Result<()> {
        let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "invalid edit batch");
        if changes.is_empty() {
            return Err(invalid());
        }
        phase!(Resolve);
        let docs = Arc::get_mut(&mut self.docs).ok_or_else(|| io::Error::other("busy snapshot"))?;
        let doc = Arc::get_mut(&mut docs[index].document)
            .ok_or_else(|| io::Error::other("busy document"))?;
        let Contents::Owned(bytes) = &mut doc.contents else {
            return Err(invalid());
        };
        let mut previous = 0;
        let mut extra = 0usize;
        let mut dirty = 0;
        for change in changes {
            let end = change
                .offset
                .checked_add(change.remove)
                .ok_or_else(invalid)?;
            if change.offset < previous || end > bytes.len() {
                return Err(invalid());
            }
            previous = end;
            extra = extra
                .checked_add(change.insert.len().saturating_sub(change.remove))
                .ok_or_else(invalid)?;
            dirty |= blocks::affected(bytes, change);
        }
        let active = blocks::active(bytes);
        if extra != 0 {
            bytes.try_reserve(extra).map_err(io::Error::other)?;
        }
        for change in changes.iter().rev() {
            let range = change.offset..change.offset + change.remove;
            if change.insert.len() == change.remove {
                bytes[range].copy_from_slice(&change.insert);
            } else {
                bytes.splice(range, change.insert.iter().copied());
            }
        }
        doc.signature.take();
        let len = bytes.len() as u64;
        self.results
            .mark(index, dirty & (active | blocks::active(bytes)));
        if self.resize(index, len) {
            Arc::get_mut(&mut self.docs).unwrap()[index].stamp.len = len;
            let docs = self.docs.clone();
            self.rebalance(&docs);
        }
        phase!(Commit);
        Ok(())
    }

    fn update(&mut self, known: &[(usize, &Path)]) -> io::Result<(usize, usize, u64)> {
        phase!(Resolve);
        let mut batch = Vec::with_capacity(known.len());
        let mut bytes = 0;
        for &(i, relative) in known {
            let reusable = self
                .spare
                .iter()
                .position(|(slot, _)| *slot == i)
                .or_else(|| (self.spare.len() == 4).then_some(0))
                .map(|slot| self.spare.remove(slot).1)
                .unwrap_or_default();

            let (doc, stamp) = if let Some(watch) = &self.watch {
                phase!(Parent);
                let temp;
                let file = if self.options.retain {
                    if let Some(pos) = self.handles.iter().position(|(idx, _, _)| *idx == i) {
                        &self.handles[pos].2
                    } else {
                        let handle = watch.open_file(relative, true)?;
                        if self.handles.len() == 8 {
                            self.handles.remove(0);
                        }
                        self.handles.push((i, relative.to_owned(), handle));
                        &self.handles.last().unwrap().2
                    }
                } else {
                    temp = watch.open_relative(relative)?;
                    &temp
                };
                if self.options.retain && !self.options.eager {
                    let old = self.docs[i].document.bytes();
                    blocks::prefetch::<128>(&old[..old.len().min(512 * 1024)]);
                }
                Document::read_handle(&self.docs[i].path, reusable, file, true)?
            } else {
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
                phase!(Parent);
                Document::read(&self.docs[i].path, reusable)?
            };
            bytes += stamp.len;
            batch.push((i, Arc::new(doc), stamp));
        }
        let mut resized = false;
        for &(i, _, stamp) in &batch {
            resized |= self.resize(i, stamp.len);
        }
        let docs = Arc::make_mut(&mut self.docs);
        for (i, document, stamp) in batch {
            self.results
                .changes(i, docs[i].document.bytes(), document.bytes());
            let old = std::mem::replace(&mut docs[i].document, document);
            if self.spare.len() < 4
                && let Ok(Document {
                    contents: Contents::Owned(bytes),
                    ..
                }) = Arc::try_unwrap(old)
                && bytes.capacity() <= 1024 * 1024
            {
                self.spare.push((i, bytes));
            }
            docs[i].stamp = stamp;
        }
        if resized {
            let updated = Arc::clone(&self.docs);
            self.rebalance(&updated);
        }
        phase!(Commit);
        Ok((known.len(), 0, bytes))
    }

    fn resize(&mut self, index: usize, length: u64) -> bool {
        let old = self.docs[index].stamp.len;
        if old == length {
            return false;
        }
        let slot = self.ranges.partition_point(|r| r.end <= index);
        self.weights[slot] = self.weights[slot] - old + length;
        true
    }

    fn rebalance(&mut self, docs: &[Entry]) {
        if self.options.balanced && !stable(&self.ranges, &self.weights, |i| docs[i].stamp.len) {
            self.ranges = self.ranges(docs);
            self.weights = weights(docs, &self.ranges);
        }
    }

    fn reconcile(&mut self, changes: &Changes) -> io::Result<(usize, usize, u64)> {
        self.handles.clear();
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
            if removed != 0 || retained != next.len() {
                let ranges = self.ranges(&next);
                while self.pool.len() < ranges.len() {
                    self.pool.push(Worker::start()?);
                }
                self.weights = weights(&next, &ranges);
                self.ranges = ranges;
            } else {
                for &i in &dirty {
                    self.resize(i, next[i].stamp.len);
                }
                self.rebalance(&next);
            }
            if changes.lost || removed != 0 || retained != next.len() {
                self.spare.clear();
                self.results = Results::default();
            } else {
                for index in dirty {
                    self.results.changes(
                        index,
                        self.docs[index].document.bytes(),
                        next[index].document.bytes(),
                    );
                }
            }
            self.docs = Arc::new(next);
        }
        Ok((loaded, removed, bytes))
    }

    pub fn layout(&self) -> String {
        let mut output = String::from("layout");
        for (range, bytes) in self.ranges.iter().zip(&self.weights) {
            output.push_str(&format!("\t{}:{bytes}", range.len()));
        }
        output
    }

    pub fn update_lines(
        &mut self,
        q: &Arc<Query>,
        base: u64,
        out: &mut ipc::Sink<'_>,
    ) -> io::Result<u64> {
        if !self.options.lines {
            return Err(io::Error::other("line updates require --cache-lines"));
        }
        let previous = self
            .results
            .take(q, false, true)
            .filter(|set| set.id == base);
        let mut next = ResultSet::new(q, false);
        next.delta = true;
        phase!(Lookup);
        let mut payload = std::mem::take(&mut self.scratch);
        payload.clear();
        payload.extend_from_slice(&next.id.to_le_bytes());
        payload.extend_from_slice(&u64::from(previous.is_none()).to_le_bytes());
        let mut total = 0;
        let mut visit = |index: usize, mask: u64, full: bool| {
            let doc = &self.docs[index].document;
            blocks::visit(doc.bytes(), mask, |slot, data| -> io::Result<()> {
                let start = payload.len();
                payload.extend_from_slice(&(blocks::key(index, slot) as u64).to_le_bytes());
                payload.extend_from_slice(&[0; 16]);
                let matches = doc.search(data, q, false, &mut payload)?;
                phase!(Scan);
                if matches == 0 && full {
                    payload.truncate(start);
                } else {
                    let len = (payload.len() - start - 24) as u64;
                    payload[start + 8..start + 16].copy_from_slice(&len.to_le_bytes());
                    payload[start + 16..start + 24].copy_from_slice(&matches.to_le_bytes());
                    total += matches;
                }
                phase!(Patch);
                Ok(())
            })
        };
        if let Some(set) = previous {
            for (index, mask) in set.dirty {
                visit(index, mask, false)?;
            }
        } else {
            for (index, entry) in self.docs.iter().enumerate() {
                if !self.options.index || entry.document.index().candidate(q) {
                    visit(index, blocks::active(entry.document.bytes()), true)?;
                }
            }
        }
        out(&payload, None)?;
        phase!(Publish);
        if payload.capacity() <= self.options.limit {
            self.scratch = payload;
        }
        self.results.save(next, self.options.limit);
        Ok(total)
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
        if enabled && let Some(mut set) = self.results.take(q, count, false) {
            phase!(Lookup);
            let mut fits = true;
            for (index, mask) in std::mem::take(&mut set.dirty) {
                let document = &self.docs[index].document;
                let mut scan = |slot, data: &[u8]| -> io::Result<()> {
                    if fits {
                        self.scratch.clear();
                        let n = document.search(data, q, count, &mut self.scratch)?;
                        phase!(Scan);
                        fits = set.replace(blocks::key(index, slot), n, &self.scratch, limit);
                        phase!(Patch);
                    }
                    Ok(())
                };
                if count {
                    scan(0, document.bytes())?;
                } else {
                    blocks::visit(document.bytes(), mask, &mut scan)?;
                }
                if !fits {
                    self.scratch = vec![];
                    break;
                }
            }
            if fits {
                let patch = set.patch();
                emit(&set.bytes, Some(patch))?;
                phase!(Publish);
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
                indexed: self.options.index,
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
    fn stable_cuts_agree_with_full_partition() {
        let mut state = 101u64;
        for n in 2..48 {
            for k in 1..=n.min(12) {
                let mut data: Vec<_> = (0..n)
                    .map(|_| {
                        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                        (state >> 32) % 16
                    })
                    .collect();
                let ranges = partition(data.iter().copied(), k, true);
                for i in 0..n {
                    let old = data[i];
                    data[i] = (old + i as u64) % 17;
                    let sums: Vec<_> = ranges
                        .iter()
                        .map(|r| data[r.clone()].iter().sum())
                        .collect();
                    if stable(&ranges, &sums, |j| data[j]) {
                        assert_eq!(ranges, partition(data.iter().copied(), k, true));
                    }
                    data[i] = old;
                }
            }
        }
        assert!(stable(&[0..2, 2..4], &[21, 20], |i| if i == 0 {
            11
        } else {
            10
        }));
        assert!(!stable(&[0..2, 2..4], &[100, 20], |i| if i == 0 {
            90
        } else {
            10
        }));
    }
    #[test]
    fn eager_wait_observes_each_save_before_a_query() {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::{
            Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
            System::Threading::WaitForMultipleObjects,
        };
        let root = std::env::temp_dir().join(format!("b17-eager-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("a");
        fs::write(&path, b"before").unwrap();
        let mut tree = Tree::open(
            &root,
            Options {
                workers: 1,
                mapping: false,
                balanced: true,
                index: false,
                counts: false,
                lines: true,
                limit: 1024,
                watch: true,
                retain: true,
                eager: true,
            },
        )
        .unwrap();
        let events = tree.events().unwrap();
        assert_eq!(events.len(), 5);
        let handles = events
            .iter()
            .map(AsRawHandle::as_raw_handle)
            .collect::<Vec<_>>();
        let wait = |ms| unsafe { WaitForMultipleObjects(5, handles.as_ptr(), 0, ms) };
        for size in 1..=8 {
            fs::write(&path, vec![b'a'; size]).unwrap();
            assert!((WAIT_OBJECT_0..WAIT_OBJECT_0 + 5).contains(&wait(1000)));
            assert_eq!(tree.idle(&|| false).unwrap(), 1);
            assert!(tree.pending.paths.contains(Path::new("a")));
            if tree.watch.as_ref().unwrap().needs_refill() {
                assert_eq!(tree.idle(&|| false).unwrap(), 0);
            }
            assert_eq!(wait(0), WAIT_TIMEOUT);
            tree.automatic().unwrap();
            assert_eq!(tree.docs[0].document.bytes().len(), size);
        }
        let before = vec![b'x'; 512 * 1024];
        fs::write(&path, before).unwrap();
        tree.automatic().unwrap();
        tree.rearm().unwrap();
        let after = vec![b'y'; 512 * 1024 + 1];
        fs::write(&path, &after).unwrap();
        assert!((WAIT_OBJECT_0..WAIT_OBJECT_0 + 5).contains(&wait(1000)));
        let calls = std::cell::Cell::new(0);
        assert_eq!(
            tree.idle(&|| {
                calls.set(calls.get() + 1);
                calls.get() == 2
            })
            .unwrap(),
            1
        );
        assert_eq!(calls.get(), 2);
        assert!(tree.pending.paths.contains(Path::new("a")));
        tree.automatic().unwrap();
        assert_eq!(tree.docs[0].document.bytes(), after);
        drop(tree);
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
    }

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
                index: false,
                counts: true,
                lines: true,
                limit: 1024,
                watch: false,
                retain: false,
                eager: false,
            },
        )
        .unwrap();
        let query = Arc::new(Query::new("a", Backend::default(), Strategy::Auto).unwrap());
        let read = |tree: &mut Tree| {
            let mut out = vec![];
            assert_eq!(
                tree.search(&query, false, |b, patch| {
                    for part in ipc::slices(b, patch.as_ref()) {
                        out.extend_from_slice(part);
                    }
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
