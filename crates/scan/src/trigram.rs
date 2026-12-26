use archmage::prelude::*;

pub fn select(literal: &[u8]) -> usize {
    let score = |x| match x {
        b'A'..=b'Z' | b'0'..=b'9' => 3,
        b' ' | b'e' | b'a' | b'i' | b'o' | b'n' | b't' | b'_' => 0,
        b'a'..=b'z' => 1,
        _ => 2,
    };
    literal
        .windows(3)
        .enumerate()
        .max_by_key(|(_, t)| {
            score(t[0])
                + score(t[1])
                + score(t[2])
                + i32::from(t[0] != t[1])
                + i32::from(t[1] != t[2])
        })
        .map_or(0, |(i, _)| i)
}

#[attune(wrap, import_intrinsics)]
pub fn trigrams<E>(
    _token: X64V3Token,
    src: &[u8],
    key: [u8; 3],
    callback: impl FnMut(usize) -> Result<(), E>,
) -> Result<(), E> {
    if src.len() < 3 {
        return Ok(());
    }
    let mut visit = callback;
    let a = _mm256_set1_epi8(key[0] as i8);
    let b = _mm256_set1_epi8(key[1] as i8);
    let c = _mm256_set1_epi8(key[2] as i8);
    let first = src.as_chunks::<32>().0;
    let middle = src[1..].as_chunks::<32>().0;
    let (last, tail) = src[2..].as_chunks::<32>();
    for (k, ((x, y), z)) in first.iter().zip(middle).zip(last).enumerate() {
        let left = _mm256_cmpeq_epi8(_mm256_loadu_si256(x), a);
        let mid = _mm256_cmpeq_epi8(_mm256_loadu_si256(y), b);
        let right = _mm256_cmpeq_epi8(_mm256_loadu_si256(z), c);
        let mut bits =
            _mm256_movemask_epi8(_mm256_and_si256(left, _mm256_and_si256(mid, right))) as u32;
        while bits != 0 {
            visit(32 * k + bits.trailing_zeros() as usize)?;
            bits &= bits - 1;
        }
    }
    let start = src.len() - 2 - tail.len();
    for (i, t) in src[start..].windows(3).enumerate() {
        if t == key {
            visit(start + i)?;
        }
    }
    Ok(())
}

const MIX: u32 = 0x9e3779b9;

pub fn hash(t: &[u8]) -> u32 {
    u32::from_le_bytes([t[0], t[1], t[2], 0]).wrapping_mul(MIX)
}

#[attune(wrap, import_intrinsics)]
fn vector_hashes(_token: X64V3Token, src: &[u8], shift: u32, bits: &mut [u64]) -> usize {
    let multiplier = _mm256_set1_epi32(MIX as i32);
    let mask = _mm256_set1_epi32(0xffffff);
    let shifts = _mm256_set1_epi32(shift as i32);
    let mut offset = 0;
    while let Some(block) = src[offset..].first_chunk::<35>() {
        for i in 0..4 {
            let data = _mm256_loadu_si256(block[i..].first_chunk::<32>().unwrap());
            let hashes = _mm256_mullo_epi32(_mm256_and_si256(data, mask), multiplier);
            let positions = _mm256_srlv_epi32(hashes, shifts);
            let mut indices = [0u32; 8];
            _mm256_storeu_si256(&mut indices, positions);
            for idx in indices {
                bits[idx as usize / 64] |= 1 << (idx % 64);
            }
        }
        offset += 32;
    }
    offset
}

pub fn fill(src: &[u8], shift: u32, bits: &mut [u64]) {
    let start = X64V3Token::summon().map_or(0, |token| vector_hashes(token, src, shift, bits));
    for gram in src[start..].windows(3) {
        let bit = (hash(gram) >> shift) as usize;
        bits[bit / 64] |= 1 << (bit % 64);
    }
}

#[test]
fn hash_coverage() {
    let data: Vec<_> = (0..8193).map(|i| (i * 77 + i / 128) as u8).collect();
    for n in (0..140).chain([255, 256, 257, 8193]) {
        for shift in [26, 23, 19, 14] {
            let mut expected = vec![0u64; 1 << (26 - shift)];
            let mut actual = expected.clone();
            for gram in data[..n].windows(3) {
                let i = (hash(gram) >> shift) as usize;
                expected[i / 64] |= 1 << (i % 64);
            }
            fill(&data[..n], shift, &mut actual);
            assert_eq!(expected, actual);
        }
    }
}
