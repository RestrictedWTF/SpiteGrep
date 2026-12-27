# B32 · Reopening saved occurrences and watching edits

**B32 outcome.** The optional catalog now reopens saved occurrence tables and updates a live overlay through filesystem notifications. On warm files, opening through the first large reply was [9.25–10.71× faster](#opening-the-same-source-generation) than rebuilding. The [final adaptive client experiment](recency/README.md#rebuilt-confirmation) reached 80.7 µs pooled p99 warm and 106.5 µs after 250 ms idle. Only 8/9 warm and 3/9 parked workloads passed. The 100 µs target across all nine remains open. Adaptive staging is opt-in and streaming remains the default.

Intel Core i7-14650HX, Windows 10 Pro 19045, High performance, x86-64-v3 release. The process could use all 24 logical processors at normal priority. No priority changes, affinity restrictions, editor hints or scheduled keepalives. The overlap transport spends CPU time polling before parking. Its [mailbox](../../../crates/ipc/src/mailbox.rs) budgets 600 µs for the next request after a reply, 300 µs after a useful directory wake and 160 µs for the client waiting on the answer after staging. These are polling budgets, not bounds on elapsed time. This experiment uses the optional catalog. It leaves normal CLI search and SDK sessions independent.

[Storage decision](../../decisions/0032-postings.md) · [Reproduction](../../tools/lab/README.md#b32) · [User guide](../../../tools/catalog/README.md#save-the-occurrence-index) · [Analysis](../../tools/lab/b32.md)

**The saved generation avoids rebuilding the occurrence tables.** Reopen through first large reply was 9.1–10.7× faster in Rust on these warm files. The 16-files-per-page transport comparison with retained readers cleared 100 µs p99 in seven of nine embedded workloads and four of nine independent workloads. Both are registered-query results with all output bytes copied. The [file policy repeat](#file-sharing-and-atomic-saves) saw zero passing cases with retained readers and one with the default policy. [After 250 ms idle](#independent-replies-after-250-ms-idle), the independent host missed the p99 target in all nine. The [ordinary CLI](../b31/README.md#packaged-cli-against-bgrep-and-ripgrep) never uses these indexes implicitly.

## Opening the same source generation

Warm filesystem, new mappings on every observation. Median milliseconds over eight alternating pairs per tree. Start before opening the archive, end after materializing the first complete relative-path answer in Rust. The query is already compiled. Total medians need not equal sums of phase medians. See [all phases](restart.csv), [725 files](python/start.csv), [3,196 files](cpython/start.csv) and [6,228 files](blood/start.csv).

| Tree | Build tables | Validate saved tables | Total rebuilt | Total mapped | Speedup |
|---|---:|---:|---:|---:|---:|
| CPython 725 | 217.77 | 13.50 | 229.67 | 24.83 | 9.25× |
| CPython 3,196 | 549.31 | 31.52 | 580.83 | 63.60 | 9.13× |
| Blood 6,228 | 1,708.87 | 79.22 | 1,795.02 | 167.56 | 10.71× |

The source archive still takes 10.84, 31.81 and 86.25 ms respectively to open and validate in the mapped arm. The prebuilt sidecar replaces tokenization, sorting and rebuilding posting lists with checked borrows of the stored arrays. Creating that private file costs a separate one-time build. Reopening still touches the mapped data. Cold storage could be slower.

| Tree | Source archive MB | Extra disk MB | Rebuilt heap MB | Mapped heap MB |
|---|---:|---:|---:|---:|
| CPython 725 | 33.60 | 30.32 | 30.44 | 0.119 |
| CPython 3,196 | 96.78 | 68.99 | 69.23 | 0.244 |
| Blood 6,228 | 267.88 | 175.40 | 175.90 | 0.506 |

Decimal MB of index vector capacities after that first query. Excludes mapped pages, temporary allocations, private output, allocator bookkeeping, file handles and watcher state. These are not peak or resident memory figures.

## Changing queries on a mapped snapshot

Each [B31](../b31/README.md) query digest, measurement slot, hit count and output length matched. Every full reply also passed the independent byte check. No answer cache. Each tree has 1,024 changing patterns covering equal numbers of identifiers, fragments, misses and pairs. Most answers are small. The fixed-pair trial compiles once and measures 256 calls. All times below are µs. See [summary](mapped/summary.csv), [CPython](mapped/cpython/times.csv) and [Blood](mapped/blood/times.csv).

| Tree | Changing lines median / p95 / p99 | Changing count p99 | Fixed pair bytes | Fixed lines median / p99 |
|---|---:|---:|---:|---:|
| CPython 3,196 | 5.9 / 23.7 / 53.3 | 49.0 | 412,134 | 123.65 / 217.4 |
| Blood 6,228 | 8.35 / 39.5 / 71.5 | 55.0 | 487,046 | 89.05 / 255.7 |

The changing mix had 4 and 7 full replies at or above 100 µs. Its p99 does not predict performance on consistently large results.

## Edit replay

Use [the B21 order](../b21/burst/edits.csv), four real files per tree, three patterns and two seeds. Start the timer immediately after file close. Include polling, reading changed files, updating the requested pattern and copying every byte to an empty vector with reused capacity. Any idle pause precedes the save. Compare each answer with the corresponding B10 byte oracle outside timing. Reject any embedded trial with an unchanged revision or a full tree rescan. Include twelve warmups per seed and case in raw CSVs only. Use nearest-rank percentiles. A miss means at least 100 µs.

The catalog sends relative paths. B21 sent longer names. The catalog polls in response to a query and runs inside the process performing the saves in the embedded measurements. B21 used an independent eager service. Results here measure different amounts of work.

The first eight-pass trial (`reuse1` through `reuse8`) checked the previous and archived contents separately. It cleared eight of nine workload p99s. CPython mixed reached 106.0 µs with 21 misses in 1,920 saves. The next eight (`delta1` through `delta8`) computed changed intervals once and compared only those spans when the layouts agreed. All nine case p99s cleared 100 µs. Timings vary across runs, so this difference cannot be credited solely to the comparison change. The largest query by itself still missed after CPython and Blood resizes at 115.2 and 117.9 µs p99. See [all cases and individual patterns](edits.csv).

## Repeating the edit measurement

The confirmation series includes the optional copy policy and pipe benchmark in the build, with ordinary copies and no diagnostic instrumentation selected. Replay eight times, reversing tree order in even passes. Each case includes 1,920 measured operations, 640 per pattern. The idle series uses the earlier delta binary with the same algorithm and a real 250 ms sleep before each save, 240 observations per case. Each idle p99 is the third slowest observation. The loss of latency after idle already appears in the refresh phase. The timer boundaries do not identify the underlying scheduler or filesystem cause.

| Tree | Edit | Delta p99 | Confirmation median / p95 / p99 | Confirmation misses | Idle refresh p99 | Idle full p99 | Idle misses |
|---|---|---:|---:|---:|---:|---:|---:|
| CPython 725 | Hot | 66.8 | 25.8 / 38.4 / 95.1 | 17 | 103.3 | 178.3 | 32 |
| CPython 725 | Mixed | 72.2 | 24.8 / 46.7 / 91.6 | 18 | 117.0 | 165.3 | 34 |
| CPython 725 | Resize | 78.4 | 25.3 / 46.8 / 98.8 | 18 | 223.9 | 255.0 | 59 |
| CPython 3,196 | Hot | 68.5 | 26.6 / 36.7 / 77.8 | 14 | 104.0 | 177.9 | 24 |
| CPython 3,196 | Mixed | 78.8 | 25.2 / 46.0 / 58.3 | 9 | 131.2 | 188.7 | 46 |
| CPython 3,196 | Resize | 80.6 | 25.9 / 48.3 / 60.7 | 9 | 139.2 | 222.2 | 43 |
| Blood 6,228 | Hot | 62.4 | 19.8 / 30.9 / 53.7 | 10 | 108.5 | 196.6 | 18 |
| Blood 6,228 | Mixed | 62.9 | 20.8 / 42.3 / 74.0 | 13 | 151.7 | 183.5 | 31 |
| Blood 6,228 | Resize | 88.9 | 21.15 / 43.0 / 60.3 | 11 | 130.8 | 170.6 | 29 |

All nine warm workload p99s cleared 100 µs in both eight-pass runs. The total misses were 103 and 119 in 17,280 saves each. Looking at individual queries within each case, 25/27 passed the first time and 21/27 in confirmation. The worst individual confirmation p99 was 157.4 µs for the largest query on the 725-file resize case. After idle 316 of 2,160 replies took at least 100 µs, with no passing workloads. **This does not establish a sustained 100 µs p99 after idle.**

## Independent startup

Use all six launch orders and a new process for each observation. Time through the ready line and then through receipt of the first complete pair answer. Check the payload against a Python byte search. No query registration. Median launch through first reply in ms. [Raw calls](open.csv) · [Phases](host.csv)

| Tree | Rebuild on startup | Map saved generation | Map and watch current files |
|---|---:|---:|---:|
| CPython 3,196 | 568.45 | 70.12 | 176.30 |
| Blood 6,228 | 1,747.22 | 169.34 | 431.34 |

The watched host reconciles all current file bytes before ready. That work catches changes made while the process was offline, including writes that preserve size and timestamps. It does not reconstruct the original occurrence index.

## After idle by phase

A separate diagnostic build repeated 36 operations per seed per workload after 250 ms idle. Each copy policy produced 648 measured transactions. Use these runs for diagnosis. At just 72 observations per cell, nearest-rank p99 is the maximum. [Raw phases by case](phases.csv) · [Timing definitions](../../tools/lab/b32.md)

Median / p95 in µs across the nine cases. Each column uses its own observations. The transfer row is contained in the file load, and the save precedes the measured transaction.

| Phase | Ordinary copy | Streaming copy |
|---|---:|---:|
| Save including close | 201.70 / 315.8 | 206.05 / 337.5 |
| Drain notifications and refill | 15.20 / 22.8 | 15.20 / 22.9 |
| Load current file | 21.45 / 40.4 | 21.70 / 40.1 |
| Of which read loop | 15.10 / 29.7 | 15.30 / 29.2 |
| Resolve paths, compare and mark changes | 14.40 / 26.8 | 14.60 / 26.0 |
| Update requested result | 3.00 / 8.1 | 3.00 / 8.3 |
| Copy to private vector | 12.90 / 60.1 | 11.10 / 32.0 |
| Full transaction after close | 69.10 / 143.8 | 68.20 / 128.6 |

For the largest query alone, copy p95 fell from 78.7 to 58.5 µs. Total misses across all queries were 85 and 71. Retain ordinary copying by default because the burst and idle paths have different tradeoffs. Call `stream_copies(true)` to try streaming in Rust.

On this host the observed CPU topology placed logical processors 0–15 on performance cores and 16–23 on efficiency cores. The final processor sample in 86 ordinary-copy trials was on an efficiency core. Those trials contributed 53 of 85 misses. With streaming, 84 such observations contributed 43 of 71 misses. These are associations. Endpoint samples cannot tell how long an operation ran on a given core or whether it was descheduled. The benchmark neither selected nor excluded any processor.

## Independent full copies

The pipe control sends the entire relative-path answer from a watched process. Mailbox clients register results implicitly and receive ordered file replacements. Include the request, all result delivery and completion of a separate vector with recycled capacity. The client never counts bytes left over in that vector from an earlier request. Every final answer passed the B10 byte comparison. Each shared-memory arm retains query results on both sides. Raw transfer sizes omit mailbox control traffic.

Run all six permutations of the three mailbox modes. Insert the embedded retained arm at a rotating position and reverse tree order each pass. The final series uses 1,440 observations per workload and arm. The earlier pipe control has 240. Times are p99 in µs. See [edit samples and quantiles](edits.csv), [byte totals](traffic.csv) and [the driver](../../tools/catalog/examples/edits.md).

| Tree | Edit | Pipe | Burst | Adaptive | Overlap | Embedded |
|---|---|---:|---:|---:|---:|---:|
| CPython 725 | Hot | 320.5 | 158.6 | 120.1 | 86.1 | 74.5 |
| CPython 725 | Mixed | 284.8 | 141.1 | 105.7 | 84.3 | 82.2 |
| CPython 725 | Resize | 317.6 | 146.3 | 112.2 | 84.2 | 95.5 |
| CPython 3,196 | Hot | 292.7 | 140.5 | 153.6 | 89.6 | 106.7 |
| CPython 3,196 | Mixed | 308.4 | 156.1 | 138.0 | 103.1 | 103.8 |
| CPython 3,196 | Resize | 295.6 | 139.1 | 166.1 | 121.6 | 65.6 |
| Blood 6,228 | Hot | 310.0 | 138.4 | 108.7 | 115.3 | 34.2 |
| Blood 6,228 | Mixed | 262.0 | 146.3 | 103.7 | 126.6 | 64.8 |
| Blood 6,228 | Resize | 257.1 | 161.1 | 75.9 | 119.8 | 90.9 |

Burst parks after replying and can stage a client copy during the next request. Adaptive gives the next request a 600 µs polling window without staging. Overlap combines the window with staging. The window costs CPU time in bursts and ends on idle. This choice uses normal scheduling. The final overlap series cleared 4/9 cases with 142 misses in 12,960 calls. Its workload medians spanned 22.1–28.45 µs. Embedded cleared 7/9 here, despite clearing 9/9 twice in earlier runs. There is insufficient margin to promise the target.

In the earlier `matrix` trials, 1,024 file ranks shared a client page. In `pages` we spaced ranks to put just 16 files on a page and skipped replacements proven equal to the initial result before and after the edit. Of 2,100,766,778 bytes staged in the earlier overlap run, 578,168,139 survived (27.5%). The final run kept 1,480,396,160 of 2,096,459,247 staged bytes (70.6%). Total payload fell from 23,819,412 to 15,400,680 bytes for 2,190,607,128 final output bytes. Overlap misses fell from 315 to 142 across separate runs. The two changes and scheduling differences are confounded.

### Other controls

Direct uncached, precompiled lookups with ordinary file reopening took 471.1–1,858.1 µs p99 after edits. They include large output and patterns that require general search. With three registrations and the same reopen policy, p99 ranged from 68.6 to 230.7 µs. With retained handles and streaming copies it ranged from 38.2 to 193.0 µs. These one-pass controls use 240 observations per case. The pipe control was rerun after fixing a CSV recording error on the last sample of each block. The discarded recording captured the subsequent fixture reset's output length.

## Independent replies after 250 ms idle

The final catalog host and client used overlap, shared readers and the 16-file page layout. Before each save the driver slept 250 ms and verified the server advertised a parked wait. No changed path or editor hint went to the server. Directory notifications can start work during the save. Timing begins when the file closes and ends when the caller owns the complete result. Each row has 240 requests with 80 per pattern. Times in µs. [725 files](idleservice/python-overlap.csv) · [3,196 files](idleservice/cpython-overlap.csv) · [6,228 files](idleservice/blood-overlap.csv)

| Tree | Edit | Median | p95 | p99 | Misses |
|---|---|---:|---:|---:|---:|
| CPython 725 | Hot | 60.45 | 122.6 | 169.7 | 36 |
| CPython 725 | Mixed | 58.95 | 143.4 | 170.0 | 31 |
| CPython 725 | Resize | 64.10 | 139.7 | 186.7 | 38 |
| CPython 3,196 | Hot | 63.95 | 127.4 | 162.0 | 44 |
| CPython 3,196 | Mixed | 65.25 | 128.3 | 162.3 | 26 |
| CPython 3,196 | Resize | 63.50 | 134.1 | 266.5 | 32 |
| Blood 6,228 | Hot | 57.95 | 125.1 | 179.1 | 20 |
| Blood 6,228 | Mixed | 64.45 | 128.1 | 164.4 | 34 |
| Blood 6,228 | Resize | 63.85 | 125.7 | 155.5 | 29 |

**None of the nine independent workloads reached 100 µs p99 after idle.** Overall, 290 of 2,160 transactions took at least 100 µs. A passing warm median does not guarantee fast completion after the service parks. The independent timer includes wake and client delivery. The embedded phase data cannot isolate those costs in a different process.

[Program and fixture hashes](identity.csv) record the final catalog, the pages and idleservice driver, the subsequent policy driver, the earlier embedded idle driver, the phase driver and the immutable archive pairs. The directory inputs, binaries and mappings stay outside Git. The historical exploratory data and final trials use the same workload order. Each order is a replay, so individual timings should not be treated as independent random queries.

## File sharing and atomic saves

The extracted catalog host handled Python os.replace with the default read policy. In retain mode a reader left open after a search prevented replacing the file with Windows error 5. Explicit resync released the reader and the replacement succeeded. Rust's rename replacement also passed the live tests, including the retained configuration. Different Windows save APIs can behave differently. **Use the default policy when a writer saves by replacement.** The watcher's incremental replacement logic applies after a successful save.

The follow-up `policy1` through `policy6` replay compared an independent overlap client with the default reopening policy (strict) and with retained readers (overlap). Alternate the order each pass. The same in-place saves as before ran 1,440 times per case. Reopening gave workload medians of 33.3–39.3 µs and p99 of 96.4–158.5 µs, with 319 misses in 12,960 saves. Retention gave medians of 23.7–29.0 µs and p99 of 105.3–131.4 µs, with 213 misses. The default cleared one case, retention zero. The additional series underlines the variation between runs. It also illustrates why lower medians do not establish a sustainable p99.

## Follow-up on service dispatch

The [paired dispatch study](dispatch/README.md) adds timestamps shared by both processes and compares two ways to collect directory notifications during an active wait. Direct polling brought pooled warm p99 to 88.6 µs. Six of nine individual cases cleared the target.

The [parked watcher follow-up](wake/README.md) compares the direct poll service with alternative wake and refill strategies. It also records a stale reply from a discarded prototype and the new same-length regression check.

The [changed-line follow-up](lines/README.md) uses SIMD to locate differences before selecting line ranges. In the warm release comparison it cleared eight of nine cases. Blood resize missed the target. The report also separates instrumented read notification experiments from the release implementation.

The [cached read experiment](prepare/README.md) compared four preparations with the earlier read signal. Querying metadata early reduced median post-close file work, while the save-through-reply p99 rose from 453.6 to 513.7 µs. These switches remain research-only.

The [movable private copy](window/README.md#regular-release) passed 9/9 warm workloads in the pilot and the regular release. With the release build, 23/27 groups passed when further split by pattern. The instrumented post-idle comparison with experimental read signals passed 0/9 for both copy policies.

In the [longer 250 ms idle trial](window/README.md#regular-release-after-250-ms-idle) the same release binaries measured 164.7 µs p99 with fixed output and 162.2 µs with movable output. Both passed 0/9. Even the smallest pattern, with no staging, exceeded 160 µs p99 in both runs.

[Early reads on CPython](early/README.md) matched all 374 shadow candidates against full saved bytes. Reusing candidates reduced median file work after dispatch from 29.0 to 1.7 µs, but increased post-close p99 from 116.6 to 163.3 µs. Synchronous speculative reads remain excluded from the shipping host.

The [optional read signal](notify/README.md#regular-release-after-250-ms-idle) cut misses from 244 to 75 in 2,160 post-idle saves per arm with full client copies. It passed 9/9 workloads at p95 and 0/9 at p99. Warm p99 increased from 91.4 to 100.8 µs in the paired burst run. This option requires a compatible writer on local fixed NTFS storage.

A [second release pair with both clocks](clocks/README.md#after-250-ms-idle) used the identical host and a client timing the save as well. Signals cut post-close misses from 257 to 81 but cleared 8/9 at p95 and 0/9 at p99. Pooled p99 from save start was 440.9 µs with directory events and 438.2 µs with signals.

An [independent speculative reader](reader/README.md) returned a usable shadow candidate for 12 of 216 CPython requests. Ordinary post-close p99 rose from 122.1 to 291.5 µs. In a separate [three-tree pilot](reader/README.md#three-tree-follow-up), touching metadata on the saved archive before dispatch lowered pooled p99 from 135.0 to 101.7 µs. Five workloads passed. Both designs remain experiments.

The [reader position cache](rank/README.md) eliminates repeated binary searches of filenames. The same client tested two different hosts. The parked p99 moved from 116.0 to 114.4 µs and warm p99 went from 84.8 to 87.6 µs. Two individual parked workloads passed in both arms.

In the [longer archive metadata comparison](reader/README.md#regular-release), the parked p99 fell from 118.4 to 110.3 µs and misses fell from 46 to 30 in 2,160 requests. Warm p99 increased from 98.0 to 104.8 µs. The metadata query stays in the research patch. This experiment used the earlier reader implementation.

The [wake-only probe](gate/README.md) pairs the position cache with optional archive preparation. After 250 ms idle pooled post-close p99 moved from 120.8 to 113.7 µs. The control passed 2/9 individual p99s and the probe passed 1/9. Across both warm run orders the control cleared 9/9 and the probe cleared 7/9.

The [request handoff trace](handoff/README.md) found a 10.1 to 2.8 µs reduction in median first live metadata checks. Of 95 long warm handoffs, 94 entered on the same logical processor. An [independent watcher race](handoff/README.md#two-independent-hosts) regressed parked first-copy p99 from 96.3 to 155.9 µs in a short comparison.

[Reusing the request buffer](frame/README.md) reduced post-idle pre-submission p99 from 5.1 to 2.8 µs. The [rebuilt release](frame/README.md#rebuilt-release) recorded 81.6 µs pooled p99 warm and 114.1 µs after idle. All nine warm and two parked workloads cleared 100 µs at p99. Including the write, the parked p99 was 439.0 µs.

[Skipping repeated filenames](duplicate/README.md) reduced final drain p99 after idle from 4.9 to 0.9 µs in the trace. In regular release the parked median fell from 42.95 to 40.15 µs. Pooled parked p99 increased from 102.9 to 115.3 µs. The changed build passed nine warm and three parked workload p99s.

The [thread profiling study](cycles/README.md) split staging, reply observation and applying changes. In the second parked pass no client entered the answer event wait. In 28 of 32 misses neither the client search nor the service handler had a recorded context switch. The earlier handoff remains a separate interval. These diagnostic runs include counter overhead.

The [write prefetch trial](intent/README.md) reached 107 of the 108 largest parked edits. Their median paired transfer took 0.7 µs longer. The unchanged read hints remain in the service.

[Separating the two prefetch inputs](buffers/README.md) cut the largest file group's parked misses from 29 without hints to two with both. In a separate release comparison, [reversing page order](buffers/README.md#release-check) lowered pooled parked p99 from 108.4 to 100.2 µs and raised warm p99 from 87.0 to 107.2 µs. Keep forward order.

[Reversing page order on wake alone](wakerev/README.md) left both hosts at 9/9 warm and 4/9 after 250 ms idle. The control's post-close p99 was 61.5 µs warm and 107.6 µs parked. The candidate reached 65.2 and 104.2 µs with more misses. Keep forward order. The [deadline analysis](wakerev/README.md#where-the-deadline-passed) separates concurrent client staging from response preparation.

[Cached staging](stores/README.md) reduced pooled warm p99 from 61.2 to 57.7 µs. On the largest query after idle, misses increased from 8 to 19 out of 720 replies. Keep streaming as the default while testing whether recent output reuse explains the crossover.
