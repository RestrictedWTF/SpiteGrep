use archmage::prelude::{X64V3Token, attune};
use fearless_simd::{prelude::*, u8x32};
use std::arch::x86_64::*;

pub type Kernel = unsafe extern "C" fn(*const u8, i32, *mut u64, u32) -> u64;

macro_rules! foreign {
    ($($name:ident),*) => {
        unsafe extern "C" {
            $(fn $name(src: *const u8, n: i32, dst: *mut u64, mode: u32) -> u64;)*
        }
    };
}

foreign!(
    scalar, highway_r, highway_f, highway_p, highway_m, ispc_r, ispc_f, ispc_p, ispc_m
);

#[inline(always)]
fn native<const M: u32>(p: &[u8]) -> (u32, u32) {
    assert!(p.len() >= 32 + usize::from(M == 2));
    unsafe {
        let v = _mm256_loadu_si256(p.as_ptr().cast());
        let mask = if M == 2 {
            let next = _mm256_loadu_si256(p.as_ptr().add(1).cast());
            _mm256_and_si256(
                _mm256_cmpeq_epi8(v, _mm256_set1_epi8(61)),
                _mm256_cmpeq_epi8(
                    _mm256_and_si256(next, _mm256_set1_epi8(-2)),
                    _mm256_set1_epi8(56),
                ),
            )
        } else {
            _mm256_cmpeq_epi8(v, _mm256_set1_epi8(82))
        };
        (
            _mm256_movemask_epi8(mask) as u32,
            _mm256_movemask_epi8(_mm256_cmpeq_epi8(v, _mm256_set1_epi8(10))) as u32,
        )
    }
}

#[attune(v3, import_intrinsics)]
fn mage<const M: u32>(p: &[u8]) -> (u32, u32) {
    let _token = X64V3Token::from_context();
    let v = _mm256_loadu_si256(p.first_chunk::<32>().unwrap());
    let mask = if M == 2 {
        let next = _mm256_loadu_si256(p[1..].first_chunk::<32>().unwrap());
        _mm256_and_si256(
            _mm256_cmpeq_epi8(v, _mm256_set1_epi8(61)),
            _mm256_cmpeq_epi8(
                _mm256_and_si256(next, _mm256_set1_epi8(-2)),
                _mm256_set1_epi8(56),
            ),
        )
    } else {
        _mm256_cmpeq_epi8(v, _mm256_set1_epi8(82))
    };
    (
        _mm256_movemask_epi8(mask) as u32,
        _mm256_movemask_epi8(_mm256_cmpeq_epi8(v, _mm256_set1_epi8(10))) as u32,
    )
}

#[inline(always)]
fn fearless<const M: u32>(p: &[u8]) -> (u32, u32) {
    let s = fearless_simd::Level::baseline().as_avx2().unwrap();
    let v = u8x32::from_slice(s, &p[..32]);
    let mask = if M == 2 {
        let next = u8x32::from_slice(s, &p[1..33]);
        v.simd_eq(61) & (next & 254u8).simd_eq(56)
    } else {
        v.simd_eq(82)
    };
    (mask.to_bitmask() as u32, v.simd_eq(10).to_bitmask() as u32)
}

#[inline(always)]
unsafe fn vector<const M: u32>(
    src: &[u8],
    n: usize,
    dst: *mut u64,
    mask: impl Fn(&[u8]) -> (u32, u32),
) -> u64 {
    let mut a = 0u64;
    let mut b = 0u64;
    for (i, block) in src[..n].as_chunks::<32>().0.iter().enumerate() {
        let (x, y) = if M == 2 {
            mask(&src[i * 32..i * 32 + 33])
        } else {
            mask(block)
        };
        if M == 3 {
            unsafe { dst.add(i).write(x as u64 | ((y as u64) << 32)) };
        } else {
            a += x.count_ones() as u64;
            if M == 1 {
                b += y.count_ones() as u64;
            }
        }
    }
    a | (b << 32)
}

macro_rules! entry {
    ($name:ident, $kernel:ident, $m:literal) => {
        #[unsafe(no_mangle)]
        #[inline(never)]
        unsafe extern "C" fn $name(data: *const u8, len: i32, out: *mut u64, _: u32) -> u64 {
            let n = len as usize;
            let src = unsafe { std::slice::from_raw_parts(data, n + usize::from($m == 2)) };
            unsafe { vector::<$m>(src, n, out, |p| $kernel::<$m>(p)) }
        }
    };
}
entry!(rust_r, native, 0);
entry!(rust_f, native, 1);
entry!(rust_p, native, 2);
entry!(rust_m, native, 3);
entry!(archmage_r, mage, 0);
entry!(archmage_f, mage, 1);
entry!(archmage_p, mage, 2);
entry!(archmage_m, mage, 3);
entry!(fearless_r, fearless, 0);
entry!(fearless_f, fearless, 1);
entry!(fearless_p, fearless, 2);
entry!(fearless_m, fearless, 3);

#[unsafe(no_mangle)]
#[inline(never)]
unsafe extern "C" fn auto_loop(p: *const u8, n: i32, _: *mut u64, mode: u32) -> u64 {
    let src = unsafe { std::slice::from_raw_parts(p, n as usize + usize::from(mode == 2)) };
    if mode == 2 {
        return src
            .windows(2)
            .map(|v| u64::from(v[0] == b'=' && v[1] & 254 == b'8'))
            .sum();
    }
    let mut a = 0_u64;
    let mut b = 0_u64;
    for &x in src {
        a += (x == b'R') as u64;
        if mode == 1 {
            b += (x == b'\n') as u64;
        }
    }
    a | (b << 32)
}

#[unsafe(no_mangle)]
#[inline(never)]
unsafe extern "C" fn library(p: *const u8, n: i32, _: *mut u64, mode: u32) -> u64 {
    let src = unsafe { std::slice::from_raw_parts(p, n as usize) };
    let hits = memchr::memchr_iter(b'R', src).count() as u64;
    let lines = if mode == 1 {
        memchr::memchr_iter(b'\n', src).count() as u64
    } else {
        0
    };
    hits | (lines << 32)
}

pub fn arms(mode: usize) -> Vec<(&'static str, Kernel)> {
    let entries: [(&str, [Kernel; 4]); 5] = [
        ("rust", [rust_r, rust_f, rust_p, rust_m]),
        ("archmage", [archmage_r, archmage_f, archmage_p, archmage_m]),
        ("fearless", [fearless_r, fearless_f, fearless_p, fearless_m]),
        ("ispc", [ispc_r, ispc_f, ispc_p, ispc_m]),
        ("highway", [highway_r, highway_f, highway_p, highway_m]),
    ];
    let mut v = entries
        .into_iter()
        .map(|(label, k)| (label, k[mode]))
        .collect::<Vec<_>>();
    if mode == 2 {
        v.extend([
            ("rust_zip", rust_zip as Kernel),
            ("archmage_zip", archmage_zip as Kernel),
            ("fearless_zip", fearless_zip as Kernel),
        ]);
    }
    if mode < 3 {
        v.extend([("scalar", scalar as Kernel), ("auto", auto_loop as Kernel)]);
    }
    if mode < 2 {
        v.push(("memchr", library));
    }
    v.push(("control", [rust_r as Kernel, rust_f, rust_p, rust_m][mode]));
    v
}

#[inline(always)]
fn pair_native(a: &[u8; 32], b: &[u8; 32]) -> u32 {
    unsafe {
        let x = _mm256_loadu_si256(a.as_ptr().cast());
        let y = _mm256_loadu_si256(b.as_ptr().cast());
        let sign = _mm256_cmpeq_epi8(x, _mm256_set1_epi8(61));
        let digit = _mm256_cmpeq_epi8(
            _mm256_and_si256(y, _mm256_set1_epi8(-2)),
            _mm256_set1_epi8(56),
        );
        _mm256_movemask_epi8(_mm256_and_si256(sign, digit)) as u32
    }
}

#[attune(v3, import_intrinsics)]
fn pair_mage(a: &[u8; 32], b: &[u8; 32]) -> u32 {
    let _token = X64V3Token::from_context();
    let x = _mm256_loadu_si256(a);
    let y = _mm256_loadu_si256(b);
    let sign = _mm256_cmpeq_epi8(x, _mm256_set1_epi8(61));
    let digit = _mm256_cmpeq_epi8(
        _mm256_and_si256(y, _mm256_set1_epi8(-2)),
        _mm256_set1_epi8(56),
    );
    _mm256_movemask_epi8(_mm256_and_si256(sign, digit)) as u32
}

#[inline(always)]
fn pair_fearless(a: &[u8; 32], b: &[u8; 32]) -> u32 {
    let s = fearless_simd::Level::baseline().as_avx2().unwrap();
    let x = u8x32::from_slice(s, a);
    let y = u8x32::from_slice(s, b);
    (x.simd_eq(61) & (y & 254u8).simd_eq(56)).to_bitmask() as u32
}

macro_rules! paired {
    ($name:ident, $classify:ident) => {
        #[unsafe(no_mangle)]
        #[inline(never)]
        unsafe extern "C" fn $name(data: *const u8, len: i32, _: *mut u64, _: u32) -> u64 {
            let src = unsafe { std::slice::from_raw_parts(data, len as usize + 1) };
            let left = src.as_chunks::<32>().0;
            let right = src[1..].as_chunks::<32>().0;
            left.iter()
                .zip(right)
                .map(|(a, b)| $classify(a, b).count_ones() as u64)
                .sum()
        }
    };
}

#[inline(always)]
fn mate(a: &[u8; 32], b: &[u8; 32]) -> u32 {
    unsafe { pair_mage(a, b) }
}

paired!(rust_zip, pair_native);
paired!(archmage_zip, mate);
paired!(fearless_zip, pair_fearless);
