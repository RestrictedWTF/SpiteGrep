use engine::Query;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Arc, Weak},
};

pub struct Part {
    pub index: usize,
    pub matches: u64,
    pub end: usize,
}

pub struct ResultSet {
    key: Weak<Query>,
    pub id: u64,
    pub delta: bool,
    gap: std::ops::Range<usize>,
    change: Option<std::ops::Range<usize>>,
    count: bool,
    pub dirty: BTreeMap<usize, u64>,
    parts: Vec<Part>,
    pub bytes: Vec<u8>,
    pub total: u64,
}

impl ResultSet {
    pub fn new(q: &Arc<Query>, count: bool) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            delta: false,
            gap: 0..0,
            change: None,
            key: Arc::downgrade(q),
            count,
            parts: vec![],
            dirty: BTreeMap::new(),
            bytes: vec![],
            total: 0,
        }
    }

    pub fn patch(&mut self) -> ipc::Patch {
        ipc::Patch {
            id: self.id,
            gap: self.gap.clone(),
            range: self.change.take().unwrap_or(0..0),
        }
    }

    fn size(&self) -> usize {
        self.bytes.len() + self.parts.len() * size_of::<Part>()
    }

    fn allocation(&self) -> usize {
        self.bytes.capacity() + self.parts.capacity() * size_of::<Part>()
    }

    pub fn append(&mut self, mut parts: Vec<Part>, bytes: &[u8], limit: usize) -> bool {
        if self.size() + bytes.len() + parts.len() * size_of::<Part>() > limit {
            return false;
        }
        for part in &mut parts {
            part.end += self.bytes.len();
            self.total += part.matches;
        }
        self.parts.append(&mut parts);
        self.bytes.extend_from_slice(bytes);
        true
    }

    fn touch(&mut self, start: usize, end: usize) {
        self.change = Some(match self.change.take() {
            Some(prev) => prev.start.min(start)..prev.end.max(end),
            None => start..end,
        });
    }

    fn splice(&mut self, start: usize, end: usize, bytes: &[u8]) {
        let old = self.gap.clone();
        let width = old.len();
        if start < old.start {
            self.bytes.copy_within(start..old.start, start + width);
        } else if start > old.start {
            self.bytes.copy_within(old.end..start + width, old.start);
        }
        let after = start + bytes.len();
        let tail = end + width;
        if after > tail {
            let extra = after - tail + 512;
            let len = self.bytes.len();
            self.bytes.resize(len + extra, 0);
            self.bytes.copy_within(tail..len, tail + extra);
            self.gap = after..tail + extra;
            self.touch(start.min(old.start), len + extra);
        } else {
            self.gap = after..tail;
            self.touch(start.min(old.start), tail.max(old.end));
        }
        self.bytes[start..after].copy_from_slice(bytes);
        if self.gap.len() > 65536 {
            self.bytes.drain(self.gap.clone());
            self.gap = 0..0;
            self.change = Some(0..self.bytes.len());
        }
    }

    pub fn replace(&mut self, index: usize, matches: u64, bytes: &[u8], limit: usize) -> bool {
        let pos = self.parts.partition_point(|p| p.index < index);
        let start = if pos == 0 { 0 } else { self.parts[pos - 1].end };
        let existing = self.parts.get(pos).filter(|p| p.index == index);
        let end = existing.map_or(start, |p| p.end);
        if let Some(part) = existing
            && matches != 0
            && end - start == bytes.len()
        {
            self.total = self.total - part.matches + matches;
            self.parts[pos].matches = matches;
            let at = if start >= self.gap.start {
                start + self.gap.len()
            } else {
                start
            };
            let until = at + bytes.len();
            if &self.bytes[at..until] != bytes {
                self.bytes[at..until].copy_from_slice(bytes);
                self.touch(at, until);
            }
            return true;
        }
        let length = self.bytes.len() - self.gap.len() - (end - start) + bytes.len();
        let entries =
            self.parts.len() - usize::from(existing.is_some()) + usize::from(matches != 0);
        if length + entries * size_of::<Part>() > limit {
            return false;
        }
        if let Some(old) = existing {
            self.total -= old.matches;
            self.parts.remove(pos);
        } else if matches == 0 {
            return true;
        }
        self.splice(start, end, bytes);
        for part in &mut self.parts[pos..] {
            part.end = part.end - (end - start) + bytes.len();
        }
        if matches != 0 {
            self.parts.insert(
                pos,
                Part {
                    index,
                    matches,
                    end: start + bytes.len(),
                },
            );
            self.total += matches;
        }
        true
    }
}

#[derive(Default)]
pub struct Results(VecDeque<ResultSet>);

impl Results {
    pub fn changes(&mut self, index: usize, old: &[u8], new: &[u8]) {
        if self.0.iter().any(|set| !set.count) {
            self.mark(index, super::blocks::changed(old, new));
        } else {
            self.mark(index, 1);
        }
    }
    pub fn mark(&mut self, index: usize, blocks: u64) {
        if blocks != 0 {
            for set in &mut self.0 {
                *set.dirty.entry(index).or_default() |= if set.count { 1 } else { blocks };
            }
        }
    }

    pub fn take(&mut self, q: &Arc<Query>, count: bool, delta: bool) -> Option<ResultSet> {
        self.0.retain(|s| s.key.strong_count() != 0);
        let pos = self.0.iter().position(|s| {
            s.delta == delta && s.count == count && s.key.as_ptr() == Arc::as_ptr(q)
        })?;
        self.0.remove(pos)
    }

    pub fn save(&mut self, mut set: ResultSet, limit: usize) {
        let other = self.0.iter().map(ResultSet::allocation).sum::<usize>();
        if other + set.allocation() > limit {
            set.bytes.shrink_to_fit();
            set.parts.shrink_to_fit();
        }
        if set.allocation() > limit {
            return;
        }
        let mut used = set.allocation() + other;
        while used > limit {
            used -= self.0.pop_front().unwrap().allocation();
        }
        self.0.push_back(set);
    }
}
