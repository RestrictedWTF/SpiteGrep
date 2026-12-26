use super::{input::collect, session::Mapping};
use engine::Query;
use std::{
    fs::{self, File, Metadata},
    io::{self, Read, Write},
    ops::Range,
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, Weak,
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
};

enum Contents {
    Owned(Vec<u8>),
    Mapped(Mapping),
}

#[derive(Default)]
struct Counts(Mutex<Vec<(Weak<Query>, u64)>>);

impl Counts {
    fn get(&self, query: &Arc<Query>, data: &[u8]) -> io::Result<u64> {
        let mut values = self
            .0
            .lock()
            .map_err(|_| io::Error::other("count cache unavailable"))?;
        if let Some((_, n)) = values
            .iter()
            .find(|(key, _)| key.as_ptr() == Arc::as_ptr(query))
        {
            return Ok(*n);
        }
        values.retain(|(key, _)| key.strong_count() != 0);
        let n = query.count(data)?;
        if values.len() == 8 {
            values.swap_remove(0);
        }
        values.push((Arc::downgrade(query), n));
        Ok(n)
    }
}

struct Document {
    counts: Option<Counts>,
    prefix: String,
    contents: Contents,
}

impl Document {
    fn load(path: &Path, stamp: Stamp, mapping: bool, cache: bool) -> io::Result<Self> {
        let contents = if mapping {
            Contents::Mapped(Mapping::open(path)?)
        } else {
            let mut file = File::options().read(true).share_mode(1).open(path)?;
            let mut bytes = Vec::with_capacity(stamp.len.try_into().map_err(io::Error::other)?);
            file.read_to_end(&mut bytes)?;
            if bytes.len() as u64 != stamp.len || Stamp::from(&file.metadata()?) != stamp {
                return Err(io::Error::other(
                    "file changed while loading, retry refresh",
                ));
            }
            Contents::Owned(bytes)
        };
        Ok(Self {
            counts: cache.then(Counts::default),
            prefix: format!("{}:", path.display()),
            contents,
        })
    }

    fn search(&self, query: &Arc<Query>, count: bool, out: &mut Vec<u8>) -> io::Result<u64> {
        let bytes = match &self.contents {
            Contents::Owned(v) => v.as_slice(),
            Contents::Mapped(m) => m.data(),
        };
        if count {
            let n = match &self.counts {
                Some(cache) => cache.get(query, bytes)?,
                None => query.count(bytes)?,
            };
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
    out: Vec<u8>,
}

type Reply = io::Result<(u64, Vec<u8>)>;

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
                range,
                query,
                count,
                mut out,
            } in rx
            {
                out.clear();
                let n = docs[range].iter().try_fold(0u64, |n, e| {
                    e.document.search(&query, count, &mut out).map(|k| n + k)
                });
                drop(docs);
                if tx.send(n.map(|n| (n, out))).is_err() {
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

pub struct Tree {
    root: PathBuf,
    cache: bool,
    mapping: bool,
    balanced: bool,
    workers: usize,
    pool: Vec<Worker>,
    docs: Arc<Vec<Entry>>,
    ranges: Vec<Range<usize>>,
}

impl Tree {
    pub fn open(
        root: &Path,
        workers: usize,
        mapping: bool,
        balanced: bool,
        cache: bool,
    ) -> io::Result<Self> {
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
                                document: Arc::new(Document::load(path, *stamp, mapping, cache)?),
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
            cache,
            mapping,
            balanced,
            workers,
            pool,
            docs: Arc::new(docs),
            ranges,
        })
    }

    fn ranges(&self, docs: &[Entry]) -> Vec<Range<usize>> {
        partition(
            docs.iter().map(|e| e.stamp.len),
            self.workers,
            self.balanced,
        )
    }

    pub fn refresh(&mut self, known: Option<&Path>) -> io::Result<(usize, usize, u64)> {
        if self.mapping {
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
            let mut current = self.root.clone();
            for part in relative.components() {
                current.push(part);
                if fs::symlink_metadata(&current)?.file_attributes() & 0x400 != 0 {
                    return Err(io::Error::other("reparse point, use refresh"));
                }
            }
            let stamp = Stamp::from(&fs::metadata(&path)?);
            let new = Document::load(&self.docs[i].path, stamp, false, self.cache)?;
            let changed = stamp.len != self.docs[i].stamp.len;
            let ranges = if changed {
                Some(self.ranges_after(i, stamp.len))
            } else {
                None
            };
            let entry = &mut Arc::make_mut(&mut self.docs)[i];
            entry.stamp = stamp;
            entry.document = Arc::new(new);
            if let Some(ranges) = ranges {
                self.ranges = ranges;
            }
            return Ok((1, 0, stamp.len));
        }
        let files = inventory(&self.root)?;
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
            let document = if let Some(e) = previous.filter(|e| e.stamp == stamp) {
                e.document.clone()
            } else {
                let doc = Document::load(&path, stamp, false, self.cache)?;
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
            self.docs = Arc::new(next);
        }
        Ok((loaded, removed, bytes))
    }

    fn ranges_after(&self, index: usize, len: u64) -> Vec<Range<usize>> {
        partition(
            self.docs
                .iter()
                .enumerate()
                .map(|(i, e)| if i == index { len } else { e.stamp.len }),
            self.workers,
            self.balanced,
        )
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
        mut emit: impl FnMut(&[u8]) -> io::Result<()>,
    ) -> io::Result<u64> {
        let mut sent = 0;
        let mut result = Ok(0u64);
        for (worker, range) in self.pool.iter_mut().zip(&self.ranges) {
            let r = Request {
                docs: self.docs.clone(),
                range: range.clone(),
                query: q.clone(),
                count,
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
                let (n, bytes) = response?;
                worker.buffer = bytes;
                emit(&worker.buffer)?;
                Ok(total + n)
            });
        }
        result
    }
}
