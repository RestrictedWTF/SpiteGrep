use super::Channel;
use std::{collections::BTreeMap, io, sync::Arc};

#[derive(Default)]
pub struct Lines {
    owner: Option<Arc<()>>,
    request: String,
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
        self.finish_at(0, 0)
    }
    fn finish_at(self, start: usize, padding: usize) -> CompletedCopy {
        let mut bytes = self.output;
        let available = bytes.len();
        let staged = available - padding;
        let mut retained = 0;
        let mut at = start;
        let target = self.lines.len + start;
        bytes.truncate(target);
        bytes.reserve(target - bytes.len());
        for (&key, page) in &self.lines.pages {
            let data = &page.data[page.head..];
            let end = at + data.len();
            if self.through.is_some_and(|last| key <= last) && page.staged_at == Some(at) {
                let kept = available.saturating_sub(at).min(data.len());
                retained += kept;
                if kept < data.len() {
                    super::append_chunk::<2048, false>(&data[kept..], &mut bytes);
                }
            } else if end <= bytes.len() {
                bytes[at..end].copy_from_slice(data);
            } else {
                bytes.truncate(at);
                super::append_chunk::<2048, false>(data, &mut bytes);
            }
            at = end;
        }
        debug_assert_eq!(bytes.len(), target);
        self.lines.observe(staged, retained);
        CompletedCopy {
            bytes,
            staged,
            retained,
        }
    }
}

impl Lines {
    fn stage<const CACHED: bool>(
        &mut self,
        out: &mut Vec<u8>,
        waiting: &dyn Fn() -> bool,
    ) -> Option<u64> {
        if self.len < 4096 {
            return None;
        }
        let limit = out.capacity().min(self.staging_limit() + out.len());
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
                super::append_chunk::<2048, CACHED>(bytes, out);
            }
        }
        through
    }
}

pub struct PendingWindow<'a> {
    copy: PendingCopy<'a>,
    padding: usize,
    original: usize,
}

pub struct CompletedWindow {
    storage: Vec<u8>,
    start: usize,
    pub staged: usize,
    pub retained: usize,
}

impl CompletedWindow {
    pub fn bytes(&self) -> &[u8] {
        &self.storage[self.start..]
    }
    pub fn recycle(mut self) -> Vec<u8> {
        self.storage.clear();
        self.storage
    }
}

impl PendingWindow<'_> {
    pub fn matches(&self) -> u64 {
        self.copy.matches()
    }
    fn origin(&self) -> usize {
        let old = self.padding;
        let new = self.copy.lines.len;
        if old == 0 || new == self.original || new.abs_diff(self.original) > old {
            return old;
        }
        let alt = old + self.original - new;
        let available = self.copy.output.len();
        if available <= old || alt > available {
            return old;
        }
        let mut at = 0;
        let mut fixed = 0;
        let mut shifted = 0;
        for (&key, page) in &self.copy.lines.pages {
            if self.copy.through.is_none_or(|last| key > last) || at >= available {
                break;
            }
            let n = page.data.len() - page.head;
            if let Some(pos) = page.staged_at {
                let keep = available.saturating_sub(pos).min(n);
                if pos == at + old {
                    fixed += keep;
                } else if pos == at + alt {
                    shifted += keep;
                }
            }
            at += n;
        }
        if shifted > fixed { alt } else { old }
    }
    pub fn finish(self) -> CompletedWindow {
        let start = self.origin();
        let copy = self.copy.finish_at(start, self.padding);
        CompletedWindow {
            storage: copy.bytes,
            start,
            staged: copy.staged,
            retained: copy.retained,
        }
    }
}

#[cfg(feature = "experimental-staging")]
#[derive(Default)]
pub(super) struct WindowHistory {
    previous: Option<(usize, std::time::Instant)>,
    #[cfg(feature = "timing")]
    cached: bool,
}

#[cfg(feature = "experimental-staging")]
impl WindowHistory {
    fn record(&mut self, address: usize, now: std::time::Instant) -> bool {
        let recent = self
            .previous
            .replace((address, now))
            .is_some_and(|(prior, start)| {
                prior == address
                    && now
                        .checked_duration_since(start)
                        .is_some_and(|gap| gap < std::time::Duration::from_micros(600))
            });
        #[cfg(feature = "timing")]
        {
            self.cached = recent;
        }
        recent
    }
}

impl Channel {
    #[cfg(all(feature = "timing", feature = "experimental-staging"))]
    pub fn window_cached(&self) -> bool {
        self.window.cached
    }

    pub fn stage_window<'a>(
        &mut self,
        pattern: &str,
        lines: &'a mut Lines,
        mut output: Vec<u8>,
    ) -> io::Result<PendingWindow<'a>> {
        let mut padding = 0;
        let original = lines.len;
        #[cfg(feature = "experimental-staging")]
        let mut history = std::mem::take(&mut self.window);
        let mut through = None;
        output.clear();
        self.update(pattern, lines, |lines, waiting| {
            if original >= 32768 && output.capacity() >= 1024 {
                padding = 1024;
                output.resize(padding, 0);
            }
            #[cfg(feature = "experimental-staging")]
            if history.record(output.as_ptr().addr(), std::time::Instant::now()) {
                through = lines.stage::<true>(&mut output, waiting);
                return;
            }
            through = lines.stage::<false>(&mut output, waiting);
        })?;
        #[cfg(feature = "experimental-staging")]
        {
            self.window = history;
        }
        Ok(PendingWindow {
            copy: PendingCopy {
                lines,
                output,
                through,
            },
            padding,
            original,
        })
    }
    pub fn stage_copy<'a>(
        &mut self,
        pattern: &str,
        lines: &'a mut Lines,
        mut output: Vec<u8>,
    ) -> io::Result<PendingCopy<'a>> {
        output.clear();
        let mut through = None;
        self.update(pattern, lines, |lines, waiting| {
            through = lines.stage::<false>(&mut output, waiting);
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
        use std::fmt::Write;
        let current = lines
            .owner
            .as_ref()
            .is_some_and(|id| Arc::ptr_eq(id, &self.identity));
        let base = if current { lines.version } else { 0 };
        let mut request = std::mem::take(&mut lines.request);
        write!(request, "auto\tblocks-v1\t{base}\t{pattern}").unwrap();
        let response = self.exchange_with(&request, true, |waiting| prepare(lines, waiting));
        if request.capacity() <= 4096 {
            request.clear();
            lines.request = request;
        }
        let response = response?;
        lines.apply(base, response.slices[0], response.matches)?;
        if !current {
            lines.owner = Some(Arc::clone(&self.identity));
        }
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
    fn requests_reuse_storage_but_never_cross_connections() {
        let name = format!("frames-{}", std::process::id());
        let listener = crate::Listener::bind(&name).unwrap();
        let worker = std::thread::spawn(move || {
            let mut frames = Vec::new();
            listener
                .run(|request, out| {
                    let version = if frames.is_empty() {
                        u64::MAX
                    } else {
                        frames.len() as u64
                    };
                    frames.push(request.to_string());
                    let (data, matches) = update_packet(version, true, &[(1, b"hit\n".to_vec())]);
                    out(&data, None)?;
                    Ok(matches)
                })
                .unwrap();
            frames
        });
        let mut lines = Lines::default();
        let mut client = Channel::overlap(&name).unwrap();
        assert_eq!(client.update_lines("a", &mut lines).unwrap(), 1);
        assert!(client.update_lines("invalid\n", &mut lines).is_err());
        assert!(lines.request.is_empty());
        assert_eq!(client.update_lines("longer", &mut lines).unwrap(), 1);
        let buffer = lines.request.as_ptr();
        assert_eq!(client.update_lines("b", &mut lines).unwrap(), 1);
        assert_eq!(buffer, lines.request.as_ptr());
        drop(client);
        let mut client = Channel::overlap(&name).unwrap();
        let long = "q".repeat(8192);
        assert_eq!(client.update_lines(&long, &mut lines).unwrap(), 1);
        assert_eq!(lines.request.capacity(), 0);
        assert_eq!(client.update_lines("c", &mut lines).unwrap(), 1);
        drop(client);
        crate::request(&name, "stop", io::sink()).unwrap();
        let frames = worker.join().unwrap();
        assert_eq!(
            frames,
            [
                "auto\tblocks-v1\t0\ta",
                "auto\tblocks-v1\t18446744073709551615\tlonger",
                "auto\tblocks-v1\t1\tb",
                &format!("auto\tblocks-v1\t0\t{long}"),
                "auto\tblocks-v1\t3\tc",
            ]
        );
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
        let through = lines.stage::<false>(&mut output, &|| true);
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
        let through = lines.stage::<false>(&mut output, &|| false);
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

    #[cfg(feature = "experimental-staging")]
    #[test]
    fn cached_staging_requires_recent_reuse() {
        use std::time::{Duration, Instant};
        let mut history = WindowHistory::default();
        let t = Instant::now();
        let at = |n| t + Duration::from_micros(n);
        assert!(!history.record(1, t));
        assert!(history.record(1, at(599)));
        assert!(!history.record(1, at(1199)));
        assert!(!history.record(2, at(1200)));
        assert!(history.record(2, at(1201)));
        assert!(!history.record(2, at(250000)));
        assert!(!history.record(2, t));
    }

    #[test]
    fn cached_and_streaming_appends_match_at_every_alignment() {
        let source: Vec<u8> = (0..8300).map(|i| (i % 251) as u8).collect();
        let mut cached = Vec::with_capacity(source.len());
        let mut streamed = Vec::with_capacity(source.len());
        for start in 0..64 {
            for len in [0, 1, 2047, 2048, 2049, 2303, 2304, 2305, 8191, 8192, 8193] {
                let input = &source[63 - start..][..len];
                cached.clear();
                streamed.clear();
                cached.resize(start, 0xbd);
                streamed.resize(start, 0xbd);
                crate::append_chunk::<2048, true>(input, &mut cached);
                crate::append_chunk::<2048, false>(input, &mut streamed);
                assert_eq!(cached, streamed);
                assert_eq!(&cached[..start], &[0xbd; 64][..start]);
                assert_eq!(&cached[start..], input);
            }
        }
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
                let through = lines.stage::<false>(&mut scratch, &|| {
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
    fn window_keeps_displaced_pages_without_borrowing() {
        use std::cell::Cell;
        for shift in [-1025isize, -1024, -76, 0, 76, 1024, 1025] {
            for steps in [0, 1, 2, 3, 4, 15] {
                let mut lines = Lines::default();
                let (p, m) = update_packet(
                    1,
                    true,
                    &[
                        (1, vec![9; 2048]),
                        (2048, vec![5; 10000]),
                        (4096, vec![6; 32000]),
                    ],
                );
                lines.apply(0, &p, m).unwrap();
                let original = lines.len();
                let mut output = Vec::with_capacity(70000);
                output.resize(1024, 0xa5);
                let left = Cell::new(steps);
                let through =
                    lines.stage::<{ cfg!(feature = "experimental-staging") }>(&mut output, &|| {
                        let n = left.get();
                        left.set(n - 1);
                        n > 0
                    });
                let next = 2048usize.checked_add_signed(shift).unwrap();
                let (p, m) = update_packet(2, false, &[(1, vec![4; next])]);
                lines.apply(1, &p, m).unwrap();
                let answer = PendingWindow {
                    copy: PendingCopy {
                        lines: &mut lines,
                        output,
                        through,
                    },
                    padding: 1024,
                    original,
                }
                .finish();
                assert!(answer.retained <= answer.staged);
                if steps == 15 {
                    let eligible = shift.unsigned_abs() <= 1024;
                    assert_eq!(answer.retained, if eligible { 42000 } else { 0 });
                    assert_eq!(
                        answer.start,
                        if eligible {
                            1024usize.checked_add_signed(-shift).unwrap()
                        } else {
                            1024
                        }
                    );
                }
                drop(lines);
                assert_eq!(
                    answer.bytes(),
                    [vec![4; next], vec![5; 10000], vec![6; 32000]].concat()
                );
                assert!(answer.recycle().is_empty());
            }
        }
    }

    #[test]
    fn window_matches_a_fresh_copy_after_several_changes() {
        use std::cell::Cell;
        for mut lines in [Lines::default(), Lines::contiguous(), Lines::adaptive()] {
            let mut expected = BTreeMap::new();
            let mut scratch = Vec::with_capacity(1024);
            for i in 1u64..=512 {
                let reset = i % 41 == 1;
                if reset {
                    expected.clear();
                }
                let slot = (i * 31) % 47;
                let len = [0, 913, 1024, 0, 56500, 619, 127, 20000, 99, 1023, 0][i as usize % 11];
                let records = [
                    (slot * 1024, vec![i as u8; len]),
                    (slot * 1024 + 1, vec![i as u8; (i % 1025) as usize]),
                    (65000, vec![67; 65000]),
                ];
                for (k, v) in &records {
                    if v.is_empty() {
                        expected.remove(k);
                    } else {
                        expected.insert(*k, v.clone());
                    }
                }
                if i % 17 == 0 {
                    scratch = Vec::with_capacity(1024 + 8192);
                }
                let original = lines.len();
                scratch.resize(1024, 0xff);
                let remaining = Cell::new((i * 23) % 133);
                let through = lines.stage::<{ cfg!(feature = "experimental-staging") }>(
                    &mut scratch,
                    &|| {
                        let n = remaining.get();
                        remaining.set(n.saturating_sub(1));
                        n > 0
                    },
                );
                let (p, m) = update_packet(i, reset, &records);
                lines.apply(i - 1, &p, m).unwrap();
                let answer = PendingWindow {
                    copy: PendingCopy {
                        lines: &mut lines,
                        output: scratch,
                        through,
                    },
                    padding: 1024,
                    original,
                }
                .finish();
                assert!(answer.retained <= answer.staged && answer.staged <= 512 * 1024);
                if reset {
                    assert_eq!(answer.retained, 0);
                }
                assert!(
                    answer.bytes().iter().eq(expected.values().flatten()),
                    "version {i}"
                );
                scratch = answer.recycle();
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
