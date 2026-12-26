mod brief;
mod fold;
pub use brief::brief;
mod prefix;
pub use prefix::common_prefix;
mod probe;
pub use fold::Fold;
mod trigram;
use archmage::prelude::*;
pub use probe::Probe;
pub use trigram::{
    fill as fill_trigrams, hash as trigram_hash, select as select_trigram, trigrams,
};

#[derive(Clone, Copy, Debug)]
pub enum Backend {
    Scalar,
    Archmage(X64V3Token),
    #[cfg(feature = "native")]
    Ispc(X64V3Token),
    #[cfg(feature = "native")]
    Highway(X64V3Token),
}

impl Backend {
    pub fn select(name: &str) -> Option<Self> {
        match name {
            "scalar" => Some(Self::Scalar),
            "archmage" => Some(Self::Archmage(X64V3Token::summon()?)),
            #[cfg(feature = "native")]
            "ispc" => Some(Self::Ispc(X64V3Token::summon()?)),
            #[cfg(feature = "native")]
            "highway"
                if std::is_x86_feature_detected!("aes")
                    && std::is_x86_feature_detected!("pclmulqdq") =>
            {
                Some(Self::Highway(X64V3Token::summon()?))
            }
            _ => None,
        }
    }
}

impl Default for Backend {
    fn default() -> Self {
        Self::select("archmage").unwrap_or(Self::Scalar)
    }
}

#[attune(wrap, import_intrinsics)]
fn arch<const F: bool>(_token: X64V3Token, src: &[u8], out: &mut [u64], key: [u8; 4]) {
    let a = _mm256_set1_epi8(key[0] as i8);
    let b = _mm256_set1_epi8(key[1] as i8);
    let c = _mm256_set1_epi8(key[2] as i8);
    let d = _mm256_set1_epi8(key[3] as i8);
    let left = src.as_chunks::<32>().0;
    let right = src[1..].as_chunks::<32>().0;
    for ((x, y), dest) in left.iter().zip(right).zip(out) {
        let x = _mm256_loadu_si256(x);
        let y = _mm256_loadu_si256(y);
        let one = _mm256_and_si256(_mm256_cmpeq_epi8(x, a), _mm256_cmpeq_epi8(y, b));
        let two = _mm256_and_si256(_mm256_cmpeq_epi8(x, c), _mm256_cmpeq_epi8(y, d));
        let lo = _mm256_movemask_epi8(_mm256_or_si256(one, two)) as u32;
        let hi = if F {
            _mm256_movemask_epi8(_mm256_cmpeq_epi8(x, _mm256_set1_epi8(10))) as u32
        } else {
            0
        };
        *dest = lo as u64 | (u64::from(hi) << 32);
    }
}

#[cfg(feature = "native")]
unsafe extern "C" {
    fn spmd_pairs(data: *const u8, blocks: i32, out: *mut u64, key: u32, fused: i32);
    fn hwy_pairs(data: *const u8, blocks: i32, out: *mut u64, key: u32, fused: i32);
}

pub const TILE: usize = 32768;

pub fn classify<const F: bool>(backend: Backend, src: &[u8], out: &mut [u64], key: [u8; 4]) {
    assert!(src.len() <= TILE + 1);
    let n = src.len().min(TILE);
    assert_eq!(out.len(), n.div_ceil(32));
    let blocks = src.len().saturating_sub(1) / 32;
    let mut start = blocks * 32;
    if blocks != 0 {
        match backend {
            Backend::Scalar => start = 0,
            Backend::Archmage(token) => arch::<F>(token, src, &mut out[..blocks], key),
            #[cfg(feature = "native")]
            Backend::Ispc(_) | Backend::Highway(_) => {
                let kernel = if matches!(backend, Backend::Ispc(_)) {
                    spmd_pairs
                } else {
                    hwy_pairs
                };
                unsafe {
                    kernel(
                        src.as_ptr(),
                        blocks as i32,
                        out.as_mut_ptr(),
                        u32::from_le_bytes(key),
                        F as i32,
                    )
                }
            }
        }
    }
    for (k, dest) in out[start / 32..].iter_mut().enumerate() {
        let base = start + k * 32;
        let mut bits = 0u64;
        for i in base..n.min(base + 32) {
            if let Some(&y) = src.get(i + 1) {
                let x = src[i];
                if (x == key[0] && y == key[1]) || (x == key[2] && y == key[3]) {
                    bits |= 1 << (i - base);
                }
            }
            if F && src[i] == b'\n' {
                bits |= 1 << (32 + i - base);
            }
        }
        *dest = bits;
    }
}

#[attune(wrap, import_intrinsics)]
pub fn starts<E>(
    _token: X64V3Token,
    src: &[u8],
    first: [u8; 2],
    visit: impl FnMut(usize) -> Result<(), E>,
) -> Result<(), E> {
    let mut visit = visit;
    let a = _mm256_set1_epi8(first[0] as i8);
    let b = _mm256_set1_epi8(first[1] as i8);
    let (blocks, tail) = src.as_chunks::<64>();
    for (i, block) in blocks.iter().enumerate() {
        let [left, right] = block.as_chunks::<32>().0 else {
            unreachable!()
        };
        let x = _mm256_loadu_si256(left);
        let y = _mm256_loadu_si256(right);
        let lo = _mm256_or_si256(_mm256_cmpeq_epi8(x, a), _mm256_cmpeq_epi8(x, b));
        let hi = _mm256_or_si256(_mm256_cmpeq_epi8(y, a), _mm256_cmpeq_epi8(y, b));
        let mut hits =
            (_mm256_movemask_epi8(lo) as u32 as u64) | ((_mm256_movemask_epi8(hi) as u64) << 32);
        while hits != 0 {
            visit(i * 64 + hits.trailing_zeros() as usize)?;
            hits &= hits - 1;
        }
    }
    for (i, &x) in tail.iter().enumerate() {
        if x == first[0] || x == first[1] {
            visit(blocks.len() * 64 + i)?;
        }
    }
    Ok(())
}
