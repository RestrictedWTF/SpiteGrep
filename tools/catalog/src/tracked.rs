use super::{View, Words, invalid};
use engine::Query;
use std::{collections::BTreeMap, io};

#[derive(Default)]
struct Basis {
    bytes: Vec<u8>,
    offsets: Vec<(usize, usize)>,
}

fn emit(bytes: &mut Vec<u8>, name: &str, line: &[u8]) {
    bytes.extend_from_slice(name.as_bytes());
    bytes.push(b':');
    bytes.extend_from_slice(line);
    bytes.push(10);
}

impl Basis {
    fn load(query: &Query, view: &View, rank: usize) -> io::Result<Self> {
        let name = &view.docs[rank].name;
        let mut basis = Self::default();
        if let Ok(old) = view
            .store
            .docs
            .binary_search_by(|d| d.name.as_str().cmp(name))
        {
            let source = view.store.docs[old].data.as_slice();
            query.search(source, |line| {
                let pos = line.as_ptr().addr() - source.as_ptr().addr();
                basis.offsets.push((pos, basis.bytes.len()));
                emit(&mut basis.bytes, name, line);
                Ok(())
            })?;
        }
        Ok(basis)
    }
    fn render(&self, query: &Query, view: &View, block: &mut Block) -> io::Result<()> {
        let doc = &view.docs[block.rank];
        let mut cursor = 0;
        let mut matches = 0;
        let offset = |i: usize| {
            self.offsets
                .get(i)
                .map_or(self.bytes.len(), |entry| entry.1)
        };
        for part in &view.patches[super::patch::spans(&view.patches, block.rank)] {
            let first = self
                .offsets
                .partition_point(|&(start, _)| start < part.start);
            block
                .bytes
                .extend_from_slice(&self.bytes[offset(cursor)..offset(first)]);
            matches += (first - cursor) as u64;
            matches += query.search(part.slice(&doc.data), |line| {
                emit(&mut block.bytes, &doc.name, line);
                Ok(())
            })?;
            cursor = self.offsets.partition_point(|&(start, _)| start < part.end);
        }
        block.bytes.extend_from_slice(&self.bytes[offset(cursor)..]);
        block.hits = matches + (self.offsets.len() - cursor) as u64;
        Ok(())
    }
}

#[derive(Default)]
struct Block {
    rank: usize,
    replaced: std::ops::Range<usize>,
    same: bool,
    unchanged: bool,
    hits: u64,
    bytes: Vec<u8>,
}

pub(super) struct Tracked {
    pub query: Query,
    blocks: Vec<Block>,
    initial: Vec<u8>,
    ends: Vec<(usize, u64)>,
    base: BTreeMap<usize, Basis>,
    changes: Vec<usize>,
    total: u64,
    size: usize,
    valid: bool,
}

impl Tracked {
    pub fn new(query: Query) -> Self {
        Self {
            query,
            blocks: vec![],
            initial: vec![],
            ends: vec![],
            base: BTreeMap::new(),
            changes: vec![],
            total: 0,
            size: 0,
            valid: false,
        }
    }

    pub fn invalidate(&mut self) {
        self.valid = false;
        self.changes.clear();
        self.blocks.clear();
        self.initial.clear();
        self.ends.clear();
        self.base.clear();
    }

    pub fn changed(&mut self, rank: usize) {
        if self.valid
            && let Err(i) = self.changes.binary_search(&rank)
        {
            self.changes.insert(i, rank);
        }
    }

    fn rebuild(&mut self, index: &mut Words, view: &View) -> io::Result<()> {
        let mut data = vec![];
        let total = index.lines_into(view, &self.query, &mut data)?;
        self.invalidate();
        let mut rank = 0;
        self.ends.resize(view.docs.len() + 1, (0, 0));
        let mut hits = 0;
        for record in data.split_inclusive(|&c| c == 10) {
            let colon = memchr::memchr(b':', record).ok_or_else(invalid)?;
            let name = &record[..colon];
            while view
                .docs
                .get(rank)
                .is_some_and(|d| d.name.as_bytes() < name)
            {
                rank += 1;
            }
            if view
                .docs
                .get(rank)
                .is_none_or(|d| d.name.as_bytes() != name)
            {
                return Err(invalid());
            }
            self.ends[rank + 1].0 += record.len();
            self.ends[rank + 1].1 += 1;
            hits += 1;
        }
        if hits != total {
            return Err(invalid());
        }
        self.total = total;
        self.size = data.len();
        self.initial = data;
        for i in 1..self.ends.len() {
            self.ends[i].0 += self.ends[i - 1].0;
            self.ends[i].1 += self.ends[i - 1].1;
        }
        self.valid = true;
        Ok(())
    }

    pub fn update(&mut self, index: &mut Words, view: &View) -> io::Result<u64> {
        if !self.valid {
            self.rebuild(index, view)?;
        }
        for &rank in &self.changes {
            let pos = self
                .blocks
                .binary_search_by_key(&rank, |b| b.rank)
                .unwrap_or_else(|i| {
                    let (start, first) = self.ends[rank];
                    let (end, last) = self.ends[rank + 1];
                    self.total -= last - first;
                    self.size -= end - start;
                    self.blocks.insert(
                        i,
                        Block {
                            rank,
                            replaced: start..end,
                            same: true,
                            ..Default::default()
                        },
                    );
                    i
                });
            let block = &mut self.blocks[pos];
            self.total -= block.hits;
            self.size -= block.bytes.len();
            block.bytes.clear();
            let basis = match self.base.entry(rank) {
                std::collections::btree_map::Entry::Occupied(v) => v.into_mut(),
                std::collections::btree_map::Entry::Vacant(v) => {
                    v.insert(Basis::load(&self.query, view, rank)?)
                }
            };
            basis.render(&self.query, view, block)?;
            self.total += block.hits;
            self.size += block.bytes.len();
            let was_initial = block.same;
            block.same = block.bytes == self.initial[block.replaced.clone()];
            block.unchanged = was_initial && block.same;
        }
        self.changes.clear();
        Ok(self.total)
    }

    pub fn pending(&self, changes: &mut Vec<usize>) -> bool {
        changes.clone_from(&self.changes);
        self.valid
    }

    pub fn publish(
        &self,
        version: u64,
        changes: Option<&[usize]>,
        out: &mut ipc::Sink<'_>,
    ) -> io::Result<u64> {
        let mut header = [0u8; 16];
        header[..8].copy_from_slice(&version.to_le_bytes());
        header[8..].copy_from_slice(&u64::from(changes.is_none()).to_le_bytes());
        out(&header, None)?;
        let mut total = 0;
        let mut send = |rank: usize, count: u64, data: &[u8]| {
            let mut record = [0u8; 24];
            record[..8].copy_from_slice(&((rank as u64) << 6).to_le_bytes());
            record[8..16].copy_from_slice(&(data.len() as u64).to_le_bytes());
            record[16..].copy_from_slice(&count.to_le_bytes());
            out(&record, None)?;
            total += count;
            out(data, None)
        };
        if let Some(ranks) = changes {
            for &rank in ranks {
                let pos = self
                    .blocks
                    .binary_search_by_key(&rank, |b| b.rank)
                    .map_err(|_| invalid())?;
                let block = &self.blocks[pos];
                if !block.unchanged {
                    send(rank, block.hits, &block.bytes)?;
                }
            }
        } else {
            let mut blocks = self.blocks.iter().peekable();
            for (rank, pair) in self.ends.windows(2).enumerate() {
                if let Some(b) = blocks.next_if(|b| b.rank == rank) {
                    if b.hits != 0 {
                        send(rank, b.hits, &b.bytes)?;
                    }
                } else if pair[0].1 != pair[1].1 {
                    send(
                        rank,
                        pair[1].1 - pair[0].1,
                        &self.initial[pair[0].0..pair[1].0],
                    )?;
                }
            }
        }
        Ok(total)
    }

    pub fn copy(&self, out: &mut Vec<u8>, streaming: bool) {
        out.clear();
        out.reserve(self.size);
        let mut append = |a: &[u8], b: &[u8]| {
            if streaming {
                ipc::append_slices([a, b], out);
            } else {
                out.extend_from_slice(a);
                out.extend_from_slice(b);
            }
        };
        let mut offset = 0;
        for block in &self.blocks {
            if !block.same {
                append(&self.initial[offset..block.replaced.start], &block.bytes);
                offset = block.replaced.end;
            }
        }
        append(&self.initial[offset..], &[]);
        debug_assert_eq!(out.len(), self.size);
    }
}
