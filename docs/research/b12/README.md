# B12 · Website workloads, literal tails and automatic edits

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · High performance

**SpiteGrep 0.11.0 had the lowest pooled median and p95 of the four current programs on the three website commands tested here.** The numbered compiler search uses a public source proxy. The other two inputs come from Blood's published generators. The watched in-process caller cleared 100 µs p95 across the three pooled edit workloads. The separate service missed that target.

[Reproduction](../../tools/lab/README.md#b12) · [Binary hashes](programs.csv) · [Decision](../../decisions/0012-phases.md) · [B11](../b11/README.md)

## Matching the website

The [Blood homepage](https://blood-lang.org/) maps the three displayed rows to [specific workload IDs](https://github.com/anomalyco/blood/blob/103c292fdff467dcdb331371a9d7494658125627/site/timings.ts#L112-L114). Its [pinned receipt](https://github.com/anomalyco/blood-benchmarks/blob/a093f1b164ce82a11b5e2d418816631dace3a19e/results/v0.0.17/cli-suite.json) used bgrep 0.1.9 and ripgrep 14.1.0 on an AMD EPYC 9554P Linux VM. The headline 2.37× compares 36.347 with 86.211 ms there. The Windows table below uses entirely local numbers.

| Website row | Command after executable name | Output | Measured runs per program |
|---|---|---|---:|
| 50 MB log, regex | `-j1 'svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}' log50m.txt` | Pipe | 40 |
| Source code, words | `-j1 -n 'pub fn' compiler` | Pipe, numbered | 48 |
| Whole folder, count | `-c NEEDLE_A tree` | NUL | 40 |

The log SHA-256 matches the receipt. Its 50,347,177 bytes yield 28,166 records and 2,835,982 output bytes. The [tree generator](https://github.com/anomalyco/blood/blob/103c292fdff467dcdb331371a9d7494658125627/apps/bdev/bench/cli/corpus.blood#L138-L163) creates 100 directories of 100 files each with 271 positive counts. The website's compiler tree is marked private in the receipt. The snapshot and its tag were unavailable from the public repository. The [first public release](https://github.com/anomalyco/blood/tree/2d107f137191b2c89b36998034017627a48fbf34/compiler) is a proxy for this one row.

| Compiler input | Files | Bytes | Matching records |
|---|---:|---:|---:|
| Receipt 0.0.17 | 2,016 | 68,272,324 | 10,000 |
| Public 0.0.19 | 2,113 | 79,887,877 | 10,814 |

Sorted numbered output SHA-256 was `b76de99b68bd1e83cb9fde1a740e1a8b5bb5d42ad81cc2b21d0aa463d4430966` upstream and `21dd80df893c821f7e88601aee776a6f165d8be3ee0b123a48636371b78425c2` on the proxy after normalizing path separators. The four local programs emitted the same 1,574,874 bytes of records after sorting. The local runner checks Windows paths in the actual output. Only the digest comparison normalizes separators.

## Fresh process results

[Raw launches](fresh.csv) · [Both passes and pooled distributions](process.csv) · [Runner](../../tools/lab/b12.md). Cells show **median / p95 in milliseconds**. Lower is faster.

| Workload | SpiteGrep B12 | bgrep 0.1.9 | ripgrep 14.1.0 | ripgrep 16.0.0 |
|---|---:|---:|---:|---:|
| Website log regex | **25.58 / 27.78** | 77.54 / 91.86 | 91.21 / 100.72 | 67.54 / 82.21 |
| Website source command, proxy | **60.87 / 70.41** | 74.32 / 79.57 | 185.74 / 199.56 | 93.08 / 103.03 |
| Website folder count | **28.87 / 42.46** | 39.34 / 44.29 | 69.40 / 78.42 | 43.54 / 57.24 |
| Literal count, 400 each | **14.22 / 23.13** | 15.12 / 24.26 | 52.15 / 61.72 | 28.47 / 38.25 |
| Regex to NUL, 40 each | **19.53 / 31.89** | 71.29 / 83.79 | 82.92 / 96.81 | 60.05 / 62.74 |
| Serial tree, 20 each | **167.66 / 187.09** | 227.83 / 252.85 | 264.26 / 293.03 | 206.21 / 227.84 |

The B12 website median ratios against bgrep are **3.03×**, **1.22×** and **1.36×** in displayed order. Against ripgrep 16 they are **2.64×**, **1.53×** and **1.51×**. The serial regex to NUL is the B11 control. Comparing that 19.53 ms directly with the website's piped time would omit output delivery.

All arms use cold processes and warm OS file data. Disable application caching with `BGREP_NO_CACHE=1`, remove `RIPGREP_CONFIG_PATH`, use the receipt's flags for the website rows and `--no-config` for the additional controls. Serial arms inherit only CPU 8. Default folder runs have unrestricted affinity and each tool selects its own workers. B12 can use 24 logical CPUs. This compares default wall time, with no equal CPU budget for the multithreaded case.

Time from before process creation until the child and any pipe transfer finish. Independently check stdout for every program before and after each series. Check every timed pipe response as well. Compare log bytes exactly and tree output as sorted records, preserving duplicates. Exclude three negative warmups per program per pass. Rotate the order within rounds and reverse on pass two. Include B11 except on the numbered case it cannot express. The Windows experiment uses a local Python launcher and packaged Windows rivals. It does not reproduce the Linux VM, locked bbench harness or hardware-counter verdict. Tail estimates from small samples are particularly noisy.

## Literal count

Use `-j1 -c ERROR` with NUL output. The count is 24,926. B12 avoids compiling a regex for short unambiguous ASCII literals and advances to the next LF after each selected line. B11 measured 14.521 ms in these same rounds. The lead over bgrep increased from **0.601 to 0.899 ms**, with B12 ahead in 315 of 400 matched rounds.

The [paired bootstrap](literal.csv) puts the median saving versus bgrep at 0.773–1.027 ms with a 95% interval. The pooled p95 saving was 1.132 ms, but the interval spans −2.012 to +5.271 ms. Pass one favored B12 by 4.371 ms at p95, while pass two favored bgrep by 0.226 ms. All process stalls remain in the data.

A [separate 1,200-pair replication](replicated.csv) measured 14.283 ms against 15.088 ms at the median. P95 was 27.398 ms against 27.636 ms. The p95 saving interval was −0.567 to +0.863 ms. The ordering flipped between its two passes too. **The median improvement replicated. The evidence for a reliable p95 advantage remains inconclusive.** [Raw pairs](replication.csv) · [Replication method](../../tools/lab/b12literal.md)

## Watched edits

[Service samples](edits.csv) · [Distributions](service.csv) · [Phase means](phases.csv) · [Fixture ledger](../b10/fixtures.csv)

Use the B10 trees of 725 CPython files, 3,196 CPython files and 6,228 Blood sources. The native launcher alternates precomputed file versions and sends an automatic full-line query with no path hint, explicit refresh, sleep or retry. Time from the final file close until the mapped reply becomes readable. Also time a complete copy into a reusable vector. Validate all bytes, counts and immediate repeats against the independent oracle. Exclude client startup, initial tree loading, writes, subsequent validation and rendering.

Three warm patterns fit the eight-query cache. Each arm and workload has 2,160 measured edits across both orders and three trees after twelve excluded warmups per invocation. B11 and B12 use four workers on logical CPUs 8, 10, 12 and 14 with the launcher unrestricted. In the colocated control both processes use CPU 8 and the service has one worker.

| Workload | B11 median / p95 µs | B12 median / p95 µs | B12 through copy p95 µs | Colocated median / p95 µs |
|---|---:|---:|---:|---:|
| One hot file | 87.80 / 182.8 | **68.90 / 155.9** | 169.7 | 53.40 / 104.2 |
| Four rotating files | 98.05 / 206.2 | **73.70 / 152.2** | 166.4 | 64.20 / 137.6 |
| Rotation with size changes | 95.75 / 196.8 | **76.85 / 176.3** | 193.1 | 63.15 / 134.2 |

Every hot edit changed the requested result. Half of mixed and resized requests changed it. The 1,080 changed-answer mixed requests measured 78.9 µs median and 158.4 µs p95 for B12. The production service missed 100 µs p95 for all three workloads. All 6,480 measured first requests on the uninstrumented four-worker B12 service completed within 1 ms. Its maximum was 807.5 µs. This observation gives no worst-case guarantee.

### Where the tail went

The [instrumented server](../../crates/cli/src/phase.md) uses separate QPC markers. This table compares arithmetic means for all 2,160 hot edits with the slowest 108 by total ready time. Rows are disjoint elapsed intervals and sum to the respective means within rounding. They are not percentiles.

| Interval | All hot µs | Slowest 5% µs |
|---|---:|---:|
| Client start to handler entry | 11.00 | 93.24 |
| Drain and rearm watch | 11.13 | 18.10 |
| Resolve changes and prepare path | 1.74 | 2.89 |
| Root-relative open | 10.12 | 18.52 |
| Initial metadata | 3.74 | 4.80 |
| Buffer sizing and file read | 13.80 | 20.51 |
| Verify metadata and close | 7.27 | 10.36 |
| Commit documents and find cached query | 1.37 | 1.98 |
| Search dirty documents | 6.53 | 9.13 |
| Update results and write shared bytes | 3.89 | 7.00 |
| Server housekeeping | 0.10 | 0.38 |
| Handler exit to ready client view | 10.82 | 54.03 |
| **Total** | **81.52** | **240.94** |

The two outside intervals averaged **147.28 µs**, or 61% of the slowest hot requests. They include request formatting, pipe operations, client and server scheduling, final publication and client parsing. A scheduler trace would be needed to allocate those intervals to individual causes. The scan alone averaged 9.13 µs in that group. The profile build reached 154.6 µs hot p95 and 182.1 µs mixed p95. A 6.83 ms mixed outlier is retained. Report the uninstrumented runs for competitiveness.

The root-relative open uses the existing watch handle and rejects reparse traversal. This removes the separate parent lookups while retaining the guarded handle and both metadata checks. The measured B11 to B12 delta includes all build changes. See [decision 0012](../../decisions/0012-phases.md).

### Same-process control

[Local caller](../../crates/cli/examples/local.md) · [Binary identity](local-program.csv) · [Raw edits](local.csv) · [Per-tree results](embedded.csv)

Replay the B12 edit sequence in the writer process through the same watched Rust session. Only the writer knows the file path. The search receives an automatic request and copies the complete result into a client vector before stopping the timer. The shared-memory service is absent here. Worker budget, affinity, thread wakeups, transport and cache locality can affect the difference.

| Workload | Four-worker median µs | p95 µs | p99 µs | Below 100 µs | One-worker p95 µs |
|---|---:|---:|---:|---:|---:|
| Hot | 43.30 | **60.4** | 101.5 | 2,136 / 2,160 | 90.5 |
| Mixed | 49.60 | **88.9** | 146.2 | 2,086 / 2,160 | 108.4 |
| Resize | 49.50 | **86.1** | 151.3 | 2,089 / 2,160 | 110.5 |

All three pooled four-worker p95s cleared 100 µs. Eight of the nine individual tree/workload groups cleared it. The 725-file CPython mixed case measured 103.1 µs. Expanded CPython measured 60.1, 81.0 and 88.0 µs. These results describe an in-process experiment with warmed queries and three controlled trees. They do not show that arbitrary cold searches or independent CLI clients can hit the same target.
