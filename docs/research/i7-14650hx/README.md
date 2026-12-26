# B0 and B1 on the i7-14650HX

**26 December 2026 · Windows 10 Pro · one logical processor on a performance core**

[Machine and binary fingerprints](manifest.md) · [Reproduction steps](../../tools/lab/README.md) · [Test contract](../../tools/lab/src/main.md)

## B0 · Single-file CLI searches

The [reference corpus](../../tools/lab/baseline.md) has 50,347,177 bytes and 500,000 LF-terminated records. The digest matches the published corpus. A field-based oracle and an independent regex pass agreed before timing. All 700 processes, including warmups and duplicate controls, returned the expected bytes, exit code and diagnostics.

L searches for `ERROR|WARN`. It selects 50,029 lines. R searches for `svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}`. It selects 28,166 lines.

| Tool | L count | L lines | R count | R lines |
|---|---:|---:|---:|---:|
| bgrep 0.1.9 | **17.24** | **29.73** | 69.90 | 78.14 |
| rg 15.2.0 | 33.59 | 55.48 | 60.69 | 67.85 |
| rg 16.0.0 official | 33.11 | 51.77 | **59.34** | **67.02** |
| rg 16.0.0 locally built v3 | 33.06 | 51.71 | 61.31 | 69.10 |
| rg 16.0.0 duplicate control | 32.94 | 51.29 | 60.22 | 68.06 |

Median milliseconds across 30 shuffled rounds after five warmups. Lower is better. Times include launch, pipe draining, process completion and harness overhead. The host read the corpus during generation and verification. This measures warm-file operation. A separate preliminary run preceded the final comparison to add the v3 build.

bgrep took about half the time of stock rg 16 for L count. The ranking reversed on R. In this run, the locally built version of rg did not improve service-query times. The control intervals include parity in each case. The historical Blood Linux comparison used different binaries and a different host.

[Raw B0 rounds](b0.csv) · [B0 quartiles and paired intervals](b0-summary.csv)

## B1 · In-memory classification

Each table reports median decimal input GB/s. Higher is better. A call processes an entire buffer. R counts uppercase R bytes. F counts R and LF separately. P counts the adjacent bytes `=8` or `=9`. M writes both R and LF masks, eight output bytes per 32 input bytes. The figure for M includes only input bytes in the numerator. These operations produce candidates or counts. They do not implement grep.

The 1 MiB fixture is repeatedly reused. Its 109 positive records have 219 uppercase R bytes. The 4 KiB fixture ends before the first positive record. Neither synthetic fixture contains a positive pair. The original service log contains positive pairs. A repeated scan can use caches, so do not interpret these rates as storage or sustained DRAM bandwidth.

### Initial build · a55c5ee

| Input | Test | Rust | Archmage | Fearless | ISPC | Highway | Auto Rust | Scalar | memchr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 MiB | R | 93.31 | 93.39 | 93.49 | 93.75 | 92.88 | 5.21 | 4.30 | 92.73 |
| 1 MiB | F | 46.15 | 45.98 | 46.01 | 46.43 | 46.17 | 5.20 | 2.65 | 45.91 |
| 1 MiB | P | 55.43 | 55.34 | 55.49 | 61.01 | 61.86 | 4.39 | 3.47 | — |
| 1 MiB | M | 69.88 | 69.51 | 69.27 | 69.65 | 69.89 | — | — | — |
| 50.35 MB log | R | 23.53 | 23.25 | 23.21 | 23.23 | 23.81 | 5.12 | 4.26 | 22.15 |
| 50.35 MB log | F | 18.15 | 18.41 | 18.77 | 18.84 | 18.67 | 5.08 | 2.63 | 10.78 |
| 50.35 MB log | P | 17.77 | 17.58 | 17.60 | 19.14 | 19.07 | 3.05 | 2.65 | — |
| 50.35 MB log | M | 18.22 | 17.90 | 17.91 | 17.42 | 17.48 | — | — | — |
| 4 KiB | R | 92.59 | 93.74 | 93.80 | 93.82 | 94.18 | 5.21 | 4.34 | 84.17 |
| 4 KiB | F | 44.97 | 45.26 | 45.23 | 45.53 | 44.87 | 5.09 | 2.60 | 42.56 |
| 4 KiB | P | 46.77 | 48.18 | 48.00 | 56.74 | 58.87 | 4.40 | 3.49 | — |
| 4 KiB | M | 70.85 | 70.74 | 70.64 | 68.45 | 69.09 | — | — | — |

[Raw B1 rounds](b1.csv) · [B1 summary](b1-summary.csv) · [Initial assembly index](asm/index.csv)

### Second build · f434675

The first run exposed extra checks in the indexed P loop. This run retains that loop in the table below. It also interleaves three new Rust variants, shown separately. Every other arm runs again. Compare variants within a build. Changes between sessions include code placement and host conditions.

| Input | Test | Rust | Archmage | Fearless | ISPC | Highway | Auto Rust | Scalar | memchr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 MiB | R | 92.62 | 92.95 | 92.54 | 93.15 | 93.31 | 5.21 | 4.26 | 93.50 |
| 1 MiB | F | 47.14 | 47.09 | 46.97 | 47.04 | 47.05 | 5.29 | 2.74 | 46.91 |
| 1 MiB | P | 55.86 | 55.91 | 55.94 | 61.72 | 62.61 | 4.42 | 3.53 | — |
| 1 MiB | M | 70.21 | 70.58 | 69.93 | 70.43 | 69.95 | — | — | — |
| 50.35 MB log | R | 22.99 | 23.19 | 23.50 | 23.52 | 23.47 | 5.07 | 4.12 | 21.80 |
| 50.35 MB log | F | 18.94 | 19.02 | 18.97 | 18.92 | 18.85 | 5.10 | 2.68 | 11.10 |
| 50.35 MB log | P | 18.17 | 18.06 | 18.01 | 19.18 | 19.33 | 2.63 | 2.80 | — |
| 50.35 MB log | M | 18.23 | 18.23 | 18.17 | 17.47 | 17.51 | — | — | — |
| 4 KiB | R | 93.69 | 93.25 | 93.66 | 93.49 | 93.61 | 5.22 | 4.35 | 82.09 |
| 4 KiB | F | 47.00 | 47.30 | 46.89 | 44.32 | 47.40 | 5.26 | 2.77 | 42.44 |
| 4 KiB | P | 47.78 | 44.98 | 44.85 | 49.63 | 51.41 | 4.35 | 3.32 | — |
| 4 KiB | M | 69.04 | 68.62 | 69.55 | 67.73 | 63.89 | — | — | — |

### Adjacent-byte follow-up · same second build

| Input | Original Rust | Rust zip | Archmage zip | Fearless zip | ISPC | Highway |
|---|---:|---:|---:|---:|---:|---:|
| 1 MiB | 55.86 | 59.91 | 59.83 | 60.14 | 61.72 | 62.61 |
| 50.35 MB log | 18.17 | 19.17 | 19.53 | 19.48 | 19.18 | 19.33 |
| 4 KiB | 47.78 | 48.77 | 48.85 | 48.74 | 49.63 | 51.41 |

The median within-round ratio of Rust zip to original Rust was 1.079 on 1 MiB (95% bootstrap interval 1.066–1.084). It was 1.069 on the log (1.052–1.087). These ratios use paired samples, so they can differ from dividing the two column medians. On the log the Rust variants, ISPC and Highway all reached about 19 GB/s after the change. The 4 KiB results moved substantially across builds. Avoid a general ranking from the tiny case.

F on the large log is a useful lead for B2. The fused intrinsics measured 18.94 GB/s against 11.10 GB/s for two memchr passes. This comparison changes both the algorithm and the implementation. A real search still has to verify candidates and handle output.

[Raw follow-up rounds](paired/b1.csv) · [Follow-up quartiles and paired intervals](paired/b1-summary.csv) · [All 26 linked entry listings](paired/asm)

## What the linked assembly shows

The [follow-up instruction index](paired/asm/index.csv) records static instructions for each entry. The Rust intrinsics, Archmage and Fearless variants have identical normalized instruction digests within each operation, including the paired variants. The functions occupy separate addresses. Normalization omits addresses and constant displacements. It does not prove identical binary encodings.

| Implementation | R count | F count | P count | Shifted slices | M store |
|---|---|---|---|---|---|
| Rust intrinsics | [rust_r](paired/asm/rust_r.asm) | [rust_f](paired/asm/rust_f.asm) | [rust_p](paired/asm/rust_p.asm) | [rust_zip](paired/asm/rust_zip.asm) | [rust_m](paired/asm/rust_m.asm) |
| Archmage | [archmage_r](paired/asm/archmage_r.asm) | [archmage_f](paired/asm/archmage_f.asm) | [archmage_p](paired/asm/archmage_p.asm) | [archmage_zip](paired/asm/archmage_zip.asm) | [archmage_m](paired/asm/archmage_m.asm) |
| Fearless | [fearless_r](paired/asm/fearless_r.asm) | [fearless_f](paired/asm/fearless_f.asm) | [fearless_p](paired/asm/fearless_p.asm) | [fearless_zip](paired/asm/fearless_zip.asm) | [fearless_m](paired/asm/fearless_m.asm) |
| ISPC | [ispc_r](paired/asm/ispc_r.asm) | [ispc_f](paired/asm/ispc_f.asm) | [ispc_p](paired/asm/ispc_p.asm) | — | [ispc_m](paired/asm/ispc_m.asm) |
| Highway | [highway_r](paired/asm/highway_r.asm) | [highway_f](paired/asm/highway_f.asm) | [highway_p](paired/asm/highway_p.asm) | — | [highway_m](paired/asm/highway_m.asm) |

In F, all five entries contain `vpcmpeqb`, `vpmovmskb` and `popcnt`. The ISPC path uses 32 byte lanes and produces real AVX2 byte masks. The fixed-target build excludes runtime feature dispatch. The lab does not compare the overhead of dynamic dispatch or foreign calls on individual vectors.

The original [P loop](paired/asm/rust_p.asm#L30-L56) keeps comparisons and three conditional branches for slice bounds in the unrolled main loop. The follow-up [zipped P loop](paired/asm/rust_zip.asm#L32-L63) builds two valid ranges one byte apart before iterating. Its main loop processes four groups of 32 starts per iteration. The original processes two. A guard remains outside the loop. Both bounds checks and unrolling changed, so the experiment cannot assign the difference to one cause.

First group from the linked shifted-slice Rust loop, Intel syntax.

```asm
140005e90  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x61]
140005e96  vpand ymm4, ymm1, ymmword ptr [r10 - 0x60]
140005e9c  vpcmpeqb ymm4, ymm4, ymm2
140005ea0  vpand ymm3, ymm3, ymm4
140005ea4  vpmovmskb r11d, ymm3
140005ea8  popcnt r11d, r11d
140005ead  add rax, r11
```

### Interpretation limits

The host ran 30 randomized rounds per cell after five warmups. Each repetition called a whole-buffer entry and consumed the result. The memchr F control scans twice. The SIMD F implementations scan once. The shared tail is part of timed work. The ordinary Rust control allows LLVM vectorization. The scalar control disables both loop and SLP vectorization.

[Paired intervals](../../tools/lab/summary.md) compare arms with the original intrinsic path within each round. They describe this session only. Each cell runs in a fixed sequence relative to the other cells. CPU frequency, thermal drift and background work can affect the results. Small differences between equivalent listings are a reason to check the duplicate control. An application decision requires B2 verification and B3 process results.
