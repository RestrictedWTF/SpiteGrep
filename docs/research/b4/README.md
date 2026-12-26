# B4 · Adaptive SIMD probes and Windows overhead

26 December 2026 · Core i7-14650HX · Windows 10 Pro build 19045 · High performance

**B4 closed the one-worker CPython gap.** On the literal query, B3 took 24.41 ms to count, ripgrep took 23.39 ms and B4 took 22.39 ms. A second shuffle confirmed the order. With four workers, B4 beat ripgrep and remained close to bgrep. Both four-worker count medians favored bgrep, with paired intervals spanning parity.

[Reproduction](../../tools/lab/README.md#b4) · [B3 results](../b3/README.md) · [Design](../../decisions/0004-adaptive.md) · [Process summaries](summary.csv) · [Windows and resident quartiles](details.csv)

## What the probes changed

The [pinned CPython subset](trees.csv) contains 725 C source and header files totaling 27,274,968 bytes. The literal pattern is `PyErr_SetString|PyErr_Format`. Both branches start with P. B3 emitted 292,688 candidate offsets for 4,898 matching lines.

The [new selector](../../crates/scan/src/probe.md) samples 512 bytes distributed across each sufficiently large chunk. It estimates how selective a pair of mandatory byte positions will be. It uses either one shared pair, two alternative pairs, or the B3 first-byte scan. Only full literal verification accepts a hit. CPython selected shared pairs in 369 chunks, distinct pairs in 365 and the initial byte in 15.

| Input | First-byte candidates | Adaptive candidates | First-byte ms | Adaptive ms |
|---|---:|---:|---:|---:|
| CPython | 292,688 | 32,788 | 5.183 | 3.069 |
| Highway | 51,792 | 35,440 | 1.106 | 1.094 |
| ripgrep | 5,800 | 5,134 | 0.105 | 0.120 |
| 50 MB log | 76,726 | 76,726 | 4.630 | 4.614 |

[Resident rounds](probes.csv) · [Earlier pass](initial.csv) · [Example fingerprint](resident.csv)

The earlier pass used a standalone release build of the example. The table uses the example emitted by the release workspace test build, which has a different binary fingerprint. Both use the same Rust source. The resident driver streams already loaded files through a reusable buffer. Candidate counts include all offsets before duplicate-line suppression. CPython eliminated 88.8% of candidate callbacks and took about 41% less time. The earlier pass measured 5.09 and 3.20 ms respectively. The smaller Rust corpus shows why candidate reduction alone is insufficient. On the log, all 193 chunks retained the first-byte strategy.

## CPython command times

Median milliseconds including launch, traversal, search and pipe handling. Count prints each positive file count. Lines prints every selected record with its path. The comparison alternates six arms in shuffled order for five warmups plus 30 measured rounds. The repeat uses new shuffle seeds and the same executables. Each output matched the independent Python oracle after normalizing path separators and inter-file order. The duplicate repeats the exact default command. Forcing `--strategy=first` on B4 isolates the probe decision in the same executable.

### One worker · [main](python1.csv) · [repeat](repeat.csv)

| Program | Count | Lines | Repeat count | Repeat lines |
|---|---:|---:|---:|---:|
| SpiteGrep B4 | 22.39 | 23.27 | 22.43 | 23.53 |
| B4 forced first byte | 24.31 | 25.32 | 24.11 | 25.55 |
| SpiteGrep B3 | 24.41 | 24.94 | 24.08 | 25.56 |
| ripgrep 16 | 23.39 | 25.77 | 23.69 | 26.48 |
| bgrep 0.1.9 | 25.76 | 26.94 | 25.75 | 27.50 |
| B4 duplicate | 22.47 | 23.54 | 22.40 | 23.62 |

The median within-round ripgrep to B4 count ratio was 1.046 (95% bootstrap interval 1.031–1.063) and 1.050 (1.032–1.065) on repeat. Against forced first-byte mode the corresponding ratios were 1.078 and 1.074. B4's duplicate intervals included parity. The regex control `Py[A-Za-z]+_Check\(` used the existing verifier. On one worker it took 21.13 ms for B4, 21.46 for B3, 28.67 for ripgrep and 39.67 for bgrep.

### Four workers · [main](python4.csv) · [repeat](repeat4.csv)

| Program | Count | Lines | Repeat count | Repeat lines |
|---|---:|---:|---:|---:|
| SpiteGrep B4 | 13.45 | 13.25 | 14.86 | 16.05 |
| B4 forced first byte | 13.34 | 14.57 | 15.52 | 16.45 |
| SpiteGrep B3 | 14.33 | 14.61 | 15.64 | 16.44 |
| ripgrep 16 | 15.07 | 15.23 | 16.04 | 16.97 |
| bgrep 0.1.9 | 13.14 | 13.68 | 14.09 | 15.06 |
| B4 duplicate | 13.38 | 14.37 | 15.13 | 15.90 |

The paired count ratios for bgrep versus B4 were 0.982 (0.935–1.022) and 1.051 (0.954–1.096). The median of paired ratios can order the arms differently from two independent medians. Neither count interval excludes parity. The output medians changed order on repeat. The existing directory scheduler partitions sorted paths by file count and holds each worker's output until merging. This experiment held that scheduling policy fixed.

### Other inputs · [main](other.csv) · [repeat](check.csv)

Each cell is a one-worker process median in ms. A means automatic and F means forced first-byte selection.

| Input | A count | A lines | F count | F lines | Repeat A count | Repeat A lines | Repeat F count | Repeat F lines |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Log literal | 14.94 | 26.66 | 14.83 | 26.28 | 15.19 | 27.35 | 15.15 | 27.32 |
| Log regex | 18.84 | 24.57 | 18.86 | 24.92 | 19.06 | 26.13 | 18.91 | 26.00 |
| ripgrep literal | 8.17 | 8.17 | 7.84 | 8.18 | 8.14 | 8.31 | 8.19 | 8.33 |
| Highway literal | 11.16 | 13.95 | 10.87 | 12.60 | 10.97 | 13.73 | 11.13 | 14.12 |

On Highway the first comparison favored the simpler scan. That effect did not repeat. Both log queries showed intervals spanning parity in the two same-binary comparisons. Probe selection applies only to eligible Archmage two-literal plans. The thresholds were developed with these workloads in view. Other codebases, distributions and processors may behave differently.

## Inside the Windows read cost

[Raw I/O samples](io.csv) · [Measured images](windows.csv) · [Counter definitions and timing boundaries](../../crates/cli/examples/io.md)

The B2 profile averaged 7.11 ms inside read calls. This separate experiment used a precompiled first-byte query and stable warm log to keep the search behavior constant. Medians below exclude launch, opening the file and establishing mappings. Read time is included in the scan. The copy control uses the same buffered scanner and a resident byte slice.

| Input path | Read calls | Inside reads ms | Whole scan ms |
|---|---:|---:|---:|
| 4 KiB | 12,501 | 21.73 | 25.34 |
| 64 KiB | 770 | 7.41 | 9.73 |
| 256 KiB | 194 | 6.66 | 8.97 |
| 1 MiB | 50 | 6.71 | 8.92 |
| 256 KiB sequential hint | 194 | 6.64 | 8.91 |
| 256 KiB random hint | 194 | 6.69 | 8.95 |
| 256 KiB resident copy | 194 | 2.48 | 4.77 |
| Direct resident scan | 0 | — | 3.72 |
| First scan of new mapping | 0 | — | 17.38 |
| Second scan of same mapping | 0 | — | 3.65 |

Increasing reads from 256 KiB to 1 MiB removed 144 calls without a material reduction in read time. The same-buffer memory control took about 4.18 ms less inside reads. The first scan of a mapping recorded a median 12,316 process page faults. The second recorded zero. These counters do not distinguish soft faults from physical I/O.

### Hold call count fixed and vary locality

In 192 transfers of exactly 256 KiB each, compare moving forward through 48 MiB with revisiting the initial block. Validate every byte after timing each transfer. The table reports the sum of the transfer intervals, excluding the comparisons.

| Source | Walk 48 MiB | Repeat first block |
|---|---:|---:|
| Positioned file reads | 6.70 ms | 1.07 ms |
| Resident memory copies | 2.50 ms | 0.79 ms |

The same number of calls and bytes cost very different amounts as the working set changed. The 256 KiB scanner recorded 50,347,177 logical read bytes and about 19.90 million thread cycles for the whole pass, versus zero OS read bytes and about 10.58 million cycles for the resident copy. These results show sensitivity to data locality and Windows file access. They cannot divide the residual between filesystem work, filter drivers, caching and memory traffic. No cold-cache or physical disk timing was performed.

## Inside the Windows launch cost

[Raw startup samples](startup.csv) · [Measurement method](../../tools/lab/windows.md)

Use the same QPC clock in child and parent. Fifty measured rounds follow five warmups. Popen is timed from the initial parent stamp until the parent has a process handle. Its interval overlaps the pre-main timeline. Phase medians are independent.

| Command | Wall ms | Popen ms | To Rust main ms | Command body ms | After body ms |
|---|---:|---:|---:|---:|---:|
| Instrumented version | 5.070 | 0.922 | 4.197 | 0.029 | 0.774 |
| Instrumented log count | 14.629 | 0.853 | 3.992 | 9.565 | 1.083 |

The pre-main interval includes the parent launch work, OS process creation, scheduling, loader and runtime initialization. The last interval includes reporting the timestamp, exit and parent pipe completion. The instrumented image differs from the normal build. The measurements cannot isolate individual loader or scheduler costs.

| Uninstrumented control | Median wall ms |
|---|---:|
| SpiteGrep version, two pipes | 4.787 |
| Tiny Rust version writer, two pipes | 4.761 |
| SpiteGrep version, wait before reading | 4.813 |
| SpiteGrep version, wait and only stdout piped | 4.707 |

The small control was 129,536 bytes versus 1,654,272 bytes for the CLI. The similar launch times suggest limited headroom in version formatting, executable size alone or parent pipe handling on this system. Reusing a process for repeated queries is worth measuring separately.

## Scope

All comparisons used the [B3 Windows setup](../b3/README.md), logical CPU 8 or CPUs 8, 10, 12 and 14 on separate P-cores, and the same three source revisions. No power settings or system caches were changed deliberately. [Program hashes](programs.csv) include the exact B3 image. [Analysis](../../tools/lab/b4stats.md) retains warmups, checks round completeness and reports paired intervals without multiple-comparison correction. The process comparisons cover 4,200 launches, plus 330 separate startup controls. The I/O driver collected 490 passes. These results support the specified workloads on this laptop.
