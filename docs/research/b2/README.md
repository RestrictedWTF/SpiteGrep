# B2 · Single-file search on the i7-14650HX

26 December 2026 · Windows 10 Pro build 19045 · High performance · logical CPU 8 on a P-core

**SpiteGrep and bgrep were level on the log-level search. SpiteGrep finished the service query in roughly a third of the time of either external tool.** Switching SIMD backends made little difference to these process times.

[Reproduction steps](../../tools/lab/README.md#b2) · [Machine, compilers and input](../i7-14650hx/manifest.md) · [Measured executables](programs.csv) · [Raw process runs](process.csv) · [Raw resident runs](memory.csv) · [Quartiles and paired intervals](summary.csv)

## Workloads and checks

All programs read the same [Blood CLI corpus](../../tools/lab/baseline.md), 50,347,177 bytes in 500,000 ASCII records. L searches for `ERROR|WARN`. R searches for `svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}`. The generator's field predicates and an independent Python byte regex agreed. The resident checker used Rust regex::bytes 1.13.2.

| Query | Required pairs | Candidate lines | Matching lines | Output bytes |
|---|---|---:|---:|---:|
| L | ER or WA | 50,029 | 50,029 | 5,069,895 |
| R | =8 or =9 | 56,233 | 28,166 | 2,835,982 |

Candidate lines contain at least one of the two adjacent pairs anywhere on the record. Verify by counting records containing either pair in target/log50m.txt. The [planner](../../crates/engine/src/plan.md) derives these probes from the regex structure. On L every candidate contained a full literal. On R the probes excluded 88.75% of records before field verification. This is a favorable distribution for pair filtering.

## End-to-end comparison

Median wall-clock milliseconds, lower is better. Each cell includes launch, regex compilation, opening and reading a warm file, draining pipes and waiting for process completion. Count uses `-c`. Lines writes the entire selected records to a pipe. Every arm received `--no-config --color=never -j1` and the same pattern and file. The SpiteGrep variants share one executable.

| Program | L count | L lines | R count | R lines |
|---|---:|---:|---:|---:|
| **SpiteGrep Archmage sparse** | **15.97** | **27.45** | **18.92** | **24.11** |
| SpiteGrep ISPC sparse | 15.93 | 27.47 | 18.70 | 24.94 |
| SpiteGrep Highway sparse | 16.10 | 26.27 | 18.66 | 25.30 |
| SpiteGrep Archmage fused | 15.74 | 26.13 | 19.01 | 24.85 |
| SpiteGrep Archmage sparse duplicate | 15.73 | 26.04 | 18.84 | 24.58 |
| bgrep 0.1.9 | 15.82 | 27.46 | 67.29 | 74.14 |
| ripgrep 16.0.0 official | 32.12 | 47.26 | 57.52 | 65.38 |
| ripgrep 16.0.0 local v3 | 32.76 | 50.61 | 60.35 | 67.11 |
| ripgrep 15.2.0 | 31.87 | 49.00 | 57.13 | 65.79 |

All 1,260 launches passed affinity, exit, stderr and exact stdout checks. Each case had five warmups and 30 measured rounds. The launcher shuffled cases and program order. These reference timings were collected alongside SpiteGrep. The [earlier B0 timings](../i7-14650hx/README.md) came from a separate run.

### How large are the differences?

Each value is the median within-round ratio of the external program's duration to Archmage sparse. Parentheses give [95% bootstrap intervals](../../tools/lab/compare.md). A ratio above 1 favors SpiteGrep. Pairing by round can give a different ordering from comparing two independent medians.

| Reference | L count | L lines | R count | R lines |
|---|---:|---:|---:|---:|
| bgrep 0.1.9 | 1.02 (0.99–1.02) | 1.01 (0.97–1.06) | 3.60 (3.48–3.66) | 3.05 (2.99–3.13) |
| ripgrep 16 official | 2.04 (1.97–2.09) | 1.76 (1.66–1.81) | 3.10 (3.03–3.18) | 2.73 (2.65–2.74) |

The intervals include parity for bgrep on both L cases and for ISPC, Highway, fused recovery and the duplicate control across all four process cases. Small differences in printed medians provide little basis for choosing a backend here.

## Resident search

Median milliseconds per full count, including verification and line recovery. The query and input are already in memory. The [driver](../../crates/engine/examples/measure.md) verified the ordered bytes before timing and recorded 490 batches including warmups. These measurements exclude file access, process launch and output.

| Plan | L | R |
|---|---:|---:|
| Archmage sparse | 4.78 | 7.66 |
| ISPC sparse | 4.80 | 7.83 |
| Highway sparse | 4.87 | 7.67 |
| Archmage fused LF masks | 4.88 | 7.45 |
| Archmage sparse duplicate | 4.80 | 7.74 |
| Archmage filter then regex | 5.67 | 7.31 |
| Regex on every line | 14.07 | 38.47 |

Sparse recovery searches for line breaks around candidate hits. Fused recovery emits LF masks alongside the pair masks. Fusing helped R in memory by about 3% in paired rounds. It showed no clear advantage in the command. The filtered regex path was about 5% quicker than the ordered verifier in memory on R. On L direct literal checks were faster.

## Follow-up on the verifier

A separate run of 560 launches changed only the verification strategy. All outputs passed the same checks. Compare rows within this table. [Samples](verification/process.csv) · [Summary](verification/summary.csv) · [Executable](verification/programs.csv)

| Archmage command, median ms | L count | L lines | R count | R lines |
|---|---:|---:|---:|---:|
| Sparse with specialized verification | 15.82 | 27.39 | 19.00 | 24.73 |
| Sparse duplicate | 15.71 | 26.63 | 18.65 | 24.95 |
| Pair filter then regex | 16.52 | 27.60 | 18.58 | 24.68 |
| Regex on every line | 26.56 | 37.78 | 50.89 | 56.71 |

For R count, filtering before the same general regex reduced the median from 50.89 to 18.58 ms. The hand-written ordered verifier added little here. Keep Archmage as the baseline and test the filtered regex path on less selective probes before expanding the verifier.

## Limits

This is an x86-64-v3 Windows build with a single worker. Core sibling 9 and background processes were free to run. The clock includes Python launch and pipe overhead. A preliminary short process run checked the harness. The packaged bgrep and ripgrep binaries have their own build settings. The local ripgrep build also targets v3 and uses the default regex engine. The two patterns informed the design. Other patterns were checked for correctness, without timing them.

SpiteGrep currently searches LF-delimited text from one path or stdin. It omits recursive traversal, binary detection and much of the external tools' behavior. These data support a comparison on the two specified warm-file tasks only. Cold I/O, directory search, other CPUs, dense false positives and a broader regex mix remain open.
