use archmage::prelude::*;

#[attune(wrap, import_intrinsics)]
pub fn brief<const PAIR: bool, const CASE: bool>(
    _token: X64V3Token,
    src: &[u8],
    key: [u8; 2],
) -> u64 {
    let [a, b] = key;
    let lower = |c: u8| if CASE { c.to_ascii_lowercase() } else { c };
    let ma = _mm256_set1_epi8(if CASE && a.is_ascii_alphabetic() {
        32
    } else {
        0
    });
    let mb = _mm256_set1_epi8(if CASE && b.is_ascii_alphabetic() {
        32
    } else {
        0
    });
    let ka = _mm256_set1_epi8(lower(a) as i8);
    let kb = _mm256_set1_epi8(lower(b) as i8);
    let lf = _mm256_set1_epi8(10);
    let mut total = 0;
    let mut carry = 0;
    let offset = usize::from(PAIR);
    if src.len() <= offset || a == 10 || (PAIR && b == 10) {
        return 0;
    }
    let left = src.as_chunks::<32>().0;
    let (right, _) = src[offset..].as_chunks::<32>();
    for (x, y) in left.iter().zip(right) {
        let bytes = _mm256_loadu_si256(x);
        let nl = _mm256_movemask_epi8(_mm256_cmpeq_epi8(bytes, lf)) as u32;
        let first = _mm256_cmpeq_epi8(_mm256_or_si256(bytes, ma), ka);
        let both = if PAIR {
            let second = _mm256_cmpeq_epi8(_mm256_or_si256(_mm256_loadu_si256(y), mb), kb);
            _mm256_and_si256(first, second)
        } else {
            first
        };
        let hits = _mm256_movemask_epi8(both) as u32;
        let sum = (!nl) as u64 + hits as u64 + carry;
        total += (sum as u32 & nl).count_ones() as u64;
        carry = sum >> 32;
    }
    let tail = &src[right.len() * 32..];
    for (i, &x) in tail.iter().enumerate() {
        if x == 10 {
            total += carry;
            carry = 0;
        } else if lower(x) == lower(a)
            && (!PAIR || tail.get(i + 1).is_some_and(|&y| lower(y) == lower(b)))
        {
            carry = 1;
        }
    }
    total + carry
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runs_of_hits_and_separators() {
        let Some(token) = X64V3Token::summon() else {
            return;
        };
        let mut state = 712831u32;
        for len in 0..800 {
            let mut buf = Vec::new();
            for _ in 0..len {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                buf.push(b"AAAaAb\n\nxZ \n\n-\0A"[(state >> 28) as usize]);
            }
            for key in [*b"AA", *b"ab", *b"xZ", *b" A", *b"--", *b"zz"] {
                let expected = |n: usize, fold: bool| {
                    buf.split(|&b| b == 10)
                        .filter(|line| {
                            line.windows(n).any(|w| {
                                if fold {
                                    w.eq_ignore_ascii_case(&key[..n])
                                } else {
                                    w == &key[..n]
                                }
                            })
                        })
                        .count() as u64
                };
                assert_eq!(brief::<false, false>(token, &buf, key), expected(1, false));
                assert_eq!(brief::<true, false>(token, &buf, key), expected(2, false));
                assert_eq!(brief::<true, true>(token, &buf, key), expected(2, true));
            }
        }
    }
}
