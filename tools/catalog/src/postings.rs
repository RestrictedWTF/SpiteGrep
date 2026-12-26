use super::{
    Catalog, LIMIT, Mapping, Words, invalid,
    words::{ID, Line, Tables, Term},
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice, try_cast_slice, try_from_bytes};
use std::{
    fs::File,
    io::{self, Write},
    os::windows::fs::OpenOptionsExt,
    path::Path,
};
use xxhash_rust::xxh3::{Xxh3, xxh3_128};

const MAGIC: [u8; 8] = *b"SGPOST01";

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Header {
    magic: [u8; 8],
    source: [u8; 16],
    keys: u64,
    terms: u64,
    lines: u64,
    postings: u64,
}

impl Words<'_> {
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let t = &self.tables;
        let head = Header {
            magic: MAGIC,
            source: self.digest,
            keys: t.keys.len() as u64,
            terms: t.terms.len() as u64,
            lines: t.lines.len() as u64,
            postings: t.postings.len() as u64,
        };
        let parts = [
            bytes_of(&head),
            cast_slice(&t.keys),
            cast_slice(&t.terms),
            cast_slice(&t.lines),
            cast_slice(&t.postings),
        ];
        if parts.iter().map(|part| part.len()).sum::<usize>() > LIMIT {
            return Err(invalid());
        }
        let mut file = File::options()
            .create_new(true)
            .write(true)
            .share_mode(0)
            .open(path)?;
        let mut hash = Xxh3::new();
        for bytes in parts {
            hash.update(bytes);
            file.write_all(bytes)?;
        }
        file.write_all(&hash.digest128().to_le_bytes())?;
        file.sync_all()
    }
}

fn take<'a, T: Pod>(bytes: &mut &'a [u8], n: u64) -> io::Result<&'a [T]> {
    let len = (n as usize)
        .checked_mul(size_of::<T>())
        .ok_or_else(invalid)?;
    let (part, tail) = bytes.split_at_checked(len).ok_or_else(invalid)?;
    *bytes = tail;
    try_cast_slice(part).map_err(|_| invalid())
}

impl Mapping {
    pub fn postings<'a>(&'a self, catalog: &Catalog<'a>) -> io::Result<Words<'a>> {
        let (bytes, hash) = self.map.split_at(self.map.len() - 16);
        let (head, mut rest) = bytes
            .split_at_checked(size_of::<Header>())
            .ok_or_else(invalid)?;
        let h = try_from_bytes::<Header>(head).map_err(|_| invalid())?;
        if h.magic != MAGIC
            || h.source != catalog.digest
            || h.terms > ID + 1
            || xxh3_128(bytes).to_le_bytes() != hash
        {
            return Err(invalid());
        }
        let keys = take::<u64>(&mut rest, h.keys)?;
        let terms = take::<Term>(&mut rest, h.terms)?;
        let lines = take::<Line>(&mut rest, h.lines)?;
        let postings = take::<u32>(&mut rest, h.postings)?;
        if !rest.is_empty() || !keys.is_sorted() || keys.iter().any(|&key| (key & ID) >= h.terms) {
            return Err(invalid());
        }
        let valid = |file: u32, start: u32, end: u32| {
            end.saturating_sub(start) >= 3
                && catalog
                    .store
                    .docs
                    .get(file as usize)
                    .is_some_and(|doc| end as usize <= doc.data.len())
        };
        let mut prev = None;
        for line in lines {
            if !valid(line.file, line.start, line.end)
                || prev.is_some_and(|p| p > (line.file, line.start))
            {
                return Err(invalid());
            }
            prev = Some((line.file, line.end));
        }
        let mut cursor = 0;
        for term in terms {
            if !valid(term.file, term.start, term.end)
                || term.count == 0
                || term.offset as usize != cursor
            {
                return Err(invalid());
            }
            let end = cursor + term.count as usize;
            let list = postings.get(cursor..end).ok_or_else(invalid)?;
            if list.last().is_none_or(|&id| id as usize >= lines.len())
                || list.windows(2).any(|w| w[0] >= w[1])
            {
                return Err(invalid());
            }
            cursor = end;
        }
        if cursor != postings.len() {
            return Err(invalid());
        }
        Ok(catalog.attach(Tables {
            keys: keys.into(),
            terms: terms.into(),
            lines: lines.into(),
            postings: postings.into(),
        }))
    }
}
