use archmage::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    First([u8; 2]),
    Pair(usize, usize, [u8; 4]),
}

impl Probe {
    pub fn choose(src: &[u8], a: &[u8], b: &[u8]) -> Self {
        let first = Self::First([a[0], b[0]]);
        let width = a.len().min(b.len()).min(32);
        if src.len() < 512 || width < 2 {
            return first;
        }
        let mut counts = [1u32; 256];
        for i in 0..8 {
            let start = (src.len() / 8) * i;
            for &x in &src[start..start + 64] {
                counts[x as usize] += 1;
            }
        }
        let freq = |x: u8| counts[x as usize];
        let density = freq(a[0]) + if a[0] != b[0] { freq(b[0]) } else { 0 };
        if a[0] != b[0] && density <= 6 {
            return first;
        }
        let mut best = u32::MAX;
        let mut choice = first;
        for i in 0..width {
            for j in i + 1..width {
                let mut score = freq(a[i]) * freq(a[j]);
                if a[i] != b[i] || a[j] != b[j] {
                    score += freq(b[i]) * freq(b[j]);
                }
                if score < best {
                    best = score;
                    choice = Self::Pair(i, j, [a[i], a[j], b[i], b[j]]);
                }
            }
        }
        if best * 4 < density * 512 {
            choice
        } else {
            first
        }
    }

    pub fn visit<E>(
        self,
        token: X64V3Token,
        src: &[u8],
        callback: impl FnMut(usize) -> Result<(), E>,
    ) -> Result<(), E> {
        match self {
            Self::First(key) => super::starts(token, src, key, callback),
            Self::Pair(i, j, key) => {
                assert!(i < j);
                if j >= src.len() {
                    return Ok(());
                }
                let left = &src[i..src.len() - (j - i)];
                let right = &src[j..];
                if key[..2] == key[2..] {
                    pairs::<true, _>(token, left, right, key, callback)
                } else {
                    pairs::<false, _>(token, left, right, key, callback)
                }
            }
        }
    }
}

#[attune(wrap, import_intrinsics)]
fn pairs<const SHARED: bool, E>(
    _token: X64V3Token,
    left: &[u8],
    right: &[u8],
    key: [u8; 4],
    callback: impl FnMut(usize) -> Result<(), E>,
) -> Result<(), E> {
    let mut visit = callback;
    let a = _mm256_set1_epi8(key[0] as i8);
    let b = _mm256_set1_epi8(key[1] as i8);
    let c = _mm256_set1_epi8(key[2] as i8);
    let d = _mm256_set1_epi8(key[3] as i8);
    let (xs, xt) = left.as_chunks::<32>();
    let (ys, yt) = right.as_chunks::<32>();
    for (k, (x, y)) in xs.iter().zip(ys).enumerate() {
        let x = _mm256_loadu_si256(x);
        let y = _mm256_loadu_si256(y);
        let one = _mm256_and_si256(_mm256_cmpeq_epi8(x, a), _mm256_cmpeq_epi8(y, b));
        let hit = if SHARED {
            one
        } else {
            let two = _mm256_and_si256(_mm256_cmpeq_epi8(x, c), _mm256_cmpeq_epi8(y, d));
            _mm256_or_si256(one, two)
        };
        let mut bits = _mm256_movemask_epi8(hit) as u32;
        while bits != 0 {
            visit(k * 32 + bits.trailing_zeros() as usize)?;
            bits &= bits - 1;
        }
    }
    for (k, (&x, &y)) in xt.iter().zip(yt).enumerate() {
        if (x == key[0] && y == key[1]) || (x == key[2] && y == key[3]) {
            visit(xs.len() * 32 + k)?;
        }
    }
    Ok(())
}
