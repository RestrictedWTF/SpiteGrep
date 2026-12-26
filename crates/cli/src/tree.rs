use super::{input::collect, session::Mapping};
use engine::Query;
use std::{
    fs,
    io::{self, Write},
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
    fn load(path: PathBuf, mapping: bool) -> io::Result<Self> {
        let contents = if mapping {
            Contents::Mapped(Mapping::open(&path)?)
        } else {
            Contents::Owned(fs::read(&path)?)
        };
        Ok(Self {
            prefix: format!("{}:", path.display()),
            contents,
        })
    }

    fn search(&self, query: &Query, count: bool, out: &mut Vec<u8>) -> io::Result<u64> {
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

type Request = (Arc<Query>, bool, Vec<u8>);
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
    fn start(paths: Vec<PathBuf>, mapping: bool) -> io::Result<Self> {
        let (requests, rx) = mpsc::channel::<Request>();
        let (tx, replies) = mpsc::channel();
        let handle = thread::Builder::new().spawn(move || {
            let docs = paths
                .into_iter()
                .map(|p| Document::load(p, mapping))
                .collect::<io::Result<Vec<_>>>();
            let docs = match docs {
                Ok(docs) => docs,
                Err(e) => {
                    let _ = tx.send(Err(e));
                    return;
                }
            };
            if tx.send(Ok((0, vec![]))).is_err() {
                return;
            }
            for (q, count, mut out) in rx {
                out.clear();
                let n = docs
                    .iter()
                    .try_fold(0u64, |n, d| d.search(&q, count, &mut out).map(|k| n + k));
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

    fn receive(&self) -> Reply {
        self.replies.recv().map_err(|_| closed())?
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

pub struct Tree(Vec<Worker>);

impl Tree {
    pub fn open(path: &Path, workers: usize, mapping: bool) -> io::Result<Self> {
        let mut paths = vec![];
        collect(path, &mut |p| {
            paths.push(p);
            Ok(())
        })?;
        paths.sort_unstable();
        let size = paths.len().div_ceil(workers).max(1);
        let mut pool = vec![];
        let mut paths = paths.into_iter();
        while paths.len() > 0 {
            pool.push(Worker::start(paths.by_ref().take(size).collect(), mapping)?);
        }
        for worker in &pool {
            worker.receive()?;
        }
        Ok(Self(pool))
    }

    pub fn search(
        &mut self,
        q: &Arc<Query>,
        count: bool,
        mut emit: impl FnMut(&[u8]) -> io::Result<()>,
    ) -> io::Result<u64> {
        let mut sent = 0;
        let mut result = Ok(0u64);
        for worker in &mut self.0 {
            if worker
                .requests
                .as_ref()
                .unwrap()
                .send((q.clone(), count, std::mem::take(&mut worker.buffer)))
                .is_err()
            {
                result = Err(closed());
                break;
            }
            sent += 1;
        }
        for worker in &mut self.0[..sent] {
            let response = worker.receive();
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
