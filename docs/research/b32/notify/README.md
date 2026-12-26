# B32 · Waking from retained-file read signals

[Service API](../../../tools/catalog/src/live.md#optional-read-signals) · [Windows implementation](../../../crates/watch/src/signal.md) · [Decision](../../../decisions/0032-postings.md#optional-read-signals) · [Reproduction](../../../tools/lab/README.md#b32-read-signals)

## What changes

The signal option adds Windows read oplocks on separate asynchronous handles for up to eight recently changed files. They can wake the same listener that processes directory notifications. The host still checks the directory queue and reads the file in full on the request thread after the client submits its query. It does not use the [speculative file reads](../early/README.md). The signal mode is opt-in, requires a local fixed NTFS volume and retains readers. Use default file reopening for writers that replace files or need exclusive access.

The directory control uses the window arm. Both arms have the movable private copy, retained readers, registered queries, full first-answer byte and count checks, automatic filesystem notifications and the same bounded overlap transport. The measurement starts after file close and ends after the client owns every byte. The timer excludes the write itself. Neither release arm measures the effect on save time. See [the separate instrumented comparison](#profiling-the-save-and-reply-together) for the longer clock. Earlier prototype results that [included the save](../lines/README.md#parked-service-diagnostics) used different binaries.

The independent processes run on the i7-14650HX, Windows 10, with default scheduling, 24 eligible logical CPUs, no CPU placement settings, priority changes, editor hints or periodic keepalive. The six warm passes alternate first position by pass and tree and cover all permutations. Each warm workload has 1,440 measured saves per mode. The release binaries have timing instrumentation disabled. All time columns below are µs.

## Delaying registration during bursts

An initial version waited 120 µs before attempting to arm the read signals. The selected version waits 480 µs during the existing 600 µs polling period after a reply. The server checks for pending notifications and client interruption. The later setting leaves the warm path less likely to issue a request while another save is about to arrive.

In a separate instrumented sample of 813 host requests per tree, covering startup, warmups, measured requests and resets, the [120 µs mode](trace120/) recorded 28 rows with a positive armed count and 75 rows with at least one completion. The [480 µs sample](trace480/) recorded zero of either across the same 2,439 host requests. One registration pass can arm multiple files. This is evidence of reduced activity in a particular warm run. Scheduling delays can still leave time to arm between edits.

| Release trial | Median / p95 / p99 | Misses / 12,960 | Passing workloads |
|---|---:|---:|---:|
| Earlier directory control | 19.2 / 33.3 / 86.3 | 101 | 8/9 |
| Signal at 120 µs | 19.4 / 37.3 / 106.4 | 156 | 3/9 |
| Later directory control | 19.0 / 34.0 / 91.4 | 103 | 6/9 |
| Signal at 480 µs | 18.9 / 35.0 / 100.8 | 133 | 5/9 |

See [120 µs cases](earlier/edits.csv), [pooled times](earlier/summary.csv), [binary identities](earlier/programs.csv), [timing change](earlier.diff), [480 µs cases](warm/edits.csv), [pooled times](warm/summary.csv) and [binary identities](warm/programs.csv). The control moved between runs as well. Neither warm signal trial established an improvement over its paired control. The earlier [nine-workload pass](../window/README.md#regular-release) was a separate experiment. The default mode remains unchanged.

## Regular release after 250 ms idle

**All nine workloads cleared 100 µs at p95 with signals. None cleared it at p99.** Directory notifications alone passed zero workloads at either percentile. Pooled median rose from 50.3 to 52.6 µs, p95 fell from 120.9 to 94.0 µs and p99 fell from 154.8 to 126.3 µs. Saves taking at least 100 µs after close fell from 244 to 75 out of 2,160 per mode, a 69% reduction. The slowest observed reply was still 755.3 µs.

Each row covers 240 measured file saves per mode, 80 per registered expression. Each client checked that the service was parked before writing. The driver checked every first answer against the expected full bytes and hit count. The two arms matched on inputs, edit state, query, hits, answer length and payload size. This is one pair per tree, with directory first on CPython 725 and Blood, and signal first on CPython 3,196. The same release binaries ran the 480 µs warm trial. Percentiles use nearest rank. Two misses per row would still pass p99. Every signal row had at least six.

| Tree | Edit | Directory p99 | Signal median | Signal p95 | Signal p99 | Directory misses | Signal misses |
|---|---|---:|---:|---:|---:|---:|---:|
| CPython 725 | hot | 153.4 | 55.7 | 92.3 | 132.9 | 37 | 11 |
| CPython 725 | mixed | 145.9 | 53.9 | 95.1 | 120.2 | 21 | 8 |
| CPython 725 | resize | 137.4 | 52.2 | 86.3 | 108.1 | 26 | 6 |
| CPython 3,196 | hot | 173.3 | 57.25 | 96.0 | 144.5 | 38 | 9 |
| CPython 3,196 | mixed | 146.6 | 53.85 | 91.7 | 135.3 | 29 | 8 |
| CPython 3,196 | resize | 152.7 | 54.3 | 94.3 | 114.9 | 32 | 10 |
| Blood 6,228 | hot | 146.8 | 46.6 | 90.0 | 126.3 | 20 | 7 |
| Blood 6,228 | mixed | 150.8 | 49.8 | 94.0 | 124.5 | 22 | 10 |
| Blood 6,228 | resize | 157.0 | 50.55 | 91.7 | 124.9 | 19 | 6 |

Splitting the signal arm by query as well as workload gives 24/27 at p95 and 2/27 at p99. With only 80 samples per such group its p99 is the maximum. Pooled across workloads the largest query contributed 36 of the 75 misses. Even the smallest query had 19 misses and a 125.0 µs p99. The smallest query stages zero bytes, so reducing staging alone would leave these misses.

[Per-workload results](idle/edits.csv) · [Pooled results](idle/summary.csv) · [Bytes transferred](idle/traffic.csv) · [Raw trials](idle/idle1/) · [Binary identities](idle/programs.csv)

## Profiling the save and reply together

**The shorter wait after close did not produce a consistent improvement from the start of the save.** A separate instrumented comparison reverses the order of each pair from the regular idle trial. Each mode has 648 measured requests across all nine workloads. There are 36 measured saves after 12 warmups per seed and workload. The pooled p99 is the seventh slowest. Each tree's p99 is its third slowest. Keep these samples separate from the release results.

| Clock or stage | Directory median / p95 / p99 | Signal median / p95 / p99 |
|---|---:|---:|
| Start of save to full answer | 277.4 / 395.8 / 427.8 | 273.7 / 384.0 / 443.0 |
| Save alone | 212.35 / 323.3 / 359.5 | 213.35 / 306.3 / 349.9 |
| Close to full answer | 50.1 / 123.6 / 163.6 | 52.75 / 97.3 / 131.4 |
| Dispatch after close | 4.9 / 36.6 / 77.1 | 4.5 / 11.0 / 33.1 |
| File read including checks | 25.7 / 52.4 / 72.2 | 28.2 / 50.7 / 72.0 |
| Transfer within the file read | 16.5 / 37.0 / 55.8 | 16.1 / 35.2 / 53.5 |
| Comparison and remaining refresh | 7.0 / 24.2 / 33.8 | 6.2 / 15.6 / 28.8 |

The save-through-reply p99 fell from 449.0 to 438.9 on CPython 3,196. It rose from 424.1 to 497.5 on CPython 725 and from 420.6 to 434.4 on Blood. A percentile of total latency can reflect different observations from the percentiles of the two parts. The data do not establish a causal slowdown in the writer.

[Early collection](phases/coverage.csv) rose from 472 to 615 out of 648. Conditional median lead over file close rose from 38.05 to 104.6 µs. All 648 signal requests recorded a break. Either event source could produce the first useful callback. The service still missed the post-close target on 14 early and 11 other requests. Efficiency-core entries accounted for 73 of 81 control misses and 13 of 25 signal misses. Processor placement varied naturally.

For those 25 signal misses, median time in file work was 48.7 µs, with 35.2 µs in the transfer. Median comparison took 20.4 µs and median delivery took 7.2 µs. In a [counterfactual replay](phases/sensitivity.csv), subtracting all dispatch time would still leave 11 misses and 108.3 µs p99. Halving file work alone would leave nine misses and 104.1 µs p99. Halving file work and comparison together would leave five misses and 92.7 µs pooled p99. These are arithmetic scenarios on the same recorded requests. A real implementation would have to establish every workload separately.

[Stage distributions](phases/stages.csv) · [Individual workloads](phases/latency.csv) · [CPU groups](phases/groups.csv) · [Miss breakdown](phases/segments.csv) · [Directory timelines](phases/idlewindowtrace/) · [Signal timelines](phases/idlesignaltrace/) · [Programs](phases/programs.csv)
