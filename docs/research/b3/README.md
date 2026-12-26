# B3 · Process overhead, literal search and source trees

26 December 2026 · i7-14650HX · Windows 10 Pro build 19045 · High performance

**SpiteGrep finished both literal tasks ahead of bgrep in two separate one-worker runs.** On 1,029 real source files it recorded the lowest median in 21 of 24 combinations of corpus, query, output and worker count. The three exceptions were CPython literal searches. Some intervals include parity.

[Reproduce](../../tools/lab/README.md#b3) · [Programs and SHA-256](programs.csv) · [Quartiles and paired intervals](summary.csv) · [Machine and log](../i7-14650hx/manifest.md) · [Input decision](../../decisions/0003-input.md)

## Where the 11 ms went

[B2](../b2/README.md) recorded 15.97 ms in the command and 4.78 ms on a preloaded buffer for the L count. The 11.19 ms difference mixes two experiments. To separate the costs, [instrument a B2 rebuild](../../tools/lab/phases.md) and measure each stage inside a single process invocation.

| B2 phase | Mean ms |
|---|---:|
| Reading the file, 194 Read calls including EOF | 7.106 |
| Remaining stream work including allocation, framing and search | 3.165 |
| Query compilation and planning | 0.145 |
| File opening | 0.026 |
| Argument handling | 0.013 |
| Count formatting and flush | 0.019 |
| Outside the timed body | 5.382 |
| **Total** | **15.856** |

[Raw phases](profile.csv). The means add up before rounding. The outside time includes Windows process creation, runtime startup, cleanup, timing diagnostics, pipe handling and Python harness overhead. A separate version-only launch averaged 4.977 ms. The uninstrumented rebuild averaged 15.542 ms. The outside time cannot be assigned entirely to Windows startup.

Reading plus outside time averaged 12.49 ms. The remaining stream work was about 1.6 ms below the earlier 4.78 ms resident median. A 256 KiB chunk immediately after a read has different cache behavior from a full 50 MB resident pass. This comparison mixes means and earlier medians to explain scale. No cycle-level attribution or cache counters were collected.

## Same log and queries

[B0 generator and oracle](../../tools/lab/baseline.md). The 50,347,177-byte log contains 500,000 records. L is `ERROR|WARN` and selects 50,029 lines. R is `svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}` and selects 28,166. Each process reads a warm file. Count prints the number of selected lines. Lines sends all selected records through a pipe.

Median wall time in milliseconds. Lower is better. One requested worker on logical CPU 8. [Samples](log.csv)

| Program | L count | L lines | R count | R lines |
|---|---:|---:|---:|---:|
| SpiteGrep B3 | 15.00 | 26.92 | 18.69 | 25.90 |
| bgrep 0.1.9 | 16.09 | 28.90 | 67.24 | 76.14 |
| ripgrep 16.0.0 | 31.61 | 49.07 | 57.76 | 66.07 |
| SpiteGrep B2 original | 15.64 | 27.51 | 18.74 | 26.05 |
| B3 duplicate | 15.08 | 27.14 | 18.60 | 25.59 |

B3 uses the [Archmage start scan](../../crates/scan/src/lib.md) and verifies short literals before recovering record boundaries. Count skips the backward boundary search. In paired rounds the B2 to B3 ratio was 1.032 for L count (95% interval 1.021–1.051) and 1.008 for L output (0.985–1.042). The output gain over B2 is inconclusive. The service query kept its B2 path.

### Literal replication

A [second shuffle](repeat.csv) after the tree tests used the same executable hashes, one worker and a different seed. Each pair below is the median of within-round bgrep time divided by B3 time. Values above one favor SpiteGrep.

| Run | B3 count | bgrep count | Count ratio (95%) | B3 lines | bgrep lines | Lines ratio (95%) |
|---|---:|---:|---:|---:|---:|---:|
| Main | 15.00 | 16.09 | 1.064 (1.055–1.071) | 26.92 | 28.90 | 1.068 (1.052–1.101) |
| Repeat | 15.49 | 16.77 | 1.089 (1.054–1.115) | 27.34 | 29.65 | 1.064 (1.050–1.086) |

B3's duplicate control intervals included parity for both literal tasks in both runs. The process timings of the competitors and B2 also varied from the previous session. The paired comparisons within each run provide the cleanest evidence.

### Four requested workers

Logical CPUs 8, 10, 12 and 14 on distinct P-cores. All commands received `-j4` and the same affinity mask. How each program schedules a single file is implementation dependent. SpiteGrep cuts at LF boundaries, opens independent file handles and merges in order. [Samples](parallel.csv)

| Program | L count | L lines | R count | R lines |
|---|---:|---:|---:|---:|
| SpiteGrep B3 | 12.44 | 23.34 | 13.87 | 19.68 |
| bgrep 0.1.9 | 14.47 | 39.71 | 39.25 | 61.07 |
| ripgrep 16.0.0 | 30.77 | 46.14 | 54.64 | 63.22 |

### Input experiments

The [buffer sweep](sweep.csv) used L count, 15 measured rounds after five warmups. Switching from 256 KiB to 512 KiB changed the median from 15.42 to 15.15 ms with a paired interval spanning parity. Mapping took 26.92 ms. The B2-style sparse strategy in the B3 executable took 16.45 ms. Keep 256 KiB and automatic literal verification as defaults. The mapping result applies to this host and cache state.

## Real source trees

[Manifest, exact patterns and digests](trees.csv) · [Extraction and independent oracle](../../tools/lab/trees.md)

| Project | Tracked source subset | Files | Bytes | L | R |
|---|---|---:|---:|---|---|
| [ripgrep](https://github.com/BurntSushi/ripgrep/tree/669cb4c755db20b26c3af3d923c042ae224c7496) | crates, Rust | 91 | 1,827,148 | `Result\|Option` | `pub fn [a-z_]+` |
| [Highway](https://github.com/google/highway/tree/2607d3b5b0113992fe84d3848859eae13b3b52c1) | hwy, C++ sources and headers | 213 | 6,367,692 | `HWY_API\|HWY_INLINE` | `template *<class [A-Z]` |
| [CPython](https://github.com/python/cpython/tree/ebf955df7a89ed0c7968f79faec1de49f61ed7cb) | Modules, Objects and Python, C sources and headers | 725 | 27,274,968 | `PyErr_SetString\|PyErr_Format` | `Py[A-Za-z]+_Check\(` |

Each command recursively walks a materialized tree. No concatenation or file list is supplied. All tools use `--no-ignore -a`. Count prints each positive file count. Lines prints path-prefixed records. The checker normalizes path separators and inter-file order and checks all record bytes and ordering within each file against Python byte regexes.

### One worker · [samples](tree1.csv)

| Tree and query | B3 count | B3 lines | bgrep count | bgrep lines | rg count | rg lines |
|---|---:|---:|---:|---:|---:|---:|
| ripgrep L | 7.85 | 8.02 | 9.10 | 9.42 | 8.55 | 9.31 |
| ripgrep R | 8.03 | 7.83 | 9.46 | 9.72 | 8.46 | 8.85 |
| Highway L | 10.58 | 12.47 | 12.50 | 14.54 | 12.05 | 16.03 |
| Highway R | 10.45 | 11.41 | 13.16 | 14.15 | 11.29 | 13.65 |
| CPython L | 24.13 | 25.10 | 26.17 | 26.78 | 23.37 | 26.52 |
| CPython R | 21.39 | 21.84 | 39.89 | 39.75 | 28.39 | 30.02 |

### Four workers · [samples](tree4.csv)

| Tree and query | B3 count | B3 lines | bgrep count | bgrep lines | rg count | rg lines |
|---|---:|---:|---:|---:|---:|---:|
| ripgrep L | 7.14 | 7.28 | 7.70 | 7.73 | 9.36 | 9.56 |
| ripgrep R | 7.33 | 7.17 | 7.85 | 8.04 | 9.27 | 9.58 |
| Highway L | 8.54 | 10.10 | 9.11 | 10.28 | 10.99 | 12.52 |
| Highway R | 8.29 | 9.45 | 9.00 | 10.27 | 10.97 | 11.50 |
| CPython L | 15.99 | 17.18 | 13.87 | 15.63 | 16.58 | 19.07 |
| CPython R | 15.14 | 15.17 | 20.83 | 19.71 | 17.82 | 17.93 |

On CPython L count with one worker, ripgrep's paired interval favored it over B3. With four workers bgrep had lower medians for both CPython L tasks but both paired intervals spanned parity. The two alternatives share the prefix `PyErr_`. Testing a longer probe and balancing partitions by byte size are useful next experiments. This run did not isolate either effect.

## Protocol and limits

The comparisons used 30 measured rounds after five warmups with deterministic shuffling, except the shorter input sweep. The [launcher](../../tools/lab/b3.md) checks each child mask, exit, stderr and output. [Statistics](../../tools/lab/results.md) include medians, quartiles and paired bootstrap intervals. The archived suite includes 4,190 process comparisons plus 105 attribution and control invocations, including warmups. Earlier pilots guided the implementation and are excluded.

B3 was compiled with the B2 native toolchain and x86-64-v3 flags. The default uses Archmage. The saved B2 binary matches its published digest. Both external programs are official Windows packages. CPU siblings and background work were unrestricted. These are warm-cache end-to-end results on a single system. The selected source trees exclude generated build directories, dot entries and binary content. SpiteGrep lacks ignore-file support, binary sniffing and many search flags. Parallel output can consume memory proportional to all selected records. The timing results cover only the specified tasks.
