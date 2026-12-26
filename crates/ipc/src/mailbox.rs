use super::{LIMIT, Response, read_line, shared::Mapping, validate};
use std::{
    io::{self, BufRead, Write},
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

pub(super) struct Mailbox(Mapping);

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
    pub(super) fn create(id: &str) -> io::Result<Self> {
        Mapping::create(&format!("{id}-control"), size_of::<Control>()).map(Self)
    }
    pub(super) fn open(id: &str) -> io::Result<Self> {
        Mapping::open(
            &format!("{id}-control"),
            FILE_MAP_WRITE,
            size_of::<Control>(),
        )
        .map(Self)
    }
    fn control(&self) -> &Control {
        unsafe { &*self.0.base.Value.cast::<Control>() }
    }

    pub(super) fn submit(
        &self,
        query: &str,
        pipe: &mut impl Write,
    ) -> io::Result<Option<Response>> {
        let Control { request, answer } = self.control();
        answer.state.store(IDLE, Relaxed);
        if query.len() <= INLINE {
            for (dest, byte) in request.bytes.iter().zip(query.bytes()) {
                dest.store(byte, Relaxed);
            }
        }
        request.len.store(query.len() as u64, Relaxed);
        let prior = request.state.swap(READY, AcqRel);
        if query.len() > INLINE {
            pipe.write_all(format!("{query}\n").as_bytes())?;
        } else if prior == SLEEP {
            pipe.write_all(b"\n")?;
        }
        if parked(&answer.state, 160)? {
            return Ok(None);
        }
        Ok(Some(Response::Mapped(
            answer.matches.load(Relaxed),
            answer.offset.load(Relaxed) as usize,
            answer.len.load(Relaxed) as usize,
        )))
    }

    pub(super) fn next(&self, pipe: &mut impl BufRead, line: &mut String) -> io::Result<bool> {
        let request = &self.control().request;
        let asleep = parked(&request.state, 600)?;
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

    pub(super) fn publish(&self, matches: u64, offset: usize, len: usize) -> bool {
        let answer = &self.control().answer;
        answer.matches.store(matches, Relaxed);
        answer.offset.store(offset as u64, Relaxed);
        answer.len.store(len as u64, Relaxed);
        answer.state.swap(READY, AcqRel) == IDLE
    }
}
