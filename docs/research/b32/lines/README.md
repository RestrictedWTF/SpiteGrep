# B32 · Exact changed lines and read notifications

[Storage decision](../../../decisions/0032-postings.md#finding-changed-lines) · [Common prefix](../../../crates/scan/src/prefix.md) · [Patches](../../../tools/catalog/src/patch.md) · [Commands](../../../tools/lab/README.md#b32-changed-lines) · [Program identities](programs.csv)

## Warm service results

**Eight of nine cases cleared 100 µs p99 in the paired warm replay.** The control passed four. The remaining miss was Blood resize, where the line implementation performed worse at p99. Across 12,960 measured saves per version the median / p95 / p99 changed from 21.1 / 43.6 / 99.1 µs to 19.5 / 35.0 / 83.2 µs. Overall misses fell from 124 to 85. On the largest registered query alone, pooled p99 changed from 104.9 to 88.6 µs.

This compares release binaries from 4c8395b and the line-based patch finder with no optional read signal. The previous [direct polling experiment](../dispatch/README.md) used different runs. On this i7-14650HX the independent catalog service and its client used normal scheduling, no affinity or priority changes, three registered queries, automatic notifications, retained file handles and complete private copies. The clock starts at file close. Retained readers are opt-in and [can interfere with atomic saves](../README.md#file-sharing-and-atomic-saves).

Run six paired passes, one per tree permutation, alternating binary order by pass and tree position. Each of the nine cases includes 1,440 measured replies per build. The driver checks byte equality and counts for every answer. The line change reduced every median, including Blood resize. Tail latency is sensitive to scheduling and run order. This experiment cannot establish a sustained deadline. See [per-query results](linewarm/edits.csv) and [copy traffic](linewarm/traffic.csv). Before uses 4 KiB blocks and after uses line spans.

| Tree | Save | Before p99 | Line median / p95 / p99 (µs) | Before misses | Line misses |
|---|---|---:|---:|---:|---:|
| CPython 725 | Hot | 74.3 | 20.65 / 29.0 / 73.3 | 9 | 5 |
| CPython 725 | Mixed | 76.3 | 19.45 / 32.7 / 54.4 | 11 | 5 |
| CPython 725 | Resize | 99.3 | 19.25 / 33.5 / 52.4 | 13 | 3 |
| CPython 3,196 | Hot | 111.7 | 21.6 / 30.6 / 95.1 | 20 | 13 |
| CPython 3,196 | Mixed | 101.1 | 19.8 / 33.6 / 85.1 | 16 | 11 |
| CPython 3,196 | Resize | 111.9 | 19.8 / 35.8 / 63.7 | 16 | 3 |
| Blood 6,228 | Hot | 103.5 | 16.2 / 35.6 / 98.4 | 16 | 14 |
| Blood 6,228 | Mixed | 103.6 | 16.9 / 41.9 / 93.3 | 16 | 12 |
| Blood 6,228 | Resize | 75.4 | 17.1 / 44.0 / 108.6 | 7 | 19 |

## Isolated comparison

The [example](../../../tools/catalog/examples/ranges.md) replays eight unique file pairs. See [ten alternating pairs of processes](ranges/) and [per-file medians](ranges/summary.csv). The byte totals cover the new file ranges handed to the exact matcher across eight input pairs. This change still reads the entire file and checks all unchanged intervals. An unchanged input can yield no ranges. Timings cover the comparison and patch list, excluding I/O and query evaluation.

| Input shape | Fixed bytes | Line bytes | Median speedup | Faster files |
|---|---:|---:|---:|---:|
| Same-size fixture edit | 26,986 | 633 | 1.665× | 8/8 |
| Resize | 27,007 | 654 | 1.712× | 8/8 |
| Restore archived content | 0 | 0 | 1.896× | 8/8 |
| Scattered byte edits | 532,471 | 249,412 | 1.654× | 8/8 |
| Rewrite with one repeated byte | 811,354 | 811,354 | 0.844× | 1/8 |

The rewrite case returns one whole-file span almost immediately on both paths. Locating the first difference precisely costs up to about 15 ns extra in the per-file medians here. A different workload with many shifted line boundaries can also cover most of the file.

### Instruction selection

The [release excerpt](prefix.txt) is from the measured line-based ranges executable. The Rust source expresses the wide test with XOR and OR. LLVM instead emitted eight 64-bit lane equality comparisons across 256 bytes and reduced their masks with VPAND, VPERMD, VPSLLD and VTESTPS. The narrower loop uses VPCMPEQB, VPMOVMSKB and TZCNT to locate a mismatch. The last bytes use scalar loads. Instruction addresses apply to the listed binary only.

## Parked service diagnostics

The [read notification prototype](signal.diff) requests read caching on separate asynchronous local file handles for up to eight retained files. The same loop waits on those events and the directory watcher. A completion adds a candidate path and can start prefetching. An ordinary notification is still sufficient. The post-close query still reads the complete saved file, checks stamps before and after reading and compares the actual bytes. No editor hints, requests to change scheduling or write caching. The prototype is restricted to the lab's local C drive. The ordinary library and CLI have no new lock behavior.

The experiment uses the read level of [FSCTL_REQUEST_OPLOCK](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ni-winioctl-fsctl_request_oplock) with [overlapped handles](https://learn.microsoft.com/en-us/windows/win32/fileio/opportunistic-lock-operations). Its optional handles have file-sharing and lifecycle costs. Only run the patch on a throwaway local fixture. The experiment does not establish compatibility with unrelated editors, remote filesystems or atomic saves.

The [control](../wake/README.md) is the earlier instrumented direct-poll run. These are separate diagnostic trials with 36 measured rounds per seed, all three expressions, the same full-copy timer, 250 ms idle and a parked-state check before each save. For each case the p99 is the maximum of 72 samples. The control includes background compilation during part of the smaller CPython run. Scheduler placement also varied. Keep the release results separate.

Each row covers 648 checked replies. Early counts saves where the host collected the path between the beginning of the write and close. E counts host entries on efficiency cores. All timings are in µs. A miss means at least 100 µs after close.

| Trial | Early | E | Misses | After close median / p95 / p99 | Dispatch p99 | Save start to reply p99 |
|---|---:|---:|---:|---:|---:|---:|
| [Control](../wake/idlecontroltrace/) | 548 | 124 | 56 | 51.15 / 114.8 / 164.6 | 58.5 | 471.3 |
| [Line changes](idlelinetrace/) | 521 | 137 | 82 | 50.35 / 132.9 / 185.3 | 100.0 | 494.8 |
| [Read signal](idlesignaltrace/) | 619 | 143 | 29 | 55.75 / 97.0 / 146.2 | 45.4 | 459.1 |
| [Both](idlecombinedtrace/) | 622 | 103 | 29 | 53.5 / 98.0 / 131.2 | 44.4 | 512.1 |

The line change lowered observed update p99 from 13.4 to 8.5 µs. End-to-end p99 after idle regressed in the same run. The combined prototype had the lowest post-close p99 and the highest save-start p99. All nine cases still missed the post-close target. Of its 29 misses, 22 occurred among 103 entries on efficiency cores. Placement is observational. The read, comparison and delivery stages individually reached 69.6, 30.6 and 47.8 µs at p99. Those percentiles come from different requests and cannot be summed.

Both signal variants reported 308 breaks per tree including setup and warmup with no failed arms. Keep the read signal experimental pending tests of save latency, cancellation, file replacement and burst behavior. The release build takes only the exact line change. See [CPU groups](groups.csv), [stage distributions](segments.csv), [individual cases](latency.csv) and [stage timings by workload](stages.csv).

## Phase sensitivity

The [offline replay](../../../tools/lab/b32cores.md#phase-sensitivity) asks how many deadlines each trial would still miss if specific stages took half as long on every request. Only the first row is measured. The other rows are arithmetic scenarios. Each cell gives pooled p99 in µs, misses out of 648 and passing workloads out of nine. See [all reductions](sensitivity.csv).

| Stage halved | Line changes | Read signal | Both |
|---|---:|---:|---:|
| None | 185.3 / 82 / 0 | 146.2 / 29 / 0 | 131.2 / 29 / 0 |
| Dispatch | 158.95 / 54 / 0 | 140.15 / 21 / 0 | 121.5 / 22 / 1 |
| File read including checks | 168.4 / 41 / 0 | 110.75 / 9 / 3 | 99.95 / 6 / 5 |
| Transfer only | 175.7 / 57 / 0 | 133.45 / 19 / 1 | 109.75 / 13 / 2 |
| Comparison | 176.1 / 66 / 0 | 134.95 / 21 / 1 | 121.15 / 18 / 1 |
| Query update | 184.25 / 78 / 0 | 144.65 / 24 / 0 | 129.55 / 27 / 0 |
| Delivery | 172.3 / 70 / 0 | 142.5 / 24 / 0 | 122.15 / 21 / 1 |
| Dispatch, read and comparison | 115.35 / 10 / 4 | 87.45 / 4 / 5 | 82.85 / 3 / 7 |

Even subtracting all dispatch time leaves 14 misses in the combined trial. Halving read time would leave six across four workloads. Its hypothetical 99.95 µs pooled p99 lies within the observed 0.3 µs discrepancy between the two timer calculations. Chasing a pooled threshold alone would conceal the per-workload misses. The next test should target the read path, preserve complete byte verification and measure from both sides of the file close.
