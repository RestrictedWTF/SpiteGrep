use super::{LIMIT, Response, event::Pair, read_line, shared::Mapping, validate};
use std::{
    fs::File,
    io::{self, BufReader, Write},
    sync::atomic::{
        AtomicU8, AtomicU64,
        Ordering::{AcqRel, Acquire, Relaxed, Release},
    },
    time::{Duration, Instant},
};
use windows_sys::Win32::System::Memory::FILE_MAP_WRITE;

const INLINE: usize = 4096;
const IDLE: u64 = 0;
const SLEEP: u64 = 1;
const READY: u64 = 2;
const FRAMES: u64 = 3;
const CLOSED: u64 = 4;

#[repr(C, align(64))]
struct Request {
    state: AtomicU64,
    len: AtomicU64,
    bytes: [AtomicU8; INLINE],
}

#[repr(C, align(64))]
struct Answer {
    state: AtomicU64,
    matches: AtomicU64,
    offset: AtomicU64,
    len: AtomicU64,
}

#[repr(C)]
struct Control {
    request: Request,
    answer: Answer,
}

pub(super) struct Mailbox(Mapping, Option<Pair>);

fn parked(state: &AtomicU64, micros: u64) -> io::Result<bool> {
    let start = Instant::now();
    while state.load(Acquire) == IDLE && start.elapsed() < Duration::from_micros(micros) {
        std::hint::spin_loop();
    }
    match state.compare_exchange(IDLE, SLEEP, AcqRel, Acquire) {
        Ok(_) => Ok(true),
        Err(READY) => Ok(false),
        _ => Err(io::Error::other("invalid mailbox state")),
    }
}

impl Mailbox {
    pub(super) fn create(id: &str, events: bool) -> io::Result<Self> {
        Ok(Self(
            Mapping::create(&format!("{id}-control"), size_of::<Control>())?,
            events.then(|| Pair::new(id, false)).transpose()?,
        ))
    }
    pub(super) fn open(id: &str, events: bool) -> io::Result<Self> {
        Ok(Self(
            Mapping::open(
                &format!("{id}-control"),
                FILE_MAP_WRITE,
                size_of::<Control>(),
            )?,
            events.then(|| Pair::new(id, true)).transpose()?,
        ))
    }
    fn control(&self) -> &Control {
        unsafe { &*self.0.base.Value.cast::<Control>() }
    }

    pub(super) fn submit(&self, query: &str, pipe: &mut File) -> io::Result<Option<Response>> {
        let Control { request, answer } = self.control();
        answer.state.store(IDLE, Relaxed);
        if query.len() <= INLINE {
            for (dest, byte) in request.bytes.iter().zip(query.bytes()) {
                dest.store(byte, Relaxed);
            }
        }
        request.len.store(query.len() as u64, Relaxed);
        let prior = request.state.swap(READY, AcqRel);
        if let Some(pair) = &self.1 {
            pair.signal()?;
        }
        if query.len() > INLINE {
            pipe.write_all(format!("{query}\n").as_bytes())?;
        } else if self.1.is_none() && prior == SLEEP {
            pipe.write_all(b"\n")?;
        }
        if let Some(pair) = &self.1 {
            pair.wait(pipe)?;
            match answer.state.load(Acquire) {
                READY => (),
                FRAMES => return Ok(None),
                _ => return Err(io::Error::other("invalid answer state")),
            }
        } else if parked(&answer.state, 160)? {
            return Ok(None);
        }
        Ok(Some(Response::Mapped(
            answer.matches.load(Relaxed),
            answer.offset.load(Relaxed) as usize,
            answer.len.load(Relaxed) as usize,
        )))
    }

    pub(super) fn next(&self, pipe: &mut BufReader<&File>, line: &mut String) -> io::Result<bool> {
        let request = &self.control().request;
        let asleep = if let Some(pair) = &self.1 {
            let _ = request.state.compare_exchange(IDLE, SLEEP, AcqRel, Acquire);
            pair.wait(pipe.get_ref())?;
            if request.state.load(Acquire) == CLOSED {
                return Ok(false);
            }
            false
        } else {
            parked(&request.state, 600)?
        };
        if asleep && !read_line(pipe, line, LIMIT)? {
            return Ok(false);
        }
        if request.state.load(Acquire) != READY {
            return Err(io::Error::other("missing request"));
        }
        let len = request.len.load(Relaxed) as usize;
        if len > LIMIT {
            return Err(io::Error::other("invalid request size"));
        }
        if len > INLINE {
            if !asleep && !read_line(pipe, line, LIMIT)? {
                return Ok(false);
            }
            if line.len() != len {
                return Err(io::Error::other("invalid pipe request"));
            }
        } else {
            if asleep && !line.is_empty() {
                return Err(io::Error::other("invalid wake"));
            }
            let mut bytes = std::mem::take(line).into_bytes();
            bytes.clear();
            bytes.extend(request.bytes[..len].iter().map(|b| b.load(Relaxed)));
            *line = String::from_utf8(bytes).map_err(io::Error::other)?;
        }
        validate(line)?;
        request.state.store(IDLE, Release);
        Ok(true)
    }

    pub(super) fn sleeping(&self) -> bool {
        self.control().request.state.load(Acquire) == SLEEP
    }
    pub(super) fn frames(&self) -> io::Result<()> {
        if let Some(pair) = &self.1 {
            self.control().answer.state.store(FRAMES, Release);
            pair.signal()?;
        }
        Ok(())
    }
    pub(super) fn publish(&self, matches: u64, offset: usize, len: usize) -> io::Result<bool> {
        let answer = &self.control().answer;
        answer.matches.store(matches, Relaxed);
        answer.offset.store(offset as u64, Relaxed);
        answer.len.store(len as u64, Relaxed);
        if let Some(pair) = &self.1 {
            answer.state.store(READY, Release);
            pair.signal()?;
            return Ok(true);
        }
        Ok(answer.state.swap(READY, AcqRel) == IDLE)
    }
}

impl Drop for Mailbox {
    fn drop(&mut self) {
        if let Some(pair) = &self.1
            && pair.client
        {
            self.control().request.state.store(CLOSED, Release);
            let _ = pair.signal();
        }
    }
}
