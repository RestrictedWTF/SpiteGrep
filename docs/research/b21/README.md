# B21 · Sampled kernel stacks and independent result copies

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · High performance · x86-64-v3 native release

**No case cleared the 100 µs p99 target.** The fixed-budget overlap path reached 117.0–216.3 µs for private pages and 127.6–236.4 µs for a separate full vector. The number of full results at or above 100 µs dropped from 408 to 249. The pooled full p99 rose from 153.4 to 167.1 µs. The client performed additional writes when result positions shifted.

[Decision](../../decisions/0021-stage.md) · [Rust API](../../crates/ipc/src/lines.md#b21--overlap-the-independent-copy-with-the-service) · [Method](../../tools/lab/b21.md) · [Reproduction](../../tools/lab/README.md#b21) · [Timings](burst/edits.csv) · [Per-query results](burst/cells.csv) · [Traffic](traffic.csv) · [Binaries](burst/programs.csv)

## Nine workloads after 250 ms idle

The launcher and independent service ran with all 24 logical CPUs eligible, normal process priority and no requested affinity, ideal processor or thread boost. The service used one worker, an eager directory watcher and three warm queries. Each measured operation began with a real save after an observed wait state. The minimum pause was 250.0229 ms. There were no editor hints or repeat searches. Each case has 240 first requests, split between orders 1901 and 1902. Nearest-rank p99 is the third slowest time per case. All 2,160 private answers and independent vectors passed the byte and count checks. No tracing was active.

Both timers start at file close. Pages ends when all changed blocks have been applied to the private answer. Full ends when the separate vector holds every byte. In B20 the client prefetched while waiting and copied after readiness. In B21 the client can copy while waiting and must rewrite any invalid positions after applying the reply. The full timer includes both stages. Each request starts with an empty vector using recycled capacity. No bytes from a previous vector count toward completion.

All time columns are µs. A crossing is a result that took less than 100 µs to reach pages and at least 100 µs through full completion. Miss counts include equality.

| Tree | Edit | Pages p95 | Pages p99 | Full p95 | B20 full p99 | B21 full p99 | B20 crossings | B21 crossings | B20 full misses | B21 full misses |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| CPython 725 | Hot | 97.3 | 117.0 | 101.4 | 148.8 | 127.6 | 14 | 1 | 29 | 13 |
| CPython 725 | Mixed | 124.0 | 169.9 | 126.9 | 153.4 | 170.3 | 20 | 5 | 29 | 31 |
| CPython 725 | Resize | 142.8 | 184.3 | 143.5 | 157.0 | 184.8 | 38 | 5 | 56 | 38 |
| CPython 3,196 | Hot | 100.6 | 154.1 | 106.7 | 164.1 | 154.6 | 61 | 9 | 69 | 22 |
| CPython 3,196 | Mixed | 118.6 | 216.3 | 129.1 | 160.3 | 236.4 | 63 | 3 | 72 | 36 |
| CPython 3,196 | Resize | 109.4 | 155.1 | 110.9 | 153.0 | 157.2 | 62 | 8 | 79 | 27 |
| Blood 6,228 | Hot | 115.3 | 141.9 | 117.7 | 152.8 | 159.3 | 9 | 6 | 17 | 27 |
| Blood 6,228 | Mixed | 102.1 | 188.4 | 108.7 | 125.8 | 188.7 | 17 | 10 | 25 | 25 |
| Blood 6,228 | Resize | 104.8 | 165.7 | 114.4 | 151.7 | 166.3 | 19 | 11 | 32 | 30 |

![Late results by stage for the two campaigns](misses.svg)

Only the two CPython hot cases improved full p99. One case passed page p95. No case passed full p95. The largest query alone had full p99 between 129.4 and 549.9 µs across cases. There are 80 measurements per query per case, making p99 the maximum in these subsets.

## What changed the miss count

| Pooled across 2,160 saves | B20 | B21 |
| --- | ---: | ---: |
| Page p50 / p95 / p99 (µs) | 62.0 / 99.0 / 142.8 | 55.2 / 114.4 / 159.2 |
| Full p50 / p95 / p99 (µs) | 71.8 / 123.5 / 153.4 | 61.0 / 121.1 / 167.1 |
| Already late at page readiness | 105 | 191 |
| Crossings after page readiness | 303 | 58 |
| Full misses | 408 | 249 |
| Save-inclusive full p99 (µs) | 534.9 | 482.3 |

The largest query accounted for 57 of the 58 B21 crossings, down from 282 in B20. The middle query had zero and the smallest had one. Orders 1901 and 1902 had 25 and 33 crossings. The time remaining after readiness dropped from 44.3 to 19.5 µs at pooled p95. The difference between the two timers omits the work moved earlier in B21.

The nine-case comparison uses [B20's archived launch](../b20/README.md) and the fixed-overlap build from `4233a4d`. Both schedules and every payload size match. The launcher changed to use the new API. Scheduling also varied. B20 began 1,405 saves on an efficiency core and B21 began 471 there. B21 observed an efficiency core at page readiness for 354 requests. Those accounted for 34 crossings, compared with 24 in the other 1,806. The CPU at readiness and at vector completion differed in 15 observations. Neither endpoint measures continuous residency. The historical difference cannot be attributed solely to the code.

## Vector traffic

The client stops staging when the service responds, never exceeds the existing allocation or 512 KiB, and skips answers smaller than 4 KiB. It reuses a staged byte only when the reply leaves the page unchanged at the same absolute offset. Changed bytes invalidate the whole page's staged position. A change in length can displace even untouched pages. The watcher also skips repeat warming when a new notification adds no pending path.

| Fixed overlap | Result bytes retained from the current request's first pass | Extra vector writes relative to final size |
| --- | ---: | ---: |
| CPython 725 | 79.93% | 17.05% |
| CPython 3,196 | 76.97% | 19.23% |
| Blood 6,228 | 35.25% | 61.25% |
| All | 69.86% | 26.70% |

Across 442,910,340 final bytes, staging wrote 427,679,322 bytes. Of those, 309,415,556 survived and 118,263,766 were discarded. Final assembly wrote 133,494,784 more bytes. This totals 561,174,106 explicit vector bytes against 442,910,340 for an ordered copy. Staging eliminated some repeat prefetch and final-copy work while increasing total vector writes. These are logical byte counts. They exclude allocator movement, updating the private answer and hardware cache effects.

## Same-binary copy control

Both trees used resizing edits after 250 ms idle, the same [service and control launcher](programs.csv), 60 observations per seed and six jobs in mirrored order. Each row contains 120 saves. Its p99 is the second slowest observation. The [control launcher](../../tools/lab/b21.md) includes the optional per-query budget and an explicit remaining-capacity check before streaming stores. The service binary is identical to the matrix service.

| Tree | Copy | Pages p99 (µs) | Full p95 (µs) | Full p99 (µs) | Full misses | Crossings | Discarded writes / result size |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CPython 3,196 | Ordered | 187.6 | 135.6 | 203.7 | 20 | 7 | 0% |
| CPython 3,196 | Fixed overlap | 160.1 | 110.1 | 166.3 | 12 | 1 | 16.07% |
| CPython 3,196 | Adaptive overlap | 159.6 | 134.0 | 171.6 | 19 | 1 | 1.79% |
| Blood 6,228 | Ordered | 118.4 | 118.9 | 136.9 | 14 | 5 | 0% |
| Blood 6,228 | Fixed overlap | 129.8 | 121.2 | 137.3 | 17 | 8 | 66.48% |
| Blood 6,228 | Adaptive overlap | 121.4 | 121.1 | 157.7 | 19 | 9 | 2.75% |

[Control samples](control.csv) · [Summary](crossover.csv)

Adaptive staging starts each pattern with a 512 KiB ceiling. When more than 8 KiB goes unused, the next ceiling becomes the retained size plus 8 KiB. A completely useful, fully consumed budget grows by 8 KiB. Summed across these two matched workloads, discarded vector writes fell from 14,627,208 to 948,481 bytes, a 93.5% reduction. Full p99 worsened relative to fixed staging on both. The adaptive results cover these two controls only.

The fixed client had the best observed full p99 on CPython resize. On Blood resize the ordered and fixed p99 values were only 0.4 µs apart. Ordered incurred fewer misses and no discarded writes. Use the ordered API when the extra memory work matters. Use the fixed budget where a matched workload shows that overlap pays off. The adaptive policy remains an experiment.

In the main campaign 191 answers were already late at page readiness, including 55 on the smallest query where staging was disabled. Even zero completion time would leave every case over budget. The next priority is the slow service and request phases, especially cached reads, stamp queries and snapshot comparison under varying CPU placement.

## What the sampled kernel stacks show

Both captures used the **B20** phase-enabled server on CPython resize. This diagnoses the path that motivated the work. The main B21 measurements above used separate uninstrumented launches. The profile interval was 1 ms. The query often finishes between ticks.

| Capture | Saves | Requested idle | Joined samples | Server read | First stat | Verify | Commit | Client through pages | Client final copy |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dense | 6,000 | 1 ms | 696 | 105 | 51 | 22 | 38 | 311 | 58 |
| Long idle | 120 | 250 ms | 19 | 1 | 3 | 0 | 3 | 8 | 1 |

The columns show selected phase counts. All 715 joined samples had stack frames. In the dense capture 103 of 105 read samples included `NtReadFile`, 90 included `NtfsCopyReadA` and 84 passed through `CcMapAndCopyFromCache`. Within the 105, 47 included `CcFetchDataForRead` and 35 included `CcCopyBytesToUserBuffer`. Those 35 included `memcpy`. The file-system filter manager appeared on 101 read stacks. Inclusive counts overlap and cannot identify a particular filter's exclusive cost.

One representative resolved path from dense round 30, in call order, was `NtReadFile → IopReadFile → FltpFastIoRead → NtfsCopyReadA → CcCopyReadEx → CcMapAndCopyFromCache → CcCopyBytesToUserBuffer → memcpy`. Other samples reached memory-manager routines that check cached page states and populate the system cache working set. The two stamp phases also performed real kernel work. `NtQueryInformationFile` appeared in 47 of 51 initial stat samples and 18 of 22 verification samples.

Fifteen dense read hits came from transactions that missed the page deadline. Nine showed the cache mapping path and six the copy-to-user path. The one long-idle read hit landed in `MmCheckCachedPageStates` during a 62.3 µs page result. It provides no frequency estimate for long-idle misses. The [B20 event traces](../b20/README.md) give per-request timing evidence. These samples locate work inside the cached path without proving its share of p99.

xperf reported no lost buffers or events. Six records in each dump were undecodable. They belonged to other processes outside the measured span. The two QPC origin estimates agreed within 0.11 µs for the dense run and 0.61 µs for long idle. Sub-microsecond phase attribution remains limited by dump resolution. Profiled stacks and monitored CPU positions provide no frequency, cache-miss or DRAM bandwidth measurements.

[Grouped samples](stacks.csv) · [Dense samples](dense/samples.csv) · [Idle samples](idle/samples.csv) · [Dense quality](dense/quality.csv) · [Idle quality](idle/quality.csv) · [Capture](../../tools/lab/b21capture.md) · [Join methodology](../../tools/lab/b21stacks.md)

Only filtered Windows symbols, relative times and fixture fields are published. Machine-wide ETLs, PIDs, full paths and raw stack dumps remain local.
