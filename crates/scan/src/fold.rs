use archmage::prelude::*;

#[derive(Debug, Clone)]
pub struct Fold {
    pattern: Box<[u8]>,
    offsets: [usize; 2],
    packed: Option<(u64, u64, u64)>,
}

fn weight(b: u8) -> u8 {
    match b {
        b'e' | b't' | b'a' | b'o' | b'i' | b'n' | b' ' | b'_' => 1,
        b's' | b'h' | b'r' | b'd' | b'l' | b'c' | b'u' => 2,
        b'0'..=b'9' | b'm' | b'f' | b'p' | b'g' | b'w' | b'y' | b'b' => 3,
        _ => 4,
    }
}

impl Fold {
    pub fn new(pattern: &[u8]) -> Option<Self> {
        if !(2..=256).contains(&pattern.len()) || !pattern.is_ascii() || pattern.contains(&b'\n') {
            return None;
        }
        let pattern = pattern.to_ascii_lowercase().into_boxed_slice();
        let first = (0..pattern.len()).max_by_key(|&i| weight(pattern[i]))?;
        let second = (0..pattern.len())
            .filter(|&i| i != first)
            .max_by_key(|&i| {
                (
                    weight(pattern[i]) + u8::from(pattern[i] != pattern[first]),
                    i.abs_diff(first),
                )
            })?;
        let packed = (pattern.len() <= 8).then(|| {
            let mut word = [0; 8];
            let mut fold = [0; 8];
            word[..pattern.len()].copy_from_slice(&pattern);
            for (m, &c) in fold.iter_mut().zip(pattern.iter()) {
                if c.is_ascii_alphabetic() {
                    *m = 32;
                }
            }
            (
                u64::from_le_bytes(fold),
                u64::MAX >> ((8 - pattern.len()) * 8),
                u64::from_le_bytes(word),
            )
        });
        Some(Self {
            packed,
            pattern,
            offsets: [first, second],
        })
    }

    pub fn pair(&self) -> Option<[u8; 2]> {
        self.pattern.as_ref().try_into().ok()
    }

    pub fn len_bytes(&self) -> usize {
        self.pattern.len()
    }

    pub fn visit<E>(
        &self,
        token: X64V3Token,
        src: &[u8],
        mut visit: impl FnMut(usize) -> Result<usize, E>,
    ) -> Result<(), E> {
        let Some(last) = src.len().checked_sub(self.pattern.len()) else {
            return Ok(());
        };
        let [a, b] = self.offsets;
        let bytes = [self.pattern[a], self.pattern[b]];
        probes(token, &src[a..=a + last], &src[b..=b + last], bytes, |at| {
            let hit = if self.pattern.len() == 2 {
                true
            } else if let Some((fold, mask, value)) = self.packed
                && let Some(word) = src[at..].first_chunk::<8>()
            {
                (u64::from_le_bytes(*word) | fold) & mask == value
            } else {
                src[at..at + self.pattern.len()].eq_ignore_ascii_case(&self.pattern)
            };
            if hit { visit(at).map(Some) } else { Ok(None) }
        })
    }
}

#[attune(wrap, import_intrinsics)]
fn probes<E>(
    _token: X64V3Token,
    left: &[u8],
    right: &[u8],
    key: [u8; 2],
    callback: impl FnMut(usize) -> Result<Option<usize>, E>,
) -> Result<(), E> {
    let mut visit = callback;
    let [a, b] = key;
    let ka = _mm256_set1_epi8(a as i8);
    let kb = _mm256_set1_epi8(b as i8);
    let ma = _mm256_set1_epi8(if a.is_ascii_lowercase() { 32 } else { 0 });
    let mb = _mm256_set1_epi8(if b.is_ascii_lowercase() { 32 } else { 0 });
    let (x, xt) = left.as_chunks::<32>();
    let (y, yt) = right.as_chunks::<32>();
    let mut floor = 0;
    for (i, (u, v)) in x.iter().zip(y).enumerate() {
        let x = _mm256_or_si256(_mm256_loadu_si256(u), ma);
        let y = _mm256_or_si256(_mm256_loadu_si256(v), mb);
        let found = _mm256_and_si256(_mm256_cmpeq_epi8(x, ka), _mm256_cmpeq_epi8(y, kb));
        let mut mask = _mm256_movemask_epi8(found) as u32;
        if mask == 0 {
            continue;
        }
        let base = i * 32;
        if floor >= base + 32 {
            continue;
        }
        mask &= u32::MAX << floor.saturating_sub(base);
        while mask != 0 {
            let at = base + mask.trailing_zeros() as usize;
            mask &= mask - 1;
            if let Some(next) = visit(at)? {
                floor = next.max(at + 1);
                if floor >= base + 32 {
                    break;
                }
                mask &= u32::MAX << (floor - base);
            }
        }
    }
    for (i, (&u, &v)) in xt.iter().zip(yt).enumerate() {
        let at = 32 * x.len() + i;
        if at >= floor && u.to_ascii_lowercase() == a && v.to_ascii_lowercase() == b {
            floor = visit(at)?.unwrap_or(at + 1);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_and_tails() {
        let Some(token) = X64V3Token::summon() else {
            return;
        };
        for key in [
            &b"me"[..],
            b"++",
            b"@",
            b"Ab_c",
            b"Longer-Needle-For-SIMD",
            b"AA",
            b"aaA",
            b"eRrOR",
            b":z",
        ] {
            let Some(fold) = Fold::new(key) else {
                assert!(key.len() < 2);
                continue;
            };
            for before in 0..68 {
                for tail in 0..36 {
                    let mut bytes = vec![b'a'; before];
                    bytes.extend(key.to_ascii_uppercase());
                    bytes.extend_from_slice(key);
                    bytes.extend(std::iter::repeat_n(b'a', tail));
                    let expected = bytes
                        .windows(key.len())
                        .enumerate()
                        .filter_map(|(i, s)| s.eq_ignore_ascii_case(key).then_some(i))
                        .collect::<Vec<_>>();
                    let mut actual = Vec::new();
                    fold.visit(token, &bytes, |i| {
                        actual.push(i);
                        Ok::<_, ()>(i + 1)
                    })
                    .unwrap();
                    assert_eq!(expected, actual);
                }
            }
        }
    }

    #[test]
    fn punctuation_is_exact() {
        let Some(token) = X64V3Token::summon() else {
            return;
        };
        let input: Vec<u8> = (0..=255).flat_map(|b| [b, b'X']).collect();
        for b in 0..=127 {
            let Some(fold) = Fold::new(&[b, b'x']) else {
                assert_eq!(b, 10);
                continue;
            };
            let mut hits = vec![];
            fold.visit(token, &input, |i| {
                hits.push(i);
                Ok::<_, ()>(i + 1)
            })
            .unwrap();
            let expected = input
                .windows(2)
                .enumerate()
                .filter_map(|(i, s)| s.eq_ignore_ascii_case(&[b, b'x']).then_some(i))
                .collect::<Vec<_>>();
            assert_eq!(hits, expected);
        }
    }
}
