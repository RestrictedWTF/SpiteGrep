use memchr::memchr;

const WIDTH: usize = 8192;
const LAST: usize = 63;

pub fn key(document: usize, block: usize) -> usize {
    document * 64 + block
}

fn cut(bytes: &[u8], block: usize, start: usize) -> usize {
    let at = (block + 1) * WIDTH;
    if block == LAST || at >= bytes.len() {
        return bytes.len();
    }
    if start >= at {
        return start;
    }
    if bytes[at - 1] == b'\n' {
        return at;
    }
    memchr(b'\n', &bytes[at..]).map_or(bytes.len(), |i| at + i + 1)
}

pub fn visit<E>(
    bytes: &[u8],
    mut mask: u64,
    mut f: impl FnMut(usize, &[u8]) -> Result<(), E>,
) -> Result<(), E> {
    let mut start = 0;
    let mut block = 0;
    while mask != 0 {
        let skip = mask.trailing_zeros() as usize;
        if skip > 0 {
            block += skip;
            mask >>= skip;
            start = cut(bytes, block - 1, start);
        }
        let end = cut(bytes, block, start);
        f(block, &bytes[start..end])?;
        mask >>= 1;
        block += 1;
        start = end;
    }
    Ok(())
}

pub fn active(bytes: &[u8]) -> u64 {
    u64::MAX >> (64 - bytes.len().div_ceil(WIDTH).clamp(1, 64))
}

pub fn affected(bytes: &[u8], edit: &ipc::Edit) -> u64 {
    let start = memchr::memrchr(b'\n', &bytes[..edit.offset]).map_or(0, |i| i + 1);
    let from = (start / WIDTH).min(LAST);
    let to = if edit.insert.len() == edit.remove {
        ((edit.offset + edit.remove) / WIDTH).min(LAST)
    } else {
        LAST
    };
    (u64::MAX << from) & (u64::MAX >> (LAST - to))
}

pub fn prefetch<const STRIDE: usize>(bytes: &[u8]) {
    #[cfg(target_arch = "x86_64")]
    for part in bytes.chunks(STRIDE) {
        use std::arch::x86_64::*;
        unsafe {
            _mm_prefetch::<_MM_HINT_T0>(part.as_ptr().cast());
        }
    }
}

fn equal(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    #[cfg(target_feature = "avx2")]
    {
        use std::arch::x86_64::*;
        let (x, r) = a.as_chunks::<256>();
        let (y, s) = b.as_chunks::<256>();
        let mut v = unsafe { _mm256_setzero_si256() };
        for (m, n) in x.iter().zip(y) {
            for i in 0..8 {
                unsafe {
                    v = _mm256_or_si256(
                        v,
                        _mm256_xor_si256(
                            _mm256_loadu_si256(m.as_ptr().add(32 * i).cast()),
                            _mm256_loadu_si256(n.as_ptr().add(32 * i).cast()),
                        ),
                    );
                }
            }
        }
        (unsafe { _mm256_testz_si256(v, v) != 0 }) && r == s
    }
    #[cfg(not(target_feature = "avx2"))]
    {
        a == b
    }
}

pub fn changed(old: &[u8], new: &[u8]) -> u64 {
    let mut a = 0;
    let mut b = 0;
    let mut mask = 0;
    let mut block = 0;
    while a < old.len() || b < new.len() {
        let end_a = cut(old, block, a);
        let end_b = cut(new, block, b);
        if !equal(&old[a..end_a], &new[b..end_b]) {
            mask |= 1 << block;
        }
        a = end_a;
        b = end_b;
        block += 1;
    }
    mask
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_boundaries_and_dirty_masks() {
        let mut original = vec![b'x'; WIDTH * 68];
        for at in [WIDTH - 1, WIDTH + 4, WIDTH * 4, WIDTH * 62 + 12, WIDTH * 66] {
            original[at] = b'\n';
        }
        let mut slots = vec![Vec::new(); 64];
        let mut previous = vec![];
        for mut next in [
            original.clone(),
            original[..WIDTH * 3].to_vec(),
            original.clone(),
            vec![10; WIDTH * 2],
            vec![],
            original,
        ] {
            for _ in 0..4 {
                let mask = changed(&previous, &next);
                visit(&next, mask, |i, s| {
                    slots[i] = s.to_vec();
                    Ok::<(), ()>(())
                })
                .unwrap();
                assert_eq!(slots.concat(), next);
                let mut pos = 0;
                for slice in &slots {
                    pos += slice.len();
                    assert!(pos == 0 || pos == next.len() || next[pos - 1] == 10);
                }
                previous = next.clone();
                if next.len() > WIDTH {
                    next.remove(WIDTH - 1);
                }
            }
        }
    }
}
