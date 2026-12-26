mod kernels;

use kernels::{Kernel, arms};
use std::{env, hint::black_box, time::Instant};

fn fixture(len: usize) -> Vec<u8> {
    let mut data = vec![b'a'; len];
    for (i, row) in data.as_chunks_mut::<96>().0.iter_mut().enumerate() {
        let label: &[u8] = match (i + 1) % 200 {
            100 => b"ERROR",
            0 => b"WARN",
            _ => b"INFO",
        };
        row[..label.len()].copy_from_slice(label);
        row[95] = b'\n';
    }
    data
}

fn expected(src: &[u8], mode: usize) -> u64 {
    match mode {
        0 | 1 => {
            let a = src.iter().filter(|&&b| b == b'R').count() as u64;
            let b = if mode == 1 {
                src.iter().filter(|&&b| b == 10).count() as u64
            } else {
                0
            };
            a | (b << 32)
        }
        2 => src
            .windows(2)
            .filter(|p| matches!(*p, b"=8" | b"=9"))
            .count() as u64,
        _ => 0,
    }
}

fn mask(src: &[u8]) -> u64 {
    src.iter().enumerate().fold(0, |acc, (i, &b)| {
        acc | match b {
            b'R' => 1 << i,
            b'\n' => 1 << (32 + i),
            _ => 0,
        }
    })
}

struct Input<'a> {
    src: &'a [u8],
    n: i32,
    mode: usize,
    out: Vec<u64>,
}

impl<'a> Input<'a> {
    fn new(src: &'a [u8], mode: usize) -> Self {
        let n = src.len().saturating_sub(usize::from(mode == 2)) / 32 * 32;
        assert!(src.len() < i32::MAX as usize - 32 && mode < 4);
        Self {
            src,
            n: n as i32,
            mode,
            out: vec![0; src.len().div_ceil(32) + 1],
        }
    }

    #[inline(never)]
    fn run(&mut self, f: Kernel) -> u64 {
        let offset = self.n as usize;
        let mut value = if offset == 0 {
            0
        } else {
            unsafe {
                f(
                    self.src.as_ptr(),
                    self.n,
                    self.out.as_mut_ptr(),
                    self.mode as u32,
                )
            }
        };
        if offset < self.src.len() {
            let tail = &self.src[offset..];
            if self.mode == 3 {
                self.out[offset / 32] = mask(tail);
            } else {
                value += expected(tail, self.mode);
            }
        }
        value
    }

    fn check(&mut self, name: &str, f: Kernel, reference: u64, masks: &[u64]) {
        self.out.fill(u64::MAX);
        assert_eq!(
            self.run(f),
            reference,
            "{name} mode {} len {}",
            self.mode,
            self.src.len()
        );
        if self.mode == 3 {
            assert_eq!(&self.out[..masks.len()], masks, "{name}");
        }
        assert_eq!(self.out[masks.len()], u64::MAX);
    }
}

fn step(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn verify() {
    let mut state = 17;
    let mut data = vec![0u8; 4100];
    for v in &mut data {
        *v = b"RRR\n==898a\0\xff\r"[step(&mut state) as usize % 13];
    }
    for mode in 0..4 {
        let list = arms(mode);
        for start in 0..32 {
            for len in (0..=129).chain([255, 256, 257, 1024, 4033]) {
                let src = &data[start..start + len];
                let mut input = Input::new(src, mode);
                let reference = expected(src, mode);
                let masks: Vec<_> = src.chunks(32).map(mask).collect();
                for &(name, f) in &list {
                    input.check(name, f, reference, &masks);
                }
            }
        }
    }
    let bytes = fixture(1 << 20);
    assert_eq!(expected(&bytes, 1), 219 | (10922u64 << 32));
    assert_eq!(
        bytes
            .split(|b| *b == 10)
            .filter(|s| s.starts_with(b"ERROR") || s.starts_with(b"WARN"))
            .count(),
        109
    );
}

fn sample(input: &mut Input<'_>, f: Kernel, iterations: u64) -> u64 {
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(input.run(f));
    }
    start.elapsed().as_nanos() as u64
}

fn bench(data: &[u8], tag: &str, mode: usize, seed: &mut u64) {
    let mut input = Input::new(data, mode);
    let reference = expected(data, mode);
    let masks: Vec<_> = data.chunks(32).map(mask).collect();
    let mut cases = Vec::new();
    for (name, f) in arms(mode) {
        input.check(name, f, reference, &masks);
        let mut iters = 1;
        loop {
            let ns = sample(&mut input, f, iters);
            if ns >= 4_000_000 {
                cases.push((name, f, (iters * 24_000_000).div_ceil(ns)));
                break;
            }
            iters *= 2;
        }
    }
    drop(masks);
    for round in -5..30 {
        for i in (1..cases.len()).rev() {
            let j = step(seed) as usize % (i + 1);
            cases.swap(i, j);
        }
        for (slot, &(name, f, iters)) in cases.iter().enumerate() {
            let ns = sample(&mut input, f, iters);
            println!(
                "{tag},{},{},{round},{slot},{name},{iters},{ns}",
                data.len(),
                ["R", "F", "P", "M"][mode]
            );
        }
    }
}

fn main() {
    verify();
    if env::args().any(|s| s == "--check") {
        return;
    }
    let mut seed = 20261226;
    println!("dataset,bytes,mode,round,slot,backend,iterations,ns");
    for (name, data) in [
        ("fixture", fixture(1 << 20)),
        ("log", std::fs::read("target/log50m.txt").unwrap()),
        ("tiny", fixture(4096)),
    ] {
        for mode in 0..4 {
            bench(&data, name, mode, &mut seed);
        }
    }
}

#[test]
fn differential() {
    verify()
}
