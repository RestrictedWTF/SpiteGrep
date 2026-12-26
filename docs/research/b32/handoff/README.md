# B32 · Where requests stall

**Keep the 250 ms disconnect check.** In 1,296 requests after 250 ms idle, the host checked pipe liveness 101 times. The closest check finished 152.8 µs before the write returned. With the listener polling during warm edits, 37 of 53 late requests spent the largest part of the post-close interval between starting publication and the host validating readiness.

[Client and host clocks](../../../crates/ipc/src/timing.md) · [Analysis](../../../tools/lab/b32handoff.md) · [Reproduce](../../../tools/lab/README.md#b32-request-timing) · [Prior release trial](../gate/README.md)

## Method

Windows 10 on an i7-14650HX. All 24 logical processors were eligible with normal scheduling. No affinity settings, priority boosts, hints or extra queries. Both modes used a separate process, NTFS read signals, retained readers, the mapped occurrence index, incremental updates, three registered patterns and complete private copies. Prime also permits one archive metadata query on an eligible wake. The callback cannot use that result as file content. The service reads the saved file after the request and checks its metadata before and after the transfer.

The [instrumented programs](phases/programs.csv) are identical across both campaigns. Each save's first reply passed the count and byte oracle. Each trace records one changed file with no fallback rescan. The warm pass uses 240 measured requests per tree and edit type. The parked run uses 72 per workload, so an individual p99 is the maximum. The client verified a parked mailbox before every idle save. The listener can wake during the save. These diagnostic timings include instrumentation. Use [regular release results](../gate/README.md#after-250-ms-idle) for performance comparisons.

## Request timeline

Times in µs. Post-close measures the whole query through the owned copy. Save through reply also includes writing the file. Before spans close through starting the atomic publish. Handoff spans the start of that swap through validated readiness in the listener. Decode ends on entry to the handler. The client also recorded the end of the swap to bound the handoff interval. Both bounds counted the same number of handoffs reaching 30 µs in every arm.

| Trial | Requests | Before p99 | Handoff median / p99 | Decode p99 | Full median / p95 / p99 | Misses | Save through reply p99 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Warm signal | 2,160 | 1.1 | 0.1 / 56.7 | 0.2 | 19.6 / 34.2 / 92.5 | 18 | 190.0 |
| Warm prime | 2,160 | 1.2 | 0.1 / 85.7 | 0.2 | 19.8 / 46.4 / 120.9 | 35 | 196.1 |
| Parked signal | 648 | 4.9 | 0.2 / 32.1 | 1.2 | 50.9 / 86.0 / 118.7 | 12 | 432.7 |
| Parked prime | 648 | 5.0 | 0.3 / 31.0 | 1.2 | 44.4 / 79.0 / 108.4 | 8 | 459.6 |

Warm requests never found the mailbox asleep at publication. Neither mode recorded a watched wake or archive probe. Of 95 handoffs lasting at least 30 µs, 46 had finished preparation before publication. A delay can occur even when the host is already in the polling path. The measurements include time when a thread may have been interrupted or descheduled.

After idle, seven of 1,296 requests still found a sleeping mailbox at publication. Four of the 15 long handoffs were in that group. Of 20 late replies, the longest interval was handoff for six, host publication through client application for six, transfer for four, pre-submission for two, registered update for one and final copying for one. The publication-to-application interval also includes host notification and any client scheduling delay. Two of the 20 misses had a liveness check. Neither check extended into the post-close timer. These observations leave indirect effects unmeasured.

The first live metadata query accounted for most of the median improvement in file access. Its median moved from 10.1 to 2.8 µs. Transfer moved from 15.9 to 15.8 µs and the last metadata query from 1.9 to 1.8 µs. The probe ran on 635 requests. Six probes extended beyond close. The longer save-through-reply p99 rose by 26.9 µs.

[Warm intervals](burst/intervals.csv) · [Warm misses](burst/late.csv) · [Parked intervals](phases/intervals.csv) · [Parked misses](phases/late.csv) · [Waits](phases/waits.csv) · [Timeouts](phases/peeks.csv) · [Probes](phases/events.csv)

## Processor observations

Logical processor 8 accounted for 2,224 of 4,320 warm handler entries, 51 of 53 warm misses and 94 of 95 long warm handoffs. After idle it accounted for 398 of 1,296 client end samples. All nine misses dominated by pre-submission, application or final copy ended on that processor. The endpoint samples cannot establish the location of every instruction, preemption or interrupt. The analysis does not exclude any processor or remove any observation.

[Warm endpoints](burst/endpoints.csv) · [Parked endpoints](phases/endpoints.csv) · [Topology](phases/cpus.csv)

In a separate [15-second processor sample](background.csv) taken after the search trials, processor 8 averaged 4,185 interrupts and 2,518 queued deferred procedure calls (DPCs) per second. The [median across processors](processors.csv) was 596 and 8.8 respectively. Processor 8 also had the highest mean interrupt time at 4.85% and DPC time at 2.89%.

The [two earlier B20 captures](b20.csv) recorded a similar concentration of graphics activity on processor 8. The graphics kernel and NVIDIA drivers, dxgkrnl.sys and nvlddmkm.sys, accounted for 854,262 of 883,159 µs of DPC time on this processor in the first trace and 950,608 of 980,446 µs in the second. More than 99.9% of its interrupt time in each trace was reported against dxgkrnl.sys. The observations come from different time windows. They motivate capturing concurrent events with a fresh B32 replay. They do not attribute individual B32 delays to a device or driver.

[Counter collector](../../../tools/lab/b32cpu.md) · [Summary method](../../../tools/lab/b32dpc.md)

## Two independent hosts

**Reject the racing prototype.** Two hosts independently mapping the same index and processing the same change increased p99 even when the timer stopped as soon as a complete private answer reached the callback.

The [patch](duet.diff) applies to 74ff553 in a separate source tree. Each mode used the same [regular release binaries](replica/idle/programs.csv) from that tree. The single host uses prime. With two prime hosts, the client submits to both and starts staging the primary copy. If the secondary wins, its own cache supplies the entire copy. The client drains the other response before returning. Both cache states and the first owned answer passed the byte and count oracle. This doubles watcher instances, live overlays and registered answer state. The prototype has no failure recovery for one replica losing its connection. It is excluded from the library.

| Trial | Mode | Requests | First copy median / p95 / p99 | First misses | Workloads below 100 at first p99 | Return p99 | Save through return p99 |
|---|---|---:|---:|---:|---:|---:|---:|
| Warm | Single | 2,160 | 19.0 / 35.3 / 110.3 | 27 | 4/9 | 110.3 | 193.3 |
| Warm | Race | 2,160 | 24.1 / 56.1 / 112.4 | 34 | 4/9 | 145.3 | 227.4 |
| Parked | Single | 648 | 42.85 / 76.1 / 96.3 | 4 | 6/9 | 96.3 | 443.1 |
| Parked | Race | 648 | 53.15 / 116.8 / 155.9 | 57 | 0/9 | 160.0 | 476.5 |

The secondary supplied 884 warm and 304 parked results. After idle, the p99 of the remaining time to consume both responses was 68.5 µs. All nine parked race workloads also exceeded 100 µs at p95. The parked comparison has just 72 observations per workload. The single-host pooled p99 of 96.3 µs here does not supersede the longer [113.7 µs result](../gate/README.md#after-250-ms-idle).

[Warm timings](replica/warm/times.csv) · [Parked timings](replica/idle/times.csv) · [Method](../../../tools/lab/b32duet.md) · [Commands](../../../tools/lab/README.md#b32-independent-hosts)
