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
    let mut probes = 0;
    while cursor < last {
        let diff = cursor + scan::common_prefix(&before[cursor..], &after[cursor..]);
        if diff == last {
            break;
        }
        let start = memrchr(10, &before[cursor..diff]).map_or(cursor, |i| cursor + i + 1);
        probes += 1;
        let mut end = last;
        if probes < 16 && diff < shared {
            let mut check = diff + 1;
            for _ in 0..8 {
                let Some(i) = memchr(10, &before[check..shared]) else {
                    break;
                };
                check += i + 1;
                if after[check - 1] == 10 {
                    end = check;
                    break;
                }
            }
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
    fn same_size_edits_preserve_untouched_lines() {
        let mut patches = Vec::new();
        let a = b"old\nline B\nC\nD\nend";
        let b = b"new\nline B\nX\nD\nEND";
        replace(&mut patches, 0, a, b);
        let parts = patches
            .iter()
            .map(|patch| patch.slice(b))
            .collect::<Vec<_>>();
        assert_eq!(parts, [b"new\n".as_slice(), b"X\n", b"END"]);
        replace(&mut patches, 0, b, b);
        assert!(patches.is_empty());
        replace(&mut patches, 0, b"line\na\nb\nc\n", b"line\na-b\nc\n");
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].slice(b"line\na-b\nc\n"), b"a-b\n");
    }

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
