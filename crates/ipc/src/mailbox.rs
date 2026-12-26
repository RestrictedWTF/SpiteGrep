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

pub(super) struct Mailbox {
    mapping: Mapping,
    events: Option<Pair>,
    adaptive: bool,
    burst: bool,
    linger: bool,
}

fn parked(state: &AtomicU64, micros: u64) -> io::Result<bool> {
    let start = Instant::now();
    while state.load(Acquire) == IDLE && start.elapsed() < Duration::from_micros(micros) {
        std::hint::spin_loop();
    }
    match state.compare_exchange(IDLE, SLEEP, AcqRel, Acquire) {
        Ok(_) => Ok(true),
        Err(READY | FRAMES | CLOSED) => Ok(false),
        _ => Err(io::Error::other("invalid mailbox state")),
    }
}

impl Mailbox {
    pub(super) fn create(id: &str, transport: &str) -> io::Result<Self> {
        Self::attach(id, transport, false)
    }
    pub(super) fn open(id: &str, transport: &str) -> io::Result<Self> {
        Self::attach(id, transport, true)
    }
    fn attach(id: &str, transport: &str, client: bool) -> io::Result<Self> {
        let name = format!("{id}-control");
        let size = size_of::<Control>();
        let mapping = if client {
            Mapping::open(&name, FILE_MAP_WRITE, size)?
        } else {
            Mapping::create(&name, size)?
        };
        let events = (transport != "mailbox-v1")
            .then(|| Pair::new(id, client))
            .transpose()?;
        Ok(Self {
            mapping,
            events,
            adaptive: matches!(transport, "adaptive-v1" | "burst-v1" | "overlap-v1"),
            burst: matches!(transport, "burst-v1" | "overlap-v1"),
            linger: matches!(transport, "adaptive-v1" | "overlap-v1"),
        })
    }
    fn control(&self) -> &Control {
        unsafe { &*self.mapping.base.Value.cast::<Control>() }
    }

    pub(super) fn submit(
        &self,
        query: &str,
        pipe: &mut File,
        prepare: impl FnOnce(&dyn Fn() -> bool),
    ) -> io::Result<Option<Response>> {
        let Control { request, answer } = self.control();
        answer.state.store(IDLE, Relaxed);
        if query.len() <= INLINE {
            for (dest, byte) in request.bytes.iter().zip(query.bytes()) {
                dest.store(byte, Relaxed);
            }
        }
        request.len.store(query.len() as u64, Relaxed);
        #[cfg(feature = "timing")]
        let begin = super::timing::now();
        let prior = request.state.swap(READY, AcqRel);
        #[cfg(feature = "timing")]
        let end = super::timing::now();
        if let Some(pair) = &self.events
            && (!self.adaptive || prior == SLEEP)
        {
            pair.signal()?;
        }
        #[cfg(feature = "timing")]
        super::timing::submitted(begin, end, prior == SLEEP);
        if query.len() > INLINE {
            pipe.write_all(format!("{query}\n").as_bytes())?;
        } else if self.events.is_none() && prior == SLEEP {
            pipe.write_all(b"\n")?;
        }
        if let Some(pair) = &self.events {
            if self.burst {
                prepare(&|| answer.state.load(Acquire) == IDLE);
            }
            #[cfg(feature = "timing")]
            let prepared = super::timing::now();
            let budget = if prior == SLEEP && !self.burst {
                0
            } else {
                160
            };
            let waited = !self.adaptive || parked(&answer.state, budget)?;
            if waited {
                pair.wait(pipe)?;
            }
            match answer.state.load(Acquire) {
                READY => (),
                FRAMES => return Ok(None),
                _ => return Err(io::Error::other("invalid answer state")),
            }
            #[cfg(feature = "timing")]
            super::timing::observed(prepared, waited);
        } else if parked(&answer.state, 160)? {
            return Ok(None);
        }
        Ok(Some(Response::Mapped(
            answer.matches.load(Relaxed),
            answer.offset.load(Relaxed) as usize,
            answer.len.load(Relaxed) as usize,
        )))
    }

    pub(super) fn next(
        &self,
        pipe: &mut BufReader<&File>,
        line: &mut String,
        event: &mut Vec<std::os::windows::io::OwnedHandle>,
        poll: bool,
        mut idle: impl FnMut(super::Dispatch<'_>) -> Option<bool>,
    ) -> io::Result<bool> {
        #[cfg(feature = "timing")]
        super::timing::reset();
        let request = &self.control().request;
        let asleep = if let Some(pair) = &self.events {
            let sleep = if poll && self.linger && self.burst && !event.is_empty() {
                let start = Instant::now();
                let mut check = Duration::ZERO;
                let limit = Duration::from_micros(600);
                while request.state.load(Acquire) == IDLE {
                    let elapsed = start.elapsed();
                    if elapsed >= limit {
                        break;
                    }
                    if elapsed >= check {
                        check = elapsed + Duration::from_micros(8);
                        match idle(super::Dispatch::Poll) {
                            Some(true) => check = limit,
                            Some(false) => (),
                            None => {
                                event.clear();
                                check = limit;
                            }
                        }
                    }
                    std::hint::spin_loop();
                }
                parked(&request.state, 0)?
            } else {
                parked(&request.state, if self.linger { 600 } else { 0 })?
            };
            if sleep || !self.adaptive {
                while pair.wait_io(pipe.get_ref(), event)? {
                    let polling = self.burst
                        && request
                            .state
                            .compare_exchange(SLEEP, IDLE, AcqRel, Acquire)
                            .is_ok();
                    if self.burst && !polling {
                        pair.wait(pipe.get_ref())?;
                        break;
                    }
                    let active = idle(super::Dispatch::Wake).unwrap_or_else(|| {
                        event.clear();
                        false
                    });
                    if polling && !parked(&request.state, if active { 300 } else { 0 })? {
                        break;
                    }
                }
            }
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
        #[cfg(feature = "timing")]
        super::timing::ready();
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

    pub(super) fn interrupted(&self) -> bool {
        self.burst && self.control().request.state.load(Acquire) != IDLE
    }

    pub(super) fn sleeping(&self) -> bool {
        self.control().request.state.load(Acquire) == SLEEP
    }
    fn notify(&self, pair: &Pair, state: u64) -> io::Result<()> {
        let prior = self.control().answer.state.swap(state, AcqRel);
        if !self.adaptive || prior == SLEEP {
            pair.signal()?;
        }
        Ok(())
    }
    pub(super) fn frames(&self) -> io::Result<()> {
        if let Some(pair) = &self.events {
            self.notify(pair, FRAMES)?;
        }
        Ok(())
    }
    pub(super) fn publish(&self, matches: u64, offset: usize, len: usize) -> io::Result<bool> {
        let answer = &self.control().answer;
        answer.matches.store(matches, Relaxed);
        answer.offset.store(offset as u64, Relaxed);
        answer.len.store(len as u64, Relaxed);
        if let Some(pair) = &self.events {
            self.notify(pair, READY)?;
            return Ok(true);
        }
        Ok(answer.state.swap(READY, AcqRel) == IDLE)
    }
}

impl Drop for Mailbox {
    fn drop(&mut self) {
        if let Some(pair) = &self.events
            && pair.client
        {
            self.control().request.state.store(CLOSED, Release);
            let _ = pair.signal();
        }
    }
}
