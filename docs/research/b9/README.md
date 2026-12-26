# B9 · Automatic search after a save

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · four service workers on CPUs 8, 10, 12 and 14

**After an in-place edit, the resident client received full matching lines in 124.5 µs at the median and 260.3 µs at p95.** After replacing the file by rename, the median was 163.1 µs and p95 was 315.6 µs. The 300 µs target holds for the typical repeated search. Large replies and occasional stalls still exceed it.

[Raw timings](samples.csv) · [Per-query distributions](summary.csv) · [Tree and answer digests](fixtures.csv) · [Binary identities](programs.csv) · [Reproduce](../../tools/lab/README.md#b9) · [Decision](../../decisions/0009-watch.md)

## Timing boundary

Write one alternate version and immediately send the ordinary automatic query. The first timer starts when the file closes or the replacement rename returns. It includes opening a new named pipe connection, draining directory events, checking and reading changed content, updating the answer, receiving every output byte into a reusable vector and reading the terminal total. No changed path, sleep, debounce or preliminary refresh. The launcher checks the total and exact bytes after timing. It then times the identical automatic request and checks the other output mode.

The service and Rust client are already running. Both the data and the six result sets are warm. An automatic request triggers refresh. The service does not send unsolicited results. Startup, the editor, durability flushes and terminal rendering are outside the measurement. The last column adds the actual write or temporary-file creation and rename to each first response before taking its median.

| Save and response | n | Median µs | p95 µs | p99 µs | Under 300 µs | Repeat median µs | Including write, median µs |
|---|---:|---:|---:|---:|---:|---:|---:|
| In-place count | 1,800 | 93.6 | 201.4 | 315.4 | 1,774 (98.6%) | 22.3 | 193.4 |
| In-place lines | 1,800 | 124.5 | 260.3 | 443.1 | 1,734 (96.3%) | 42.3 | 221.5 |
| Replace count | 1,800 | 135.3 | 242.7 | 320.8 | 1,767 (98.2%) | 25.1 | 409.4 |
| Replace lines | 1,800 | 163.1 | 315.6 | 449.4 | 1,688 (93.8%) | 46.0 | 441.3 |

The largest first replies by elapsed time took **8.13 ms** in place and **14.78 ms** after replacement. Both samples remain in the distributions. These timings alone cannot identify why the client waited.

## Scaling and controls

Full-line response, µs. The three queries have equal weight. The first three columns of times are in-place control medians. B8 is the [preserved binary](../b8/programs.csv) with automatic metadata refresh and count caching. B9 metadata retains both caches with `--no-watch`. B9 rescan keeps notifications and count caching with line caching disabled. The last two columns have both notifications and result caches enabled.

| Tree | Files | Input MB | B8 | B9 metadata | B9 rescan | In place median / p95 | Replace median / p95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| CPython subset | 725 | 27.27 | 3,004 | 1,999 | 779 | 130.9 / 288.6 | 164.3 / 332.9 |
| CPython C, headers and Python | 3,196 | 70.42 | 13,324 | 10,516 | 2,571 | 126.0 / 270.3 | 170.3 / 336.7 |
| Blood sources | 6,228 | 216.21 | 31,278 | 22,926 | 4,868 | 113.6 / 222.0 | 158.0 / 284.3 |

Each control cell has 30 measured full-line queries. Each watched cell with both caches has 600. The [native launcher](../../tools/bench/src/watch.md) uses the same client for all final arms. Runs are separate service invocations. The controls show that inventory and a fresh content scan can each exceed the entire target. These are different source mixes and result sizes. Blood's larger input includes a smaller edited file and two small replies.

## Output size matters

In-place first full-line responses, 200 samples per row. The payload sizes are for version 0.

| Tree | Query | Bytes | Median µs | p95 µs | Under 300 µs |
|---|---|---:|---:|---:|---:|
| CPython subset | L | 481,962 | 159.5 | 378.8 | 178 |
| CPython subset | R | 225,778 | 121.6 | 261.7 | 195 |
| CPython subset | S | 500 | 88.5 | 170.2 | 198 |
| CPython | L | 503,250 | 158.4 | 375.5 | 178 |
| CPython | R | 252,403 | 116.3 | 230.2 | 195 |
| CPython | S | 785 | 85.2 | 162.5 | 199 |
| Blood | L | 358,090 | 146.9 | 262.0 | 193 |
| Blood | R | 5,085 | 94.5 | 189.0 | 199 |
| Blood | S | 321 | 91.3 | 170.5 | 199 |

Both [CPython](https://github.com/python/cpython/tree/ebf955df7a89ed0c7968f79faec1de49f61ed7cb) fixtures alternate the B8 edit to `Objects/listobject.c` (132,850 bytes). L is `PyErr_SetString|PyErr_Format`, R is `Py[A-Za-z]+_Check\(` and S is `PyList_Check(Exact)?\(op\)`. The small tree covers Objects, Python and Modules. The broader tree includes .py, .c and .h across the repository.

[Blood](https://github.com/anomalyco/blood/tree/103c292fdff467dcdb331371a9d7494658125627) uses .blood files. Change one return type from BirWire to BirFile in `compiler/asm/lower_x64_tests.blood` (104,514 bytes). L is `BirWire|BirBlock`, R is `pub fn [a-z]+_[a-z_0-9]+.*BirWire` and S is `xt_three_word_wire`. Each L and R loses a hit on version 1. S preserves counts while changing the full text. Each measured save has a same-pattern full-text check even when count comes first.

## Evidence and limits

The [fixture builder](../../tools/lab/b9.md) creates independent Python byte-regex oracles. All 7,200 main edits and 540 control edits passed along with warmups. The restored trees matched their original digests. The [analysis](../../tools/lab/b9stats.md) excludes 12 warmups per invocation and pools the two watched runs. It retains all measured observations. Repeated edits to one hot file model an edit loop. Unseen patterns, projects that exceed memory, concurrent writers, structural churn and different filesystems require separate measurements. Delivery can lag on other workloads.

The [initial suite](initial/summary.csv) used the previous read path and pipe reader ([timings](initial/samples.csv), [binaries](initial/programs.csv)). In a client-only crossover on that server, 600 edits per run on the broader CPython tree with seed 914, the largest reply's median went from [214 µs](initial/ab0.csv) to [182](initial/ab1.csv) and [180](initial/ab2.csv), then back to [198](initial/ab3.csv). The updated reader passes slices from a 64 KiB buffer. The final service also opens the edited leaf directly and validates its guarded handle. The initial-to-final difference combines both changes and run variation.

The next useful measurement is to separate read, patch and delivery time for the 503 KB case and test a changing set of files and queries. The current cache still moves suffix bytes on length changes and sends the entire answer each time.
