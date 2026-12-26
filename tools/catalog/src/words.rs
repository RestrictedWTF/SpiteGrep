use super::{ArchivedStore, Catalog, View, invalid};
use bytemuck::{Pod, Zeroable};
use engine::Query;
use memchr::memmem::Finder;
use std::{borrow::Cow, collections::HashMap, io};

pub(super) const ID: u64 = (1 << 24) - 1;

fn head(bytes: &[u8]) -> u64 {
    let mut key = [0u8; 8];
    let len = bytes.len().min(5);
    key[..len].copy_from_slice(&bytes[..len]);
    u64::from_be_bytes(key)
}

fn word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Term {
    pub file: u32,
    pub start: u32,
    pub end: u32,
    pub offset: u32,
    pub count: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Line {
    pub file: u32,
    pub start: u32,
    pub end: u32,
}

pub(super) struct Tables<'a> {
    pub lines: Cow<'a, [Line]>,
    pub terms: Cow<'a, [Term]>,
    pub keys: Cow<'a, [u64]>,
    pub postings: Cow<'a, [u32]>,
}

impl Tables<'_> {
    fn list(&self, id: u32) -> &[u32] {
        let t = &self.terms[id as usize];
        &self.postings[t.offset as usize..][..t.count as usize]
    }
}

pub struct Words<'a> {
    pub(super) store: &'a ArchivedStore,
    pub(super) digest: [u8; 16],
    pub(super) tables: Tables<'a>,
    selected: Vec<u32>,
    hits: Vec<u32>,
    bits: Vec<u64>,
    dirty: Vec<u64>,
    files: Vec<usize>,
}

impl<'a> Catalog<'a> {
    pub fn words(&self) -> io::Result<Words<'a>> {
        let mut lines = Vec::new();
        let mut keys = Vec::new();
        let mut terms = Vec::new();
        let mut ids = HashMap::new();
        let mut lists: Vec<Vec<u32>> = Vec::new();
        for (file, doc) in self.store.docs.iter().enumerate() {
            let mut start = 0;
            for line in doc.data.split(|&b| b == 10) {
                let rank = lines.len() as u32;
                for token in line.split(|&b| !word(b)).filter(|w| w.len() >= 3) {
                    let term = if let Some(&id) = ids.get(token) {
                        id
                    } else {
                        let id = terms.len();
                        if id > ID as usize {
                            return Err(invalid());
                        }
                        for pos in 0..=token.len() - 3 {
                            keys.push(head(&token[pos..]) | id as u64);
                        }
                        let pos = token.as_ptr().addr() - doc.data.as_ptr().addr();
                        terms.push(Term {
                            file: file as u32,
                            start: pos as u32,
                            end: (pos + token.len()) as u32,
                            offset: 0,
                            count: 0,
                        });
                        lists.push(Vec::new());
                        ids.insert(token, id);
                        id
                    };
                    let list = &mut lists[term];
                    if list.last() != Some(&rank) {
                        list.push(rank);
                    }
                }
                if line.len() >= 3 {
                    lines.push(Line {
                        file: file as u32,
                        start: start as u32,
                        end: (start + line.len()) as u32,
                    });
                }
                start += line.len() + 1;
            }
        }
        drop(ids);
        keys.sort_unstable();
        keys.dedup();
        keys.shrink_to_fit();
        lines.shrink_to_fit();
        terms.shrink_to_fit();
        let mut postings = Vec::with_capacity(lists.iter().map(Vec::len).sum());
        for (term, list) in terms.iter_mut().zip(lists) {
            term.offset = postings.len().try_into().map_err(|_| invalid())?;
            term.count = list.len().try_into().map_err(|_| invalid())?;
            postings.extend_from_slice(&list);
        }
        Ok(self.attach(Tables {
            lines: lines.into(),
            terms: terms.into(),
            keys: keys.into(),
            postings: postings.into(),
        }))
    }

    pub(super) fn attach<'b>(&self, tables: Tables<'b>) -> Words<'b>
    where
        'a: 'b,
    {
        let count = tables.lines.len();
        Words {
            store: self.store,
            digest: self.digest,
            bits: vec![0; count.div_ceil(64)],
            dirty: vec![0; count.div_ceil(4096)],
            tables,
            selected: vec![],
            hits: vec![],
            files: vec![],
        }
    }
}

trait Heap {
    fn heap(&self) -> usize;
}
impl<T: Clone> Heap for Cow<'_, [T]> {
    fn heap(&self) -> usize {
        match self {
            Cow::Borrowed(_) => 0,
            Cow::Owned(data) => data.capacity() * size_of::<T>(),
        }
    }
}

impl Words<'_> {
    pub fn allocated_bytes(&self) -> usize {
        self.tables.lines.heap()
            + self.tables.terms.heap()
            + self.tables.keys.heap()
            + self.tables.postings.heap()
            + (self.hits.capacity() + self.selected.capacity()) * 4
            + self.files.capacity() * size_of::<usize>()
            + (self.bits.capacity() + self.dirty.capacity()) * 8
    }

    pub fn term_count(&self) -> usize {
        self.tables.terms.len()
    }

    fn lookup(&mut self, needle: &[u8]) {
        let n = needle.len().min(5);
        let span = needle.len() - n;
        let mask = u64::MAX << (64 - 8 * n);
        let mut best = &self.tables.keys[..];
        for pos in [0, span, span / 2] {
            let low = head(&needle[pos..]);
            let high = low | !mask;
            let start = self.tables.keys.partition_point(|&v| v < low);
            let end = self.tables.keys.partition_point(|&v| v <= high);
            if end == start {
                return;
            }
            if end - start < best.len() {
                best = &self.tables.keys[start..end];
            }
            if span == 0 || best.len() == 1 {
                break;
            }
        }
        let finder = Finder::new(needle);
        for entry in best {
            let id = (entry & ID) as u32;
            let term = &self.tables.terms[id as usize];
            let text =
                &self.store.docs[term.file as usize].data[term.start as usize..term.end as usize];
            if finder.find(text).is_some() {
                self.selected.push(id);
            }
        }
    }

    fn select(&mut self, view: &View, query: &Query) -> bool {
        let Some((first, second)) = query.exact_literals() else {
            return false;
        };
        let supported = |key: &[u8]| key.len() >= 3 && key.iter().all(|&b| word(b));
        if !std::ptr::eq(view.store, self.store)
            || !supported(first)
            || !second.is_none_or(supported)
        {
            return false;
        }
        self.selected.clear();
        self.lookup(first);
        if let Some(b) = second {
            self.lookup(b);
        }
        self.selected.sort_unstable();
        self.selected.dedup();
        true
    }

    fn gather(&mut self, total_only: bool) -> usize {
        if let [id] = self.selected.as_slice() {
            return self.tables.list(*id).len();
        }
        self.hits.clear();
        let n = self
            .selected
            .iter()
            .map(|&id| self.tables.list(id).len())
            .sum::<usize>();
        if n < 256 {
            for &id in &self.selected {
                self.hits.extend_from_slice(self.tables.list(id));
            }
            self.hits.sort_unstable();
            self.hits.dedup();
            return self.hits.len();
        }
        for &id in &self.selected {
            for &line in self.tables.list(id) {
                let word = line as usize / 64;
                self.bits[word] |= 1u64 << (line % 64);
                self.dirty[word / 64] |= 1u64 << (word % 64);
            }
        }
        let mut count = 0;
        for (i, group) in self.dirty.iter_mut().enumerate() {
            let mut used = std::mem::take(group);
            while used != 0 {
                let j = i * 64 + used.trailing_zeros() as usize;
                let mut mask = std::mem::take(&mut self.bits[j]);
                count += mask.count_ones() as usize;
                if !total_only {
                    while mask != 0 {
                        self.hits.push((j * 64) as u32 + mask.trailing_zeros());
                        mask &= mask - 1;
                    }
                }
                used &= used - 1;
            }
        }
        count
    }

    pub fn count(&mut self, view: &View, query: &Query) -> io::Result<u64> {
        self.search::<true>(view, query, &mut Vec::new())
    }
    pub fn lines_into(&mut self, view: &View, query: &Query, out: &mut Vec<u8>) -> io::Result<u64> {
        out.clear();
        self.search::<false>(view, query, out)
    }
    fn search<const COUNT: bool>(
        &mut self,
        view: &View,
        query: &Query,
        out: &mut Vec<u8>,
    ) -> io::Result<u64> {
        if !self.select(view, query) {
            return if COUNT {
                view.count(query, &mut self.files)
            } else {
                view.lines(query, &mut self.files, out)
            };
        }
        let mut total = 0;
        let mut more = view.patches.iter().copied().peekable();
        let mut emit = |file: usize, line: &[u8]| {
            out.extend_from_slice(view.docs[file].name.as_bytes());
            out.push(b':');
            out.extend_from_slice(line);
            out.push(10);
        };
        let scan = |patch: super::patch::Patch, emit: &mut dyn FnMut(usize, &[u8])| {
            let file = patch.file;
            let data = patch.slice(&view.docs[file].data);
            if COUNT {
                query.count(data)
            } else {
                query.search(data, |line| {
                    emit(file, line);
                    Ok(())
                })
            }
        };
        let total_only = COUNT && view.ranks.is_empty() && view.extra.is_empty();
        let n = self.gather(total_only);
        if total_only {
            return Ok(n as u64);
        }
        let hits = if let [id] = self.selected.as_slice() {
            self.tables.list(*id)
        } else {
            &self.hits
        };
        for (i, &hit) in hits.iter().enumerate() {
            if !COUNT {
                use std::arch::x86_64::{_MM_HINT_T0, _mm_prefetch};
                if let Some(&future) = hits.get(i + 56) {
                    let p = &self.tables.lines[future as usize] as *const Line;
                    unsafe {
                        _mm_prefetch::<_MM_HINT_T0>(p.cast());
                    }
                }
                if let Some(&future) = hits.get(i + 20) {
                    let target = &self.tables.lines[future as usize];
                    let src = &self.store.docs[target.file as usize].data[target.start as usize..];
                    unsafe {
                        _mm_prefetch::<_MM_HINT_T0>(src.as_ptr().cast());
                        if let Some(byte) = src.get(64) {
                            _mm_prefetch::<_MM_HINT_T0>((byte as *const u8).cast());
                        }
                    }
                }
            }
            let line = &self.tables.lines[hit as usize];
            let old = line.file as usize;
            let file = if view.ranks.is_empty() {
                old
            } else {
                view.ranks[old]
            };
            if file == usize::MAX {
                continue;
            }
            if !view.patches.is_empty() {
                let start = line.start as usize;
                while more
                    .peek()
                    .is_some_and(|p| (p.file, p.end) <= (file, start))
                {
                    total += scan(more.next().unwrap(), &mut emit)?;
                }
                if more
                    .peek()
                    .is_some_and(|p| p.file == file && p.start <= start)
                {
                    continue;
                }
            }
            if !COUNT {
                emit(
                    file,
                    &self.store.docs[old].data[line.start as usize..line.end as usize],
                );
            }
            total += 1;
        }
        for file in more {
            total += scan(file, &mut emit)?;
        }
        Ok(total)
    }
}
