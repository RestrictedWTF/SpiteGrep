use archmage::prelude::*;

fn tail(a: &[u8], b: &[u8]) -> usize {
    a.iter()
        .zip(b)
        .position(|(x, y)| x != y)
        .unwrap_or_else(|| a.len().min(b.len()))
}

#[attune(wrap, import_intrinsics)]
fn wide(_token: X64V3Token, a: &[u8], b: &[u8]) -> usize {
    let left = a.as_chunks::<32>().0;
    let right = b.as_chunks::<32>().0;
    let mut at = 0;
    for (x, y) in left.as_chunks::<8>().0.iter().zip(right.as_chunks::<8>().0) {
        let diff =
            |i: usize| _mm256_xor_si256(_mm256_loadu_si256(&x[i]), _mm256_loadu_si256(&y[i]));
        let a = _mm256_or_si256(diff(0), diff(1));
        let b = _mm256_or_si256(diff(2), diff(3));
        let c = _mm256_or_si256(diff(4), diff(5));
        let d = _mm256_or_si256(diff(6), diff(7));
        let all = _mm256_or_si256(_mm256_or_si256(a, b), _mm256_or_si256(c, d));
        if _mm256_testz_si256(all, all) == 0 {
            break;
        }
        at += 8;
    }
    for (x, y) in left[at..].iter().zip(&right[at..]) {
        let same = _mm256_cmpeq_epi8(_mm256_loadu_si256(x), _mm256_loadu_si256(y));
        let mask = !(_mm256_movemask_epi8(same) as u32);
        if mask != 0 {
            return at * 32 + mask.trailing_zeros() as usize;
        }
        at += 1;
    }
    at * 32 + tail(&a[at * 32..], &b[at * 32..])
}

pub fn common_prefix(a: &[u8], b: &[u8]) -> usize {
    if let Some(token) = X64V3Token::summon() {
        wide(token, a, b)
    } else {
        tail(a, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unequal_lengths_alignments_and_every_mismatch() {
        let data = (0..1664).map(|i| (i % 251) as u8).collect::<Vec<_>>();
        for offset in [0, 1, 7, 15, 31, 32, 63] {
            let a = &data[offset..];
            let mut copy = a.to_vec();
            assert_eq!(common_prefix(a, &copy), a.len());
            for n in 0..a.len() {
                assert_eq!(common_prefix(a, &copy[..n]), n);
                assert_eq!(common_prefix(&a[..n], &copy), n);
                copy[n] ^= 128;
                assert_eq!(common_prefix(a, &copy), n);
                copy[n] ^= 128;
            }
        }
    }
}
