use super::Channel;
use std::{collections::BTreeMap, io, sync::Arc};

#[derive(Default)]
pub struct Lines {
    owner: Option<Arc<()>>,
    version: u64,
    total: u64,
    len: usize,
    pages: BTreeMap<u64, Page>,
    flat: bool,
    stage_limit: Option<usize>,
    transferred: usize,
}

#[derive(Default)]
struct Page {
    staged_at: Option<usize>,
    data: Vec<u8>,
    head: usize,
    blocks: Vec<Block>,
}

struct Block {
    key: u64,
    matches: u64,
    end: usize,
}

impl Page {
    fn replace(&mut self, key: u64, matches: u64, bytes: &[u8]) -> (u64, usize) {
        let i = self.blocks.partition_point(|b| b.key < key);
        let start = if i == 0 { 0 } else { self.blocks[i - 1].end };
        let old = self.blocks.get(i).filter(|b| b.key == key);
        let (prior, end) = old.map_or((0, start), |b| (b.matches, b.end));
        let len = end - start;
        if len == bytes.len() {
            if len != 0 {
                let block = &mut self.data[self.head + start..self.head + end];
                if self.staged_at.is_none() || block != bytes {
                    self.staged_at = None;
                    block.copy_from_slice(bytes);
                }
                self.blocks[i].matches = matches;
            }
            return (prior, len);
        }
        self.staged_at = None;
        if old.is_some() {
            self.blocks.remove(i);
        }
        let size = self.data.len();
        let next_head = (self.head + len).checked_sub(bytes.len());
        if start < size - self.head - end
            && let Some(head) = next_head.filter(|&n| n <= 8192)
        {
            self.data.copy_within(self.head..self.head + start, head);
            self.head = head;
        } else {
            let new_size = size - len + bytes.len();
            if new_size > size {
                self.data.resize(new_size, 0);
            }
            self.data
                .copy_within(self.head + end..size, self.head + start + bytes.len());
            self.data.truncate(new_size);
        }
        let at = self.head + start;
        self.data[at..at + bytes.len()].copy_from_slice(bytes);
        for block in &mut self.blocks[i..] {
            block.end = block.end - len + bytes.len();
        }
        if !bytes.is_empty() {
            self.blocks.insert(
                i,
                Block {
                    key,
                    matches,
                    end: start + bytes.len(),
                },
            );
        }
        (prior, len)
    }
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid line update")
}

fn word(input: &mut &[u8]) -> io::Result<u64> {
    let (head, rest) = input.split_first_chunk::<8>().ok_or_else(invalid)?;
    *input = rest;
    Ok(u64::from_le_bytes(*head))
}

fn record<'a>(input: &mut &'a [u8]) -> io::Result<(u64, u64, &'a [u8])> {
    let key = word(input)?;
    let len = usize::try_from(word(input)?).map_err(|_| invalid())?;
    let count = word(input)?;
    let (bytes, rest) = input.split_at_checked(len).ok_or_else(invalid)?;
    *input = rest;
    if (count == 0) != bytes.is_empty() || count > len as u64 {
        return Err(invalid());
    }
    Ok((key, count, bytes))
}

impl Lines {
    pub fn adaptive() -> Self {
        Self {
            stage_limit: Some(512 * 1024),
            ..Self::default()
        }
    }
    pub fn staging_limit(&self) -> usize {
        self.stage_limit.unwrap_or(512 * 1024)
    }
    fn observe(&mut self, staged: usize, retained: usize) {
        if let Some(limit) = &mut self.stage_limit {
            if staged - retained > 8192 {
                *limit = retained + 8192;
            } else if staged == *limit && retained == staged {
                *limit = (*limit + 8192).min(512 * 1024);
            }
        }
    }
    pub fn contiguous() -> Self {
        Self {
            flat: true,
            ..Self::default()
        }
    }
    pub fn slices(&self) -> impl Iterator<Item = &[u8]> {
        self.pages.values().map(|p| &p.data[p.head..])
    }
    pub fn as_bytes(&self) -> Option<&[u8]> {
        if self.pages.len() > 1 {
            return None;
        }
        Some(self.slices().next().unwrap_or_default())
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn matches(&self) -> u64 {
        self.total
    }
    pub fn transferred(&self) -> usize {
        self.transferred
    }
    fn prepare_copy(&self, output: &mut Vec<u8>, waiting: &dyn Fn() -> bool) {
        #[cfg(target_arch = "x86_64")]
        {
            use std::arch::x86_64::*;
            let mut budget = self.len.min(512 * 1024);
            let len = budget.min(output.capacity());
            for page in self.slices() {
                let n = page.len().min(budget);
                for group in page[..n].chunks(8192) {
                    if !waiting() {
                        return;
                    }
                    for block in group.chunks(64) {
                        unsafe {
                            _mm_prefetch::<_MM_HINT_T0>(block.as_ptr().cast());
                        }
                    }
                }
                budget -= n;
                if budget == 0 {
                    break;
                }
            }
            for start in (0..len).step_by(8192) {
                if !waiting() {
                    return;
                }
                for offset in (start..len.min(start + 8192)).step_by(64) {
                    unsafe {
                        _mm_prefetch::<_MM_HINT_T0>(output.as_ptr().add(offset).cast());
                    }
                }
            }
        }
    }

    pub fn copy_into(&self, out: &mut Vec<u8>) {
        out.clear();
        out.reserve(self.len);
        for page in self.slices() {
            super::append(page, out);
        }
    }
    fn apply(&mut self, base: u64, mut payload: &[u8], matches: u64) -> io::Result<()> {
        let size = payload.len();
        let version = word(&mut payload)?;
        let reset = word(&mut payload)?;
        if version == 0 || reset > 1 || (reset == 0 && (base == 0 || base != self.version)) {
            return Err(invalid());
        }
        let mut check = payload;
        let mut last = None;
        let mut sum = 0;
        while !check.is_empty() {
            let (key, count, _) = record(&mut check)?;
            if last.is_some_and(|prev| prev >= key) {
                return Err(invalid());
            }
            last = Some(key);
            sum += count;
        }
        if sum != matches {
            return Err(invalid());
        }
        if reset != 0 {
            self.pages.clear();
            self.total = 0;
            self.len = 0;
        }
        while !payload.is_empty() {
            let (key, count, bytes) = record(&mut payload)?;
            let bucket = if self.flat { 0 } else { key >> 10 };
            let page = self.pages.entry(bucket).or_insert_with(|| {
                let head = if self.flat { 4096 } else { 0 };
                Page {
                    staged_at: None,
                    head,
                    data: vec![0; head],
                    blocks: Vec::new(),
                }
            });
            let (prior, len) = page.replace(key, count, bytes);
            self.total = self.total - prior + count;
            self.len = self.len - len + bytes.len();
            if page.data.len() == page.head {
                self.pages.remove(&bucket);
            }
        }
        self.version = version;
        self.transferred = size;
        Ok(())
    }
}

pub struct PendingCopy<'a> {
    lines: &'a mut Lines,
    output: Vec<u8>,
    through: Option<u64>,
}

pub struct CompletedCopy {
    pub bytes: Vec<u8>,
    pub staged: usize,
    pub retained: usize,
}

impl PendingCopy<'_> {
    pub fn matches(&self) -> u64 {
        self.lines.matches()
    }
    pub fn finish(self) -> CompletedCopy {
        let mut bytes = self.output;
        let staged = bytes.len();
        let mut retained = 0;
        let mut at = 0;
        bytes.truncate(self.lines.len);
        bytes.reserve(self.lines.len - bytes.len());
        for (&key, page) in &self.lines.pages {
            let data = &page.data[page.head..];
            let end = at + data.len();
            if self.through.is_some_and(|last| key <= last) && page.staged_at == Some(at) {
                let kept = staged.saturating_sub(at).min(data.len());
                retained += kept;
                if kept < data.len() {
                    super::append_chunk::<2048>(&data[kept..], &mut bytes);
                }
            } else if end <= bytes.len() {
                bytes[at..end].copy_from_slice(data);
            } else {
                bytes.truncate(at);
                super::append_chunk::<2048>(data, &mut bytes);
            }
            at = end;
        }
        debug_assert_eq!(bytes.len(), self.lines.len);
        self.lines.observe(staged, retained);
        CompletedCopy {
            bytes,
            staged,
            retained,
        }
    }
}

impl Lines {
    fn stage(&mut self, out: &mut Vec<u8>, waiting: &dyn Fn() -> bool) -> Option<u64> {
        if self.len < 4096 {
            return None;
        }
        let limit = out.capacity().min(self.staging_limit());
        let mut through = None;
        for (&key, page) in &mut self.pages {
            let n = (limit - out.len()).min(page.data.len() - page.head);
            if n == 0 {
                break;
            }
            page.staged_at = Some(out.len());
            through = Some(key);
            for bytes in page.data[page.head..page.head + n].chunks(8192) {
                if !waiting() {
                    return through;
                }
                super::append_chunk::<2048>(bytes, out);
            }
        }
        through
    }
}

impl Channel {
    pub fn stage_copy<'a>(
        &mut self,
        pattern: &str,
        lines: &'a mut Lines,
        mut output: Vec<u8>,
    ) -> io::Result<PendingCopy<'a>> {
        output.clear();
        let mut through = None;
        self.update(pattern, lines, |lines, waiting| {
            through = lines.stage(&mut output, waiting);
        })?;
        Ok(PendingCopy {
            lines,
            output,
            through,
        })
    }
    pub fn update_lines(&mut self, pattern: &str, lines: &mut Lines) -> io::Result<u64> {
        self.update(pattern, lines, |_, _| {})
    }
    pub fn update_for_copy(
        &mut self,
        pattern: &str,
        lines: &mut Lines,
        output: &mut Vec<u8>,
    ) -> io::Result<u64> {
        self.update(pattern, lines, |lines, waiting| {
            lines.prepare_copy(output, waiting)
        })
    }
    fn update(
        &mut self,
        pattern: &str,
        lines: &mut Lines,
        prepare: impl FnOnce(&mut Lines, &dyn Fn() -> bool),
    ) -> io::Result<u64> {
        let owner = Arc::clone(&self.identity);
        let base = if lines
            .owner
            .as_ref()
            .is_some_and(|id| Arc::ptr_eq(id, &owner))
        {
            lines.version
        } else {
            0
        };
        let response = self.exchange_with(
            &format!("auto\tblocks-v1\t{base}\t{pattern}"),
            true,
            |waiting| prepare(lines, waiting),
        )?;
        lines.apply(base, response.slices[0], response.matches)?;
        lines.owner = Some(owner);
        Ok(lines.total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update_packet(version: u64, reset: bool, records: &[(u64, Vec<u8>)]) -> (Vec<u8>, u64) {
        let mut packet = version.to_le_bytes().to_vec();
        packet.extend_from_slice(&u64::from(reset).to_le_bytes());
        let mut matches = 0;
        for (key, bytes) in records {
            let count = u64::from(!bytes.is_empty());
            packet.extend_from_slice(&key.to_le_bytes());
            packet.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            packet.extend_from_slice(&count.to_le_bytes());
            packet.extend_from_slice(bytes);
            matches += count;
        }
        (packet, matches)
    }

    #[test]
    fn only_wasted_writes_reduce_the_budget() {
        let mut a = Lines::adaptive();
        let mut b = Lines::default();
        for lines in [&mut a, &mut b] {
            lines.observe(450000, 16384);
            lines.observe(3000, 3000);
        }
        assert_eq!(a.staging_limit(), 24576);
        assert_eq!(b.staging_limit(), 512 * 1024);
        a.observe(24576, 24576);
        assert_eq!(a.staging_limit(), 32768);
        a.observe(32768, 0);
        assert_eq!(a.staging_limit(), 8192);
        for _ in 0..100 {
            let n = a.staging_limit();
            a.observe(n, n);
        }
        assert_eq!(a.staging_limit(), 512 * 1024);
    }

    #[test]
    fn shifted_pages_never_reuse_stale_positions() {
        let mut lines = Lines::default();
        let (p, m) = update_packet(
            1,
            true,
            &[
                (1, vec![1; 5000]),
                (2048, vec![2; 9000]),
                (4096, vec![3; 4096]),
            ],
        );
        lines.apply(0, &p, m).unwrap();
        let mut output = Vec::with_capacity(20000);
        let through = lines.stage(&mut output, &|| true);
        let (p, m) = update_packet(
            2,
            false,
            &[
                (1, vec![1; 5001]),
                (2048, vec![2; 8999]),
                (4096, vec![3; 4096]),
            ],
        );
        lines.apply(1, &p, m).unwrap();
        let answer = PendingCopy {
            lines: &mut lines,
            through,
            output,
        }
        .finish();
        assert_eq!(answer.staged, 18096);
        assert_eq!(answer.retained, 4096);
        assert!(answer.bytes == [vec![1; 5001], vec![2; 8999], vec![3; 4096]].concat());
        let mut output = answer.bytes;
        output.fill(99);
        output.clear();
        let through = lines.stage(&mut output, &|| false);
        let (p, m) = update_packet(3, false, &[(1, vec![])]);
        lines.apply(2, &p, m).unwrap();
        let answer = PendingCopy {
            lines: &mut lines,
            through,
            output,
        }
        .finish();
        assert_eq!((answer.staged, answer.retained), (0, 0));
        assert!(answer.bytes == [vec![2; 8999], vec![3; 4096]].concat());
    }

    #[test]
    fn staged_output_matches_a_fresh_materialization() {
        use std::cell::Cell;
        for mut lines in [Lines::default(), Lines::contiguous(), Lines::adaptive()] {
            let mut expected = BTreeMap::new();
            let mut scratch = Vec::with_capacity(1);
            for i in 1u64..=256 {
                let reset = i % 61 == 1;
                if reset {
                    expected.clear();
                }
                let slot = (i * 17) % 23;
                let size =
                    [0, 1, 63, 2047, 2048, 8193, 0, 16384, 5001, 570000, 5001][i as usize % 11];
                let mut records = vec![
                    (slot * 1024, vec![i as u8; size]),
                    (slot * 1024 + 1, vec![7; 140]),
                ];
                if i % 4 == 0 {
                    records.push((29000, vec![i as u8; 97]));
                }
                for (k, v) in &records {
                    if v.is_empty() {
                        expected.remove(k);
                    } else {
                        expected.insert(*k, v.clone());
                    }
                }
                if i % 8 == 0 {
                    scratch = Vec::with_capacity(4097);
                }
                scratch.fill(0xab);
                scratch.clear();
                let left = Cell::new((i as usize * 11) % 107);
                let through = lines.stage(&mut scratch, &|| {
                    let n = left.get();
                    left.set(n.saturating_sub(1));
                    n != 0
                });
                let (packet, m) = update_packet(i, reset, &records);
                lines.apply(i - 1, &packet, m).unwrap();
                let result = PendingCopy {
                    lines: &mut lines,
                    through,
                    output: scratch,
                }
                .finish();
                assert!(result.retained <= result.staged && result.staged <= 512 * 1024);
                if reset {
                    assert_eq!(result.retained, 0);
                }
                assert_eq!(lines.matches(), expected.len() as u64);
                assert!(
                    result.bytes.iter().eq(expected.values().flatten()),
                    "version {i}"
                );
                scratch = result.bytes;
            }
        }
    }

    #[test]
    fn replacements_keep_sorted_output() {
        let mut reference = BTreeMap::new();
        let mut page = Page {
            staged_at: None,
            head: 4096,
            data: vec![0; 4096],
            blocks: vec![],
        };
        for i in 0..600 {
            let key = (i * 29) % 31;
            let bytes = vec![
                i as u8;
                match i % 9 {
                    0 => 0,
                    1 => 9001,
                    _ => i as usize % 45 + 1,
                }
            ];
            let old = reference.insert(key, bytes.clone()).unwrap_or_default();
            assert_eq!(
                page.replace(key, bytes.len() as u64, &bytes),
                (old.len() as u64, old.len())
            );
            assert!(
                reference
                    .values()
                    .flatten()
                    .eq(page.data[page.head..].iter())
            );
        }
    }

    #[test]
    fn reject_invalid_updates_before_modifying_lines() {
        let mut lines = Lines::contiguous();
        let packet = |nums: &[u64]| {
            nums.iter()
                .flat_map(|n| n.to_le_bytes())
                .collect::<Vec<_>>()
        };
        let first = packet(&[1, 1, 5, 8, 1, 11]);
        lines.apply(0, &first, 1).unwrap();
        for broken in [
            packet(&[2, 0, 5, 0, 0, 4, 0, 0]),
            packet(&[2, 0, 5, 0, 0, 6, 7, 1]),
            packet(&[2, 0, 1, u64::MAX, 1]),
            packet(&[2, 2]),
            packet(&[2, 0, 1, 0, 1]),
        ] {
            assert!(lines.apply(1, &broken, 0).is_err());
        }
        assert!(lines.apply(1, &first, 2).is_err());
        assert!(lines.apply(0, &packet(&[2, 0]), 0).is_err());
        assert_eq!(lines.as_bytes(), Some(11u64.to_le_bytes().as_slice()));
        assert_eq!(lines.matches(), 1);
    }
}
