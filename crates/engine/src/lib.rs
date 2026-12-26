mod case;
mod index;
mod plan;
pub use index::{Requirement, Signature};

use memchr::{memchr, memchr_iter, memrchr};
use plan::{Check, Plan};
use regex::bytes::Regex;
pub use scan::Backend;
use scan::{TILE, classify};
use std::io::{self, Read};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Strategy {
    Auto,
    First,
    Sparse,
    Fused,
    Filtered,
    Reference,
    Trigram,
}

struct Short {
    mask: u64,
    value: u64,
}

impl Short {
    fn new(s: &[u8]) -> Self {
        let mut bytes = [0; 8];
        bytes[..s.len()].copy_from_slice(s);
        Self {
            mask: u64::MAX >> ((8 - s.len()) * 8),
            value: u64::from_le_bytes(bytes),
        }
    }
}

pub struct Query {
    regex: Option<Regex>,
    folded: Option<case::Folded>,
    plan: Option<Plan>,
    required: Option<plan::Anchor>,
    backend: Backend,
    strategy: Strategy,
}

impl Query {
    pub fn new(pattern: &str, backend: Backend, strategy: Strategy) -> Result<Self, regex::Error> {
        if strategy == Strategy::Auto
            && (1..=256).contains(&pattern.len())
            && pattern
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b' ' | b'-'))
        {
            return Ok(Self {
                regex: None,
                folded: None,
                plan: None,
                required: Some(plan::Anchor::literal(pattern.as_bytes(), true)),
                backend,
                strategy,
            });
        }
        if strategy == Strategy::Auto
            && let Some(plan) = Plan::simple_pair(pattern)
        {
            return Ok(Self {
                regex: None,
                folded: None,
                plan: Some(plan),
                required: None,
                backend,
                strategy,
            });
        }
        let regex = Some(Regex::new(pattern)?);
        let folded = if strategy == Strategy::Auto && matches!(backend, Backend::Archmage(_)) {
            pattern
                .strip_prefix("(?i)")
                .filter(|s| {
                    s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b" /_=:-@".contains(&b))
                })
                .and_then(case::Folded::new)
        } else {
            None
        };
        let plan = if strategy == Strategy::Reference {
            None
        } else {
            plan::compile(pattern)
        };
        let required = if plan.is_none()
            && matches!(
                strategy,
                Strategy::Auto | Strategy::First | Strategy::Trigram
            ) {
            plan::required(pattern)
        } else {
            None
        };
        Ok(Self {
            required,
            folded,
            regex,
            plan,
            backend,
            strategy,
        })
    }

    fn verifier(&self) -> &Regex {
        self.regex
            .as_ref()
            .expect("only exact literals or pairs omit the verifier")
    }

    pub fn kind(&self) -> &'static str {
        if self.folded.is_some() {
            return "fold";
        }
        match &self.plan {
            None if self.required.is_some() => "prefilter",
            None => "regex",
            Some(_) if self.strategy == Strategy::Filtered => "filtered",
            Some(p) => match p.check {
                Check::Literals(..) => "literals",
                Check::Ordered(_) => "ordered",
            },
        }
    }

    pub fn search(&self, src: &[u8], emit: impl FnMut(&[u8]) -> io::Result<()>) -> io::Result<u64> {
        self.execute::<false>(src, emit)
    }

    pub fn count(&self, src: &[u8]) -> io::Result<u64> {
        self.execute::<true>(src, |_| Ok(()))
    }

    fn execute<const COUNT: bool>(
        &self,
        src: &[u8],
        mut emit: impl FnMut(&[u8]) -> io::Result<()>,
    ) -> io::Result<u64> {
        if let Some(fold) = &self.folded
            && let Backend::Archmage(token) = self.backend
            && fold.supports(src)
        {
            if COUNT && let Some(key) = fold.probes.pair() {
                return Ok(scan::brief::<true, true>(token, src, key));
            }
            let mut floor = 0;
            let mut count = 0;
            fold.probes.visit(token, src, |at| {
                let after = at + fold.probes.len_bytes();
                let end = memchr(10, &src[after..]).map_or(src.len(), |p| after + p);
                if !COUNT {
                    let start = memrchr(10, &src[floor..at]).map_or(floor, |p| floor + p + 1);
                    emit(&src[start..end])?;
                }
                floor = end + 1;
                count += 1;
                Ok::<_, io::Error>(floor)
            })?;
            return Ok(count);
        }
        if matches!(self.strategy, Strategy::Auto | Strategy::First)
            && let Backend::Archmage(token) = self.backend
            && let Some(Plan {
                check: Check::Literals(a, b),
                ..
            }) = &self.plan
            && a.len().max(b.len()) <= 32
        {
            let mut floor = 0;
            let mut count = 0;
            let packed = if a.len().max(b.len()) <= 8 {
                Some((Short::new(a), Short::new(b)))
            } else {
                None
            };
            let probe = if self.strategy == Strategy::Auto {
                scan::Probe::choose(src, a, b)
            } else {
                scan::Probe::First([a[0], b[0]])
            };
            probe.visit(token, src, |at| {
                if at < floor {
                    return Ok(());
                }
                let tail = &src[at..];
                let hit = if let Some((x, y)) = &packed
                    && let Some(word) = tail.first_chunk::<8>()
                {
                    let word = u64::from_le_bytes(*word);
                    (word & x.mask == x.value) | (word & y.mask == y.value)
                } else {
                    tail.starts_with(a) || tail.starts_with(b)
                };
                if hit {
                    let end = memchr(10, &src[at..]).map_or(src.len(), |i| at + i);
                    if !COUNT {
                        let begin = memrchr(10, &src[floor..at]).map_or(floor, |i| floor + i + 1);
                        emit(&src[begin..end])?;
                    }
                    floor = end + 1;
                    count += 1;
                }
                Ok::<(), io::Error>(())
            })?;
            return Ok(count);
        }
        if let Some(plan) = &self.plan {
            return if self.strategy == Strategy::Fused {
                self.fast::<true>(plan, src, emit)
            } else {
                self.fast::<false>(plan, src, emit)
            };
        }
        if let Some(anchor) = &self.required {
            let finder = &anchor.finder;
            let needle = finder.needle();
            if src.len() < needle.len() {
                return Ok(0);
            }
            if COUNT && anchor.exact && self.strategy == Strategy::Auto && src.len() >= 4096 {
                if needle.len() <= 2
                    && let Backend::Archmage(token) = self.backend
                    && finder.find_iter(&src[..1024]).nth(1).is_some()
                {
                    match *needle {
                        [a] => return Ok(scan::brief::<false, false>(token, src, [a, 0])),
                        [a, b] => return Ok(scan::brief::<true, false>(token, src, [a, b])),
                        _ => {}
                    }
                }
                let mut count = 0;
                let mut remaining = src;
                while let Some(at) = finder.find(remaining) {
                    count += 1;
                    let tail = &remaining[at + needle.len()..];
                    let Some(end) = memchr(10, tail) else { break };
                    remaining = &tail[end + 1..];
                }
                return Ok(count);
            }
            if (self.strategy == Strategy::Trigram
                || (self.strategy == Strategy::Auto && src.len() < 4096))
                && let Backend::Archmage(token) = self.backend
                && (3..=64).contains(&needle.len())
            {
                let skip = anchor.offset;
                let key = needle[skip..skip + 3].try_into().unwrap();
                let mut floor = 0;
                let mut total = 0;
                let short = (needle.len() <= 8).then(|| Short::new(needle));
                let visit = |at: usize| {
                    if at < floor {
                        return Ok(());
                    }
                    let tail = &src[at..];
                    let hit = if let Some(short) = &short
                        && let Some(w) = tail.first_chunk::<8>()
                    {
                        u64::from_le_bytes(*w) & short.mask == short.value
                    } else {
                        tail.starts_with(needle)
                    };
                    if !hit {
                        return Ok(());
                    }
                    let after = at + needle.len();
                    let end = memchr(10, &src[after..]).map_or(src.len(), |n| after + n);
                    if COUNT && anchor.exact {
                        total += 1;
                    } else {
                        let start = memrchr(10, &src[floor..at]).map_or(floor, |n| floor + n + 1);
                        let line = &src[start..end];
                        if anchor.exact || self.verifier().is_match(line) {
                            total += 1;
                            emit(line)?;
                        }
                    }
                    floor = end + 1;
                    Ok::<(), io::Error>(())
                };
                let n = src.len() - needle.len() + 1;
                scan::trigrams(token, &src[skip..skip + n + 2], key, visit)?;
                return Ok(total);
            }
            let mut total = 0;
            let mut floor = 0;
            while let Some(i) = finder.find(&src[floor..]) {
                let at = floor + i;
                let after = at + needle.len();
                let end = memchr(10, &src[after..]).map_or(src.len(), |p| after + p);
                if COUNT && anchor.exact {
                    total += 1;
                } else {
                    let start = memrchr(10, &src[floor..at]).map_or(floor, |p| floor + p + 1);
                    let line = &src[start..end];
                    if anchor.exact || self.verifier().is_match(line) {
                        total += 1;
                        emit(line)?;
                    }
                }
                if end == src.len() {
                    break;
                }
                floor = end + 1;
            }
            return Ok(total);
        }
        let mut begin = 0;
        let mut total = 0;
        for end in memchr_iter(10, src).chain(std::iter::once(src.len())) {
            if begin >= src.len() {
                break;
            }
            if self.verifier().is_match(&src[begin..end]) {
                total += 1;
                emit(&src[begin..end])?;
            }
            begin = end + 1;
        }
        Ok(total)
    }

    fn fast<const F: bool>(
        &self,
        plan: &Plan,
        src: &[u8],
        mut emit: impl FnMut(&[u8]) -> io::Result<()>,
    ) -> io::Result<u64> {
        let mut storage = [0u64; TILE / 32];
        let mut count = 0;
        let mut floor = 0;
        for base in (0..src.len()).step_by(TILE) {
            let limit = (base + TILE).min(src.len());
            if floor >= limit {
                continue;
            }
            let part = &src[base..(limit + 1).min(src.len())];
            let masks = &mut storage[..(limit - base).div_ceil(32)];
            classify::<F>(self.backend, part, masks, plan.key);
            for (block, &bits) in masks.iter().enumerate() {
                let mut hits = bits as u32;
                while hits != 0 {
                    let at = base + 32 * block + hits.trailing_zeros() as usize;
                    hits &= hits - 1;
                    if at < floor {
                        continue;
                    }
                    let (start, end) = if F {
                        bounds(src, base, masks, at)
                    } else {
                        let start = memrchr(10, &src[floor..at]).map_or(floor, |i| floor + i + 1);
                        let end = memchr(10, &src[at..]).map_or(src.len(), |i| at + i);
                        (start, end)
                    };
                    let line = &src[start..end];
                    let hit = at - start;
                    let ok = if self.strategy == Strategy::Filtered {
                        self.verifier().is_match(line)
                    } else {
                        match &plan.check {
                            Check::Literals(a, b) => {
                                let tail = &line[hit..];
                                tail.starts_with(a)
                                    || tail.starts_with(b)
                                    || memchr::memmem::find(tail, a).is_some()
                                    || memchr::memmem::find(tail, b).is_some()
                            }
                            Check::Ordered(order) if line.is_ascii() => order.matches(line, hit),
                            Check::Ordered(_) => self.verifier().is_match(line),
                        }
                    };
                    if ok {
                        count += 1;
                        emit(line)?;
                    }
                    floor = end + 1;
                }
            }
        }
        Ok(count)
    }

    pub fn stream(
        &self,
        mut reader: impl Read,
        mut emit: impl FnMut(&[u8]) -> io::Result<()>,
    ) -> io::Result<u64> {
        self.buffered::<false>(&mut reader, &mut vec![0; 256 * 1024], &mut emit)
    }

    pub fn buffered<const COUNT: bool>(
        &self,
        reader: impl Read,
        buf: &mut Vec<u8>,
        mut emit: impl FnMut(&[u8]) -> io::Result<()>,
    ) -> io::Result<u64> {
        let mut emit = |line: &[u8]| if COUNT { Ok(()) } else { emit(line) };
        chunks(reader, buf, |src| self.execute::<COUNT>(src, &mut emit))
    }
}

pub fn chunks(
    mut reader: impl Read,
    buf: &mut Vec<u8>,
    mut run: impl FnMut(&[u8]) -> io::Result<u64>,
) -> io::Result<u64> {
    assert!(!buf.is_empty());
    let mut held = 0;
    let mut count = 0;
    loop {
        if held == buf.len() {
            buf.resize(held * 2, 0);
        }
        let n = match reader.read(&mut buf[held..]) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            other => other?,
        };
        if n == 0 {
            return Ok(count + run(&buf[..held])?);
        }
        let end = held + n;
        let Some(last) = memrchr(10, &buf[held..end]) else {
            held = end;
            continue;
        };
        let cut = held + last + 1;
        count += run(&buf[..cut])?;
        buf.copy_within(cut..end, 0);
        held = end - cut;
    }
}

fn bounds(src: &[u8], base: usize, masks: &[u64], at: usize) -> (usize, usize) {
    let idx = (at - base) / 32;
    let before = (1u32 << ((at - base) % 32)) - 1;
    let mut i = idx;
    let mut prev = (masks[i] >> 32) as u32 & before;
    while prev == 0 && i > 0 {
        i -= 1;
        prev = (masks[i] >> 32) as u32;
    }
    let start = if prev == 0 {
        memrchr(10, &src[..base]).map_or(0, |p| p + 1)
    } else {
        base + 32 * (i + 1) - prev.leading_zeros() as usize
    };
    let mut j = idx;
    let mut next = (masks[j] >> 32) as u32 & !before;
    while next == 0 && j + 1 < masks.len() {
        j += 1;
        next = (masks[j] >> 32) as u32;
    }
    let end = if next == 0 {
        let limit = (base + TILE).min(src.len());
        memchr(10, &src[limit..]).map_or(src.len(), |p| limit + p)
    } else {
        base + 32 * j + next.trailing_zeros() as usize
    };
    (start, end)
}
