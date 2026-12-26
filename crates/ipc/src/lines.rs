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
    transferred: usize,
}

#[derive(Default)]
struct Page {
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
                self.data[self.head + start..self.head + end].copy_from_slice(bytes);
                self.blocks[i].matches = matches;
            }
            return (prior, len);
        }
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

impl Channel {
    pub fn update_lines(&mut self, pattern: &str, lines: &mut Lines) -> io::Result<u64> {
        self.update(pattern, lines, None)
    }
    pub fn update_for_copy(
        &mut self,
        pattern: &str,
        lines: &mut Lines,
        output: &mut Vec<u8>,
    ) -> io::Result<u64> {
        self.update(pattern, lines, Some(output))
    }
    fn update(
        &mut self,
        pattern: &str,
        lines: &mut Lines,
        output: Option<&mut Vec<u8>>,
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
            |waiting| {
                if let Some(output) = output {
                    lines.prepare_copy(output, waiting);
                }
            },
        )?;
        lines.apply(base, response.slices[0], response.matches)?;
        lines.owner = Some(owner);
        Ok(lines.total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacements_keep_sorted_output() {
        let mut reference = BTreeMap::new();
        let mut page = Page {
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
