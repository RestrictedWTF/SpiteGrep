# B25 · SIMD case folding and short line counts

26 December 2026 · Intel Core i7-14650HX · Windows 10 x64 · normal priority and unrestricted CPU scheduling

[Decision](../../decisions/0025-count.md) · [Reproduction](../../tools/lab/README.md#b25) · [Builds](programs.csv) · [Differential test](B25.csv) · [Source](../../../crates/engine/src/lib.rs)

B25 had the lowest median among current SpiteGrep, bgrep and both packaged ripgreps on 15 of 18 cases. It also had lower medians than the local v3 ripgrep on all 18. Against bgrep the p95 tally was 13 of 18. The losses at the median were the absent folded log needle and both C-file filters. The 13.94 ms literal edged bgrep by only 0.38 ms and lost at p95. Differences near one percent are particularly sensitive to run order and background activity.

The richer defaults still cost time. The earlier B22 baseline had lower medians than B25 on 10 of their 12 shared cases. Directory selection, NUL handling and output semantics differ. B25 recovered ground on 16 of 18 medians against B23. The original regex rose from 24.39 to 25.29 ms despite no change to its matching algorithm. These point estimates are a machine snapshot.

## Fresh processes

[Launch times](fresh.csv) · [Per-pass medians and p95](summary.csv) · [Matched rounds](pairs.csv)

The [B23 runner](../../../tools/lab/b23.py) captured stdout, stderr and exit status on every timed search. Directory records may arrive in a different order. Each measured cell contains 64 launches in two passes of 32 with two excluded warmups per pass. Each pass rotates and reverses arm order, with reversed workload order on pass two. B22 lacks six new flag combinations. There are 7,680 measured launches. Data was warm in the Windows file cache. bgrep ran with caching disabled. No host retained an index or answer. All tree and log output went through pipes, including the folder count. These are fresh-process comparisons, distinct from B12's pinned single-worker trials with some output directed to NUL.

B25 includes [parallel directory discovery](../b24/README.md) and the new kernels. B23 is the original compatibility build. B22 is the prior snapshot-capable binary with its earlier one-shot selector. rg16v3 is the [local x86-64-v3 build](../i7-14650hx/manifest.md) at the same revision as packaged rg16. The two stock ripgrep versions and bgrep are distributed Windows builds. This comparison does not isolate languages.

Median / p95 in ms. The 50 MB log and compiler use one worker. CPython uses four. The generated tree uses defaults. See [all arguments](../../../tools/lab/b23.py) and the [compiler proxy](../b12/README.md#matching-the-website).

| Case | B25 | B23 | B22 | bgrep | rg14 | rg16 | rg16v3 |
|---|---:|---:|---:|---:|---:|---:|---:|
| literal | 13.94 / 16.99 | 14.05 / 23.74 | 13.59 / 27.14 | 14.32 / 15.39 | 47.96 / 59.45 | 26.50 / 36.82 | 26.76 / 36.23 |
| text | 13.53 / 15.25 | 13.75 / 18.47 | 13.18 / 21.66 | 14.23 / 24.35 | 47.49 / 59.42 | 26.10 / 29.47 | 26.86 / 37.67 |
| regex | 25.29 / 36.63 | 24.39 / 26.68 | 24.10 / 35.47 | 74.05 / 79.68 | 85.09 / 100.65 | 63.66 / 74.26 | 64.64 / 75.61 |
| compiler | 67.75 / 74.55 | 75.05 / 85.20 | 58.09 / 68.71 | 70.87 / 79.20 | 177.31 / 193.32 | 90.16 / 99.72 | 90.45 / 98.18 |
| tree | 37.58 / 40.59 | 50.65 / 54.64 | 27.82 / 29.42 | 38.43 / 39.77 | 92.90 / 98.80 | 42.96 / 46.69 | 44.35 / 48.06 |
| tree_raw | 28.39 / 35.02 | 28.41 / 34.48 | 27.90 / 34.52 | 37.71 / 38.85 | 87.27 / 94.63 | 39.98 / 44.33 | 40.74 / 43.03 |
| cpy_lines | 32.35 / 39.33 | 44.77 / 47.15 | 28.76 / 30.05 | 35.72 / 41.50 | 80.71 / 93.24 | 35.47 / 37.39 | 35.89 / 39.06 |
| cpy_regex | 30.96 / 36.29 | 43.91 / 48.73 | 27.17 / 32.13 | 37.46 / 44.88 | 82.42 / 91.04 | 36.33 / 38.09 | 36.73 / 39.86 |
| cpy_absent | 30.18 / 34.38 | 43.49 / 47.57 | 26.44 / 28.73 | 32.80 / 35.21 | 76.23 / 80.44 | 34.16 / 36.56 | 34.80 / 37.17 |
| fold | 14.68 / 25.42 | 27.57 / 33.44 | — | 14.77 / 16.51 | 51.57 / 58.62 | 28.82 / 31.78 | 29.37 / 31.92 |
| fold_absent | 15.19 / 16.74 | 27.70 / 32.80 | — | 14.90 / 17.06 | 50.69 / 57.95 | 28.05 / 30.13 | 28.65 / 31.61 |
| fold_long | 16.07 / 17.15 | 44.19 / 46.89 | — | 17.05 / 18.96 | 64.74 / 67.87 | 45.54 / 51.25 | 46.90 / 49.98 |
| fold_cpy | 31.86 / 33.60 | 66.69 / 68.80 | — | 33.72 / 35.10 | 81.56 / 85.93 | 36.18 / 38.14 | 36.80 / 40.46 |
| glob | 17.65 / 19.93 | 35.83 / 41.34 | — | 14.77 / 19.00 | 51.72 / 55.30 | 17.94 / 27.30 | 18.76 / 20.90 |
| column | 17.04 / 19.30 | 35.79 / 40.62 | — | 14.58 / 16.09 | 48.53 / 52.38 | 17.87 / 22.39 | 18.20 / 21.07 |
| short | 13.70 / 15.44 | 22.11 / 23.92 | 21.42 / 24.11 | 19.62 / 22.22 | 62.04 / 67.68 | 37.01 / 40.27 | 36.75 / 40.33 |
| two | 14.55 / 26.63 | 22.11 / 31.02 | 22.37 / 27.27 | 15.51 / 27.40 | 48.25 / 61.04 | 26.71 / 31.50 | 27.29 / 35.41 |
| miss | 14.81 / 26.36 | 14.64 / 24.15 | 14.08 / 25.74 | 15.36 / 26.39 | 51.16 / 65.85 | 27.51 / 35.20 | 27.10 / 38.91 |

## Resident counts

[Raw observations](kernel.csv) · [Summary](resident.csv) · [Driver](../../../crates/engine/examples/fold.rs)

Use the same automatic strategy with and without Archmage dispatch. Both can use memchr and regex acceleration. The case-sensitive short pattern control includes the expanded literal planner. The log is already in memory. Exclude query construction, IO, process creation and text output. Alternate arms each round. Compare each count with the independent reference strategy. Three warmups then 100 measurements per cell, in ms. Speedup is the ratio of medians.

| Case | Matching lines | Auto | Auto p95 | Control | Speedup |
|---|---:|---:|---:|---:|---:|
| fold | 24926 | 3.034 | 3.484 | 13.737 | 4.527 |
| absent | 0 | 4.671 | 5.047 | 13.210 | 2.828 |
| long | 24926 | 5.882 | 6.298 | 30.493 | 5.184 |
| frequent | 424780 | 6.586 | 7.153 | 17.592 | 2.671 |
| fold_two | 500000 | 4.914 | 5.493 | 16.976 | 3.455 |
| literal | 24926 | 2.781 | 3.319 | 2.830 | 1.018 |
| short | 500000 | 2.979 | 3.491 | 6.827 | 2.292 |
| two | 0 | 2.269 | 2.720 | 2.265 | 0.999 |
| one | 500000 | 2.817 | 3.352 | 6.224 | 2.210 |
| dense | 65536 | 0.106 | 0.164 | 1.924 | 18.079 |
| repeat | 65536 | 0.554 | 0.713 | 3.650 | 6.592 |
| reject | 0 | 3.024 | 3.434 | 3.778 | 1.249 |
| unicode | 131072 | 5.039 | 5.402 | 5.030 | 0.998 |

Dense repeated strings are a stress case where processing every overlapping candidate is expensive. The callback can jump to the next line. For short counts the [line carry](../../crates/scan/src/brief.md) removes repeated newline searches entirely. For absent exact needles a prefix sample preserves the byte finder. The Unicode workload forces the general regex path. The speedup on dense data should not be projected onto ordinary logs.

## Correctness

The optimized build produced the [same breakdown](B25.csv) as the [B23 differential](../b23/B23.csv). Out of 28,000 attempted commands, 27,972 agreed with rg 16 under the ordered comparison, 25 differed in limited inverted context labeling and three lacked a normal reference result. No additional differences were observed. The [engine fixtures](../../crates/engine/tests/fold.md) also check emitted records, invalid UTF-8, Unicode alternatives, a rejected writer and index admission.
