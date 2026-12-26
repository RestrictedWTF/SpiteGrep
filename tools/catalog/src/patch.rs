use memchr::{memchr, memrchr};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Patch {
    pub file: usize,
    pub start: usize,
    pub end: usize,
}

impl Patch {
    pub fn slice<'a>(&self, data: &'a [u8]) -> &'a [u8] {
        &data[self.start..self.end.min(data.len())]
    }
}

pub(super) fn spans(changes: &[Patch], file: usize) -> Range<usize> {
    changes.partition_point(|p| p.file < file)..changes.partition_point(|p| p.file <= file)
}

pub(super) fn replace(changes: &mut Vec<Patch>, file: usize, before: &[u8], after: &[u8]) {
    let range = spans(changes, file);
    let first = range.start;
    changes.drain(range);
    let mut pos = first;
    let shared = before.len().min(after.len());
    let last = before.len().max(after.len());
    let mut cursor = 0;
    while cursor < last {
        let mut bound = (cursor + 4096).min(shared);
        if bound == shared {
            bound = last;
        }
        if bound <= shared && before[cursor..bound] == after[cursor..bound] {
            cursor = bound;
            continue;
        }
        let start = memrchr(10, &after[cursor..bound.min(shared)])
            .filter(|&i| before[cursor..cursor + i + 1] == after[cursor..cursor + i + 1])
            .map_or_else(
                || memrchr(10, &before[..cursor]).map_or(0, |i| i + 1),
                |i| cursor + i + 1,
            );
        let mut end = last;
        if bound < shared
            && pos - first < 16
            && let Some(i) = memchr(10, &before[bound..shared])
            && after[bound + i] == 10
        {
            end = bound + i + 1;
        }
        if pos > first && changes[pos - 1].end == start {
            changes[pos - 1].end = end;
        } else {
            changes.insert(pos, Patch { file, start, end });
            pos += 1;
        }
        cursor = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_cover_changes_between_shared_line_boundaries() {
        let mut seed = 32u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as usize
        };
        let mut patches = vec![];
        replace(&mut patches, 0, b"", b"first");
        replace(&mut patches, 2, b"last", b"");
        for round in 0..400 {
            let len = if round < 20 {
                [0, 1, 4095, 4096, 4097][round % 5]
            } else {
                next() % 200000
            };
            let mut a = vec![b'x'; len];
            if round % 5 != 0 {
                for i in (next() % 200..len).step_by(1 + next() % 5900) {
                    a[i] = 10;
                }
            }
            let delta = next() % 1500;
            let mut b = a.clone();
            b.resize(
                match round % 3 {
                    0 => len,
                    1 => len.saturating_sub(delta),
                    _ => len + delta,
                },
                10,
            );
            if !b.is_empty() {
                for _ in 0..next() % 80 {
                    let index = next() % b.len();
                    b[index] = [b'y', 10, 255][next() % 3];
                }
            }
            replace(&mut patches, 1, &a, &b);
            assert_eq!(patches[0].file, 0);
            assert_eq!(patches.last().unwrap().file, 2);
            let mut at = 0;
            for patch in &patches[spans(&patches, 1)] {
                assert!(patch.start >= at && patch.end > patch.start);
                assert!(a[at..patch.start] == b[at..patch.start]);
                for data in [&a, &b] {
                    assert!(patch.start == 0 || data[patch.start - 1] == 10);
                    assert!(patch.end >= data.len() || data[patch.end - 1] == 10);
                    let _ = patch.slice(data);
                }
                at = patch.end;
            }
            assert!(a[at.min(a.len())..] == b[at.min(b.len())..]);
        }
    }
}
