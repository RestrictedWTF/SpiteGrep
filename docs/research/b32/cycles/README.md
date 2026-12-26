# B32 · What the threads did during slow searches

**The client never entered the answer event wait in the second parked run.** In 28 of the 32 parked misses, Windows recorded no context switch during the client search or the service handler. This leaves the earlier host handoff, interrupts, file access and client-side work to investigate. Extending the client poll budget would not change the wait decision on any of these requests.

[Run the experiment](../../../tools/lab/README.md#b32-client-observation-and-thread-cycles) · [Analysis](../../../tools/lab/b32cycles.md) · [Decision](../../../decisions/0032-postings.md#separating-reply-observation-from-result-updates) · [Regular release results](../duplicate/README.md)

## Method

On Windows 10 with an i7-14650HX, run the separate prime service with all 24 logical processors eligible, normal priority, the saved occurrence tables, automatic notifications and three registered patterns. Use compatible in-place saves with retained file handles. The host can poll during bursts. The client verifies the listener is parked before every 250 ms idle save. It supplies no path hints. Each workload uses two seeds with 12 warmups and 120 measured saves per seed. Test all three edit types on CPython 725, CPython 3,196 and Blood 6,228, in that order. For each measured save the first reply must match the count and full byte oracle. The post-close clock ends at the complete private copy. The transaction includes the write.

Each build has 2,160 measured warm searches and 2,160 after idle. The [pilot](pilot/programs.csv) includes the new timestamps and thread cycles. The [second build](dispatch/programs.csv) adds context switch snapshots. Each includes instrumentation overhead. The two runs have different scheduling and run consecutively. Neither supersedes the uninstrumented release measurements. All reported elapsed times are µs. A miss includes equality at 100 µs. Per-workload p99 is the third slowest of 240 saves.

[QueryThreadCycleTime](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-querythreadcycletime) returns cycles charged to the thread. For each clock and run, flag intervals of at least 5 µs below half the median ratio of cycles to elapsed nanoseconds among intervals of that length or longer. This is an exploratory flag. No cycles were converted to elapsed time or used to discard a search. [Windows dispatch profiling](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-performance_data) counts context switches of the current thread. No hardware counters, driver or kernel tracing session were enabled.

A handler begins after the listener validates and decodes the request. The read sits inside the handler. The host records publication after emitting the data, before notifying the client. The client can still be staging earlier pages. Observation begins at the later of host publication or the return from staging and ends when the client validates readiness. This covers remaining work on both sides of the mailbox. Patch covers applying changes to private state. Finish completes the owned contiguous answer.

## Results

| Trace | Full median / p95 / p99 | Misses | Workload p99s below 100 | Transaction p99 |
|---|---:|---:|---:|---:|
| Pilot warm | 20.4 / 41.3 / 94.4 | 16 | 6/9 | 175.3 |
| Pilot parked | 43.6 / 77.8 / 106.6 | 26 | 5/9 | 438.1 |
| Dispatch warm | 20.6 / 39.9 / 100.1 | 22 | 4/9 | 164.7 |
| Dispatch parked | 45.3 / 79.4 / 108.7 | 32 | 2/9 | 426.5 |

[Two pilot clocks](pilot/workloads.csv) · [Two dispatch clocks](dispatch/workloads.csv) · [Pilot by query](pilot/totals.csv) · [Dispatch by query](dispatch/totals.csv)

The pilot includes a 4,423.6 µs parked reply on CPython 3,196. Of that, 3,708.3 µs elapsed between the later of staging or service publication and the client's observation. This request entered the answer wait. In total only two of 2,160 parked pilot requests entered it. The pilot has no switch data.

In the second parked pass the host was still asleep at submission 17 times, including six misses. It woke during the save on most requests. The host preparation marker followed submission on 102 requests including four misses. A late marker can include a delayed start. None of the 2,160 clients entered the answer event wait during this pass.

| Interval | Warm p99 | Parked p99 | Parked maximum | Longest part of parked misses |
|---|---:|---:|---:|---:|
| Speculative copying after publication | 0.6 | 4.1 | 90.9 | 7 |
| Observing the ready response | 1.8 | 5.7 | 115.3 | 3 |
| Applying the returned changes | 1.1 | 2.5 | 35.1 | 0 |
| Completing the private copy | 13.7 | 37.1 | 68.4 | 1 |

These are the [dispatch stages](dispatch/stages.csv). For the remaining 21 parked misses the longest interval was file transfer in nine, handoff in seven, comparison and associated refresh work in three, and time before submission in two. The [pilot stages](pilot/stages.csv) also show a 36.0 µs p99 for the final private copy, but it was the longest part of only one parked miss. These intervals are elapsed times and can include unrelated scheduling delays.

## Processor observations

The [pilot](pilot/rates.csv) recorded 29 warm handlers below half the median cycle rate. All entered on logical processor 8. In the [dispatch run](dispatch/rates.csv), that processor received 1,068 of 2,160 warm handlers, all 23 flagged handlers and 21 of the 22 misses. Windows counted no context switch within any flagged handler. The handoff interval precedes handler measurement. Of 17 warm handoffs of at least 30 µs with a preparation marker between save start and submission, none recorded a switch between that preparation and handler entry.

After idle, 18 of 20 flagged client searches ended on processor 8. All nine flagged handlers started there. None of those client or handler intervals contained a recorded switch. Only two of 32 late client searches and two other late handlers recorded switches. A switch in the host before entry, especially around wake, can still affect the result. For example, only 23 of the 32 had a marker that covered the full handoff, and two of those 23 had a switch in that longer window. The counters do not identify a hardware interrupt, deferred procedure call or driver.

[Dispatch switch counts](dispatch/switches.csv) · [Dispatch misses](dispatch/late.csv) · [Pilot misses](pilot/late.csv) · [Earlier interrupt observations](../handoff/README.md#processor-observations)

## File access

The [processor inventory](dispatch/cpus.csv) lists class 1 on processors 0–15 and class 0 on 16–23. Grouped by the sampled host entry processor, the read interval includes both metadata checks. Each row below includes all file sizes. The tree and edit mixes can differ between groups.

| Parked trace | Class | Requests | Median transfer | Read median / p95 / p99 | Full misses |
|---|---:|---:|---:|---:|---:|
| Pilot | 1 | 1,651 | 15.6 | 20.7 / 30.0 / 39.1 | 13 |
| Pilot | 0 | 509 | 23.1 | 32.6 / 48.6 / 57.7 | 13 |
| Dispatch | 1 | 1,646 | 15.6 | 20.9 / 30.0 / 37.7 | 20 |
| Dispatch | 0 | 514 | 22.6 | 32.3 / 48.5 / 54.6 | 12 |

The largest edits, 225,977–241,072 bytes, made up one sixth of the parked searches and accounted for 11 of 26 pilot misses and 10 of 32 dispatch misses. The next test should reduce the cost of reading larger files, keeping the full live read, both stamp checks and all processors eligible. Check both clocks on an uninstrumented release pair. Changing placement or dropping slow samples would break the comparison.

[Pilot files](pilot/files.csv) · [Dispatch files](dispatch/files.csv) · [Pilot source patch for d29f9f2](pilot.diff)
