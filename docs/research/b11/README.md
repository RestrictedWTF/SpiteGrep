# B11 · Four Blood CLI cases and cold source searches

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · High performance

**SpiteGrep 0.10.0 won all four fresh-process medians in both run orders on this host.** The smallest pooled margin was 0.655 ms on literal count. Four-worker post-edit search missed the 100 µs p95 target. The best of the three primary workloads was a single hot file at 167.6 µs p95.

[Reproduce](../../tools/lab/README.md#b11) · [Program hashes](programs.csv) · [Decision](../../decisions/0011-parallelism.md) · [B10](../b10/README.md)

## Fresh processes

Reproduce the [four bgrep cases](https://github.com/anomalyco/blood/blob/103c292fdff467dcdb331371a9d7494658125627/apps/bdev/bench/cli/cases.blood#L482-L491) and [input generator](https://github.com/anomalyco/blood/blob/103c292fdff467dcdb331371a9d7494658125627/apps/bdev/bench/cli/corpus.blood) from Blood revision `103c292` with a [local Windows runner](../../tools/lab/b11.md). The bgrep binary is the packaged Windows release 0.1.9. Build both SpiteGrep revisions with native features and x86-64-v3. This measures the executables available on this system. Compiler targets can differ.

[Raw rounds](fresh.csv) · [Medians, p95s, paired intervals and individual suites](process.csv). Times in milliseconds. Speedup divides the bgrep median by the B11 median. Wins compare the same round.

| Upstream case | bgrep | B10 | B11 | Speedup | B11 wins |
|---|---:|---:|---:|---:|---:|
| `log_count_1t` | 15.640 | 15.387 | **14.986** | 1.044× | 64/96 |
| `log_regex_1t` | 71.400 | 19.850 | **19.962** | 3.577× | 96/96 |
| `tree_count_1t` | 230.328 | 167.387 | **167.935** | 1.372× | 36/36 |
| `tree_count_mt` | 44.065 | 161.165 | **33.064** | 1.333× | 36/36 |

On the 50,347,177-byte log, the literal is `ERROR` alone. There are 24,926 selected lines. The full regex `svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}` emits 28,166 lines and 2,835,982 bytes. The generated tree has 100 directories with 100 files each. Exactly 271 paths have one `NEEDLE_A` match. Verify log stdout byte for byte and tree records as sorted lists against an independent Python oracle before and after each series.

Every timed sample starts a new process. Use `--no-config` on all commands and `BGREP_NO_CACHE=1` throughout. Send output to NUL, require successful exit and time from process launch through wait. No application index, result reuse, path hints, pattern-specific shortcuts or resident server. The OS file cache is warm. Serial cases use `-j1` on logical CPU 8. The fourth case omits the worker flag for every executable and leaves affinity unrestricted. This measures default policy. It does not equalize CPU consumption. B11 can use 24 logical CPUs on this machine. B10 defaults to one.

Rotate all three programs and alternate direction. Reverse the cases and slot order on the second pass. Retain three negative warmups per program and case in each pass. Analyze 792 measured launches across both passes. Resample within-round differences 5,000 times. These intervals capture sample variability on one machine and do not account for drift between hosts or builds.

The difference between literal medians widened from **0.254 ms** with B10 to **0.655 ms** with B11. Across the two passes the B11 medians were 14.896 and 15.108 ms against 15.534 and 15.735 ms. The median paired saving was 0.538 ms with a 95% bootstrap interval of 0.375–0.776 ms. Literal p95 went the other way at **26.81 ms versus 26.21 ms**. B11 also trailed B10 slightly on the regex and serial tree medians. The gains apply to these particular cases. SpiteGrep has narrower file traversal and search semantics than general-purpose grep tools.

## Resident queries

[Samples](samples.csv) · [Distributions](summary.csv) · [Oracle ledger](../b10/fixtures.csv) · [Method](../../tools/bench/src/delivery.md)

Use the [B10 fixture set](../../tools/lab/b10.md) of 725 CPython files, 3,196 CPython files and 6,228 Blood sources. Run a four-worker service on logical CPUs 8, 10, 12 and 14, a resident client with ordinary affinity, an eight-query LRU, line caching and a mapped result channel. Run seeds 1101 and 1102 in opposite orders. Exclude 12 warmups per invocation. Include all remaining rows. The Rust client compares every mapped answer, total, owned copy and immediate repeat with the oracle, then verifies final queries and restores the files. The runner also verifies the restored digests.

### Cold patterns

Cycle twelve distinct patterns through eight slots so the first request always misses the query cache. The immediate repeat is separate. Cold here describes query state on an already loaded tree. `cold` has no write. `churn` rotates file edits as well. Each cell pools 576 first requests across three trees. Times are µs from issuing the request or closing the saved file to a complete readable view.

| Case | B10 median | B11 median | Forced AVX2 trigram median | Indexed median | Indexed p95 |
|---|---:|---:|---:|---:|---:|
| Cold pattern | 2,481.50 | 2,261.65 | 2,815.40 | **522.80** | 1,874.7 |
| Cold pattern after edit | 2,284.10 | 1,809.25 | 2,387.75 | **734.85** | 2,017.2 |

The opt-in document index cut pooled median time by **4.33×** on cold patterns and **2.46×** under churn relative to unindexed B11. Forcing the byte-level probe on eligible anchors across large files was slower overall. Earlier sampling per document also regressed in development. Auto now uses the three-byte filter on short slices and memmem at 4 KiB and above. The index uses AVX2 to build signatures, checks necessary bits before scanning and verifies surviving files. These measurements cannot attribute the index gain to SIMD alone.

| Cold workload | B11 µs | Indexed µs | Startup ms, B11 / indexed | Signature MiB |
|---|---:|---:|---:|---:|
| CPython subset | 767.45 | 342.00 | 22.58 / 32.60 | 3.79 |
| CPython expanded | 2,261.65 | 459.25 | 67.20 / 80.52 | 10.80 |
| Blood | 5,099.00 | 1,192.60 | 155.62 / 183.28 | 35.26 |

Startup is launch through service readiness, excluding channel setup, with only two launches per cell. Signature sizes count allocated words only. The index adds memory beyond the line-cache budget. Startup and index construction are outside the query timer. Changed documents defer rebuilding their signature until a full worker scan needs it.

### Automatic edits

Start immediately after the final close. No changed-path hint, settling delay, explicit refresh or retry. Include event handling, reread, search, update and publication. Stop when all bytes can be read. Owned time also includes copying those bytes. Exclude writing, rendering and client startup. Use three resident patterns with 2,160 measured edits per row and build. Times in µs.

| Workload | B10 median / p95 | B11 median / p95 | B11 copied median | B11 below 100 |
|---|---:|---:|---:|---:|
| One hot file | 81.50 / 178.0 | **79.80 / 167.6** | 87.8 | 1,592 |
| Four files in rotation | 95.60 / 184.8 | **97.05 / 193.5** | 104.2 | 1,156 |
| Rotation with growth and shrinkage | 108.45 / 211.9 | **94.25 / 207.2** | 101.3 | 1,248 |

Every hot edit changed the answer. Half the mixed and resize requests changed the selected output. Those 1,080 mixed requests alone reached 101.90 µs median and 199.3 µs p95. Matched mixed-file performance regressed slightly. Resize saved 14.20 µs at the median and 4.7 µs at p95. An [offline audit](cuts.csv) reconstructed the three partition boundaries for all sixteen edit states on each tree. They stayed constant within each tree, with a minimum 419-byte advantage over an adjacent cut. All 48 modeled states qualify for the fast path. The audit predicts this from file lengths. The timing runs did not count calls to the partitioner. Larger moves still trigger a full repartition.

A separate [scheduling control](control.csv) pinned both client and a one-worker service to logical CPU 8. The pooled median / p95 fell to 71.85 / 142.3 µs for hot edits, 83.70 / 159.4 µs for mixed edits and 82.60 / 171.3 µs for resizes. Expanded CPython hot edits reached 69.50 / 126.5 µs. The [control samples](colocated.csv) vary worker count and placement together. None of the automatic post-edit workloads cleared 100 µs at p95. A useful next measurement is the division of slow requests among wakeup, metadata, file read and result publication.
