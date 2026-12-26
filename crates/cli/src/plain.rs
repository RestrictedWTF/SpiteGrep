use super::{
    flags::Binary,
    output::{Show, Style},
};
use engine::Query;
use std::{
    cell::Cell,
    io::{self, Read, Write},
    path::Path,
};

pub struct Plain {
    pub query: Query,
    pub binary: Binary,
    pub style: Style,
}

#[derive(Default)]
pub struct Answer {
    pub count: u64,
    pub nul: Option<u64>,
    pub skip: bool,
}

struct State<'a> {
    plan: &'a Plain,
    prefix: &'a [u8],
    offset: u64,
    number: u64,
    reply: Answer,
}

struct Detect<'a, R> {
    inner: R,
    marker: &'a Cell<Option<u64>>,
    offset: u64,
    skip: bool,
}

impl<R: Read> Read for Detect<'_, R> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(bytes)?;
        if let Some(i) = memchr::memchr(0, &bytes[..n]) {
            if self.marker.get().is_none() {
                self.marker.set(Some(self.offset + i as u64));
            }
            if self.skip {
                return Ok(0);
            }
            for byte in &mut bytes[i..n] {
                if *byte == 0 {
                    *byte = b'\n';
                }
            }
        }
        self.offset += n as u64;
        Ok(n)
    }
}

impl Plain {
    pub fn stream(
        &self,
        reader: impl Read,
        buf: &mut Vec<u8>,
        prefix: &[u8],
        explicit: bool,
        offset: u64,
        out: &mut impl Write,
    ) -> io::Result<Answer> {
        let mut state = State {
            plan: self,
            prefix,
            offset,
            number: 1,
            reply: Answer::default(),
        };
        if self.binary == Binary::Text {
            engine::chunks(reader, buf, |src| {
                state.scan(src, out)?;
                Ok(0)
            })?;
        } else {
            let marker = Cell::new(None);
            let skip = self.binary == Binary::Detect && !explicit;
            let detect = Detect {
                inner: reader,
                marker: &marker,
                offset,
                skip,
            };
            engine::chunks(detect, buf, |src| {
                state.reply.nul = marker.get();
                if skip && state.reply.nul.is_some() {
                    state.reply.skip = true;
                } else {
                    state.scan(src, out)?;
                }
                Ok(0)
            })?;
        }
        Ok(state.reply)
    }

    pub fn slice(&self, src: &[u8], prefix: &[u8], out: &mut impl Write) -> io::Result<Answer> {
        if self.binary != Binary::Text && memchr::memchr(0, src).is_some() {
            return self.stream(src, &mut vec![0; 256 * 1024], prefix, true, 0, out);
        }
        let mut state = State {
            plan: self,
            prefix,
            offset: 0,
            number: 1,
            reply: Answer::default(),
        };
        state.scan(src, out)?;
        Ok(state.reply)
    }

    pub fn finish(&self, reply: Answer, path: &Path, out: &mut impl Write) -> io::Result<bool> {
        if reply.skip || reply.count == 0 {
            return Ok(false);
        }
        if self.style.show == Show::Count {
            if self.style.names {
                write!(out, "{}:", path.display())?;
            }
            writeln!(out, "{}", reply.count)?;
        } else if let Some(at) = reply.nul {
            if self.style.names {
                write!(out, "{}: ", path.display())?;
            }
            writeln!(
                out,
                "binary file matches (found \"\\0\" byte around offset {at})"
            )?;
        }
        Ok(true)
    }

    pub fn prefix(&self, path: &Path) -> String {
        if self.style.names && self.style.show == Show::Lines {
            format!("{}:", path.display())
        } else {
            String::new()
        }
    }
}

impl State<'_> {
    fn scan(&mut self, bytes: &[u8], out: &mut impl Write) -> io::Result<()> {
        let offset = self.offset;
        self.offset += bytes.len() as u64;
        let src = if offset == 0 {
            bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)
        } else {
            bytes
        };
        if self.plan.style.show == Show::Count || self.reply.nul.is_some() {
            self.reply.count += self.plan.query.count(src)?;
        } else if self.plan.style.numbered {
            let mut last = 0;
            self.reply.count += self.plan.query.search(src, |line| {
                let at = line.as_ptr().addr() - src.as_ptr().addr();
                self.number += memchr::memchr_iter(10, &src[last..at]).count() as u64;
                last = at + line.len();
                out.write_all(self.prefix)?;
                write!(out, "{}:", self.number)?;
                out.write_all(line)?;
                out.write_all(b"\n")
            })?;
            self.number += memchr::memchr_iter(10, &src[last..]).count() as u64;
        } else {
            self.reply.count += self.plan.query.search(src, |line| {
                out.write_all(self.prefix)?;
                out.write_all(line)?;
                out.write_all(b"\n")
            })?;
        }
        Ok(())
    }
}
