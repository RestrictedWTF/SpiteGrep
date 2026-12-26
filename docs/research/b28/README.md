# B28 · Fresh launches and compiler profiles

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro · x86-64-v3 · normal priority · no affinity changes

The ordinary SpiteGrep release had lower median and p95 latency than bgrep on all four original commands in this run. The literal result is close. In 800 matched rounds it won 530 times, with a median paired saving of 0.285 ms. The larger regex advantage persisted with output piped. bgrep still won the folded miss and the C glob. Both packaged ripgrep versions had higher medians on these 12 cases. These results describe this machine and workload selection.

[Decision](../../decisions/0028-profile.md) · [Commands](../../tools/lab/README.md#b28) · [Programs](programs.csv) · [Launch data](fresh.csv) · [Summary and pass medians](summary.csv) · [Paired samples summary](pairs.csv)

## Process results

Median / p95 in ms. Four passes and 13,300 measured fresh launches. Each log literal cell has 800 observations, the single-worker tree 100, the other original and website cells 200, and the last six cases 160. Data was warm in the Windows filesystem cache. Answers and indexes were never retained across calls by SpiteGrep. BGREP_NO_CACHE was set to 1. Same-machine Windows builds differ from the original Linux measurements. The [original commands](../b11/README.md#fresh-processes) correspond to the first four rows. The three [website rows](../b12/README.md#matching-the-website) are regex_pipe, compiler_pipe and tree_default. The compiler corpus remains a public proxy. Both sets share the default tree count.

| Workload | Control | PGO | bgrep 0.1.9 | rg 14.1.0 | rg 16.0.0 |
|---|---:|---:|---:|---:|---:|
| literal | 13.72 / 14.72 | 13.52 / 14.58 | 13.99 / 15.12 | 45.89 / 48.11 | 25.81 / 27.16 |
| regex_null | 18.76 / 19.71 | 20.01 / 21.22 | 64.37 / 67.10 | 75.56 / 78.44 | 55.09 / 57.09 |
| tree_serial | 176.91 / 187.07 | 174.78 / 186.87 | 207.57 / 218.26 | 237.29 / 252.19 | 187.37 / 199.02 |
| tree_default | 36.92 / 39.34 | 36.66 / 39.20 | 38.37 / 39.96 | 67.66 / 71.75 | 42.59 / 45.13 |
| regex_pipe | 24.07 / 27.16 | 25.38 / 28.01 | 71.70 / 75.64 | 81.89 / 84.99 | 61.22 / 63.76 |
| compiler_pipe | 63.94 / 67.76 | 63.34 / 67.46 | 68.02 / 72.14 | 171.02 / 180.75 | 87.07 / 92.35 |
| fold | 14.36 / 16.02 | 14.36 / 17.37 | 14.58 / 17.05 | 49.75 / 54.51 | 28.94 / 32.05 |
| fold_absent | 14.54 / 15.72 | 14.25 / 15.22 | 14.28 / 15.45 | 47.44 / 49.53 | 27.25 / 28.54 |
| fold_long | 15.93 / 16.77 | 15.85 / 16.57 | 16.61 / 17.73 | 62.02 / 64.80 | 45.43 / 47.15 |
| glob | 16.91 / 18.62 | 16.75 / 18.78 | 14.16 / 14.76 | 49.07 / 51.78 | 17.21 / 19.16 |
| cpy_lines | 31.72 / 32.99 | 31.72 / 33.39 | 34.85 / 36.14 | 78.86 / 82.23 | 34.45 / 36.64 |
| short | 13.72 / 14.43 | 13.65 / 14.57 | 19.21 / 20.48 | 59.55 / 62.08 | 36.41 / 37.87 |

The first four rows direct timed output to NUL. Verify those with captured output before and after each block and check status during timing. For all other commands, check every output and status. Directory record order is normalized. The initial six rows use the [B12 argument definitions](../../../tools/lab/b12.py), with unrestricted CPU scheduling throughout. Additional cases use [B23 arguments](../../../tools/lab/b23.py). This explains why the table differs from the all-pipe [B25 study](../b25/README.md). In particular, the literal and tree tails versus bgrep changed direction across the two studies.

## Matched results

Control wins and median paired savings in ms. Positive values favor the ordinary build. Brackets give approximate 95% bootstrap intervals on the median of within-round differences, resampling inside each pass. These intervals do not establish p95 superiority. See [method](../../tools/lab/b28.md).

| Case | Wins vs PGO | Saving vs PGO | Wins vs bgrep | Saving vs bgrep |
|---|---:|---:|---:|---:|
| literal | 307/800 | -0.195 [-0.259, -0.137] | 530/800 | 0.285 [0.231, 0.327] |
| regex_null | 185/200 | 1.227 [1.106, 1.407] | 200/200 | 45.676 [45.235, 45.988] |
| tree_serial | 44/100 | -1.169 [-3.422, 0.428] | 100/100 | 31.281 [29.346, 33.631] |
| tree_default | 87/200 | -0.285 [-0.624, 0.003] | 162/200 | 1.446 [1.202, 1.759] |
| regex_pipe | 177/200 | 1.211 [1.036, 1.494] | 200/200 | 47.324 [46.995, 47.666] |
| compiler_pipe | 94/200 | -0.335 [-1.097, 0.286] | 173/200 | 4.367 [3.511, 4.781] |
| fold | 81/160 | 0.004 [-0.104, 0.153] | 106/160 | 0.277 [0.173, 0.355] |
| fold_absent | 51/160 | -0.281 [-0.429, -0.127] | 53/160 | -0.346 [-0.455, -0.173] |
| fold_long | 76/160 | -0.047 [-0.173, 0.047] | 123/160 | 0.705 [0.530, 0.839] |
| glob | 74/160 | -0.130 [-0.340, 0.082] | 0/160 | -2.684 [-2.871, -2.530] |
| cpy_lines | 84/160 | 0.038 [-0.084, 0.158] | 159/160 | 3.085 [2.911, 3.327] |
| short | 82/160 | 0.025 [-0.109, 0.099] | 160/160 | 5.536 [5.383, 5.764] |

## Compiler experiment

Both SpiteGrep builds use the same source at 57aa169, native comparison features, explicit x86_64-pc-windows-msvc target and release settings. Rust 1.100.1 used LLVM 23.1.5 with llvm-profdata 23.1.6. The [trainer](../../../tools/lab/b28train.py) generated 14,217,515 bytes across 384 files. The combined log SHA-256 was `484cfa847a0226e3a469b853440fb5db4df458755ed7f040d05a78dc481246a7`. The [28 training calls](train.csv) used separate inputs and query strings. Profile instrumentation covered 4,804 functions. Neither Blood nor CPython contributed counters.

Profile-guided compilation reduced the executable from 3,327,488 to 3,081,728 bytes. It improved the literal from 13.72 to 13.52 ms and increased the NUL regex time from 18.76 to 20.01 ms. The ordinary release remains the primary command. Neither column switches executables based on the pattern.

The [regular B26 binary](B26.csv), [explicit-target control](Control.csv) and [profiled executable](PGO.csv) each matched the [B23 ordered test breakdown](../b23/README.md#correctness). Each had 27,972 agreements, 25 known context separator differences and three unavailable reference outcomes out of 28,000 generated cases.

## Retained integrations

[Programs and expected data](session/programs.csv) · [All samples](session/times.csv) · [Phase summaries](session/summary.csv) · [Driver](../../tools/lab/b28host.md)

Re-run the [B22 protocol](../b22/README.md) separately with the current DLL, static library, PowerShell module and ordinary executable. The query returns 5,062 CPython lines occupying 685,482 bytes. The table includes 128 warmed calls or batches per cell. A session retains the source tree and query plan even with its answer cache disabled. Cached count timings for Rust and C are per-call averages over batches of 1,024. Cached lines still return the complete result. C borrows the reply. Rust reuses a vector. Managed callers allocate and copy except for the reuse arm, which supplies an existing byte array.

| Host | Uncached count ms | Uncached lines ms | Cached count µs | Cached lines µs |
|---|---:|---:|---:|---:|
| rust | 2.239 / 2.843 | 2.203 / 2.811 | 0.040 / 0.046 | 24.900 / 31.500 |
| static | 2.132 / 2.952 | 2.146 / 2.872 | 0.058 / 0.061 | 25.300 / 36.300 |
| dll | 2.113 / 2.763 | 2.181 / 2.895 | 0.056 / 0.065 | 25.300 / 52.600 |
| method | 2.329 / 3.440 | 2.661 / 3.519 | 1.700 / 10.200 | 250.750 / 616.500 |
| function | 2.449 / 3.244 | 2.848 / 3.864 | 33.350 / 80.200 | 342.350 / 778.600 |
| reuse | n/a | 2.417 / 3.605 | n/a | 58.450 / 105.300 |

Cells are median / p95. Windows job accounting observed one process for the module test, including import, fresh calls, retained searches, edits and disposal. Module import and session open are separate phases in the summary. The DLL's 2.181 ms uncached full-line median is close to B22's 2.21 ms. The reusable PowerShell buffer reached 58.45 µs median and 105.3 µs p95 on cached lines. The 100 µs p95 threshold is still missed in this run.

The separate CLI comparison below uses absolute paths, four workers and pipe capture on the same CPython query. Each cell has 24 launches, in ms. Prior is B21 with its older file selection. The richer control trails that baseline. Its median still beats the three third-party programs here, with a higher p95 than bgrep and rg16.

| CLI | Count | Full lines |
|---|---:|---:|
| control | 31.591 / 40.533 | 33.040 / 42.156 |
| prior | 28.177 / 35.658 | 29.442 / 30.433 |
| bgrep | 32.687 / 34.127 | 35.381 / 37.932 |
| rg14 | 80.903 / 93.449 | 78.841 / 83.609 |
| rg16 | 33.926 / 36.638 | 34.857 / 37.197 |
