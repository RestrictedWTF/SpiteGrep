# B32 · Parked directory watchers

[Host and caller timings](latency.csv) · [Phases](stages.csv) · [Processor groups](groups.csv) · [Group phases](segments.csv) · [Captured CPU sets](cpus.csv) · [Analysis](../../../tools/lab/b32cores.md) · [Interactive viewer](../../../tools/lab/b32wake.md) · [Program hashes](programs.csv) · [Reproduction](../../../tools/lab/README.md#b32-parked-watchers)

## Where the time went

The [direct poll service](../dispatch/README.md) from b47fa8a recorded 56 replies at or above 100 µs in 648 traced requests. Only 124 requests entered on an efficiency core, but 42 of the 56 misses came from that group. Windows reported efficiency class 1 on logical processors 0–15 and class 0 on 16–23. The host sampled processor numbers at handler entry and after emitting the reply. Endpoint placement describes an association. It does not identify the clock rate, the core used throughout the operation or the reason for scheduling there.

| Control group | Samples | Misses | Full median / p95 / p99 (µs) |
|---|---:|---:|---:|
| P at handler entry | 524 | 14 | 47.75 / 83.9 / 142.7 |
| E at handler entry | 124 | 42 | 87.9 / 142.8 / 181.9 |
| Path collected during save | 548 | 20 | 48.4 / 90.2 / 140.3 |
| Other timing | 100 | 36 | 91.15 / 153.5 / 192.6 |

Each row pair partitions the same 648 observations. Among the 56 late requests median dispatch took 28.5 µs, file loading 43.6 µs including 29.85 µs of transfer, other refresh work beyond draining and loading 20.1 µs, registered query update 4.65 µs and delivery after host emission 6.85 µs. These are conditional medians and do not add to a measured transaction. The 10.8 µs p99 of draining in the full control suggested measuring when the host refills its queue.

## Why the first experiment failed

In a preliminary version both waiters could rearm the same queue and both could receive the client request event. Two runs failed byte validation. In the diagnostic replay, a same-size 8,041-byte edit on the smaller CPython tree returned the expected 4,898 hits and 398,696 output bytes. The first byte difference was at offset 139,270. [Host serial 80](failure.csv) recorded zero paths and no read. An immediate diagnostic retry saw a single change and returned the right bytes. The original failure is disqualifying regardless of the retry. No performance summary includes either failed replay. The observations establish a delayed observation of the change, without identifying the kernel mechanism.

The [owner prototype](owner.diff) restricts rearming and receipt of client request events to the original thread. A second parked thread can claim a directory wake, service one request and yield to the original thread. Both threads serialize access to the same catalog. The [dual prototype](dual.diff) instead gives each waiter its own directory handle with 16 queued reads, combines both sets of changes and permits either thread to receive the request event. The active thread alone replenishes its own slots. A five-slot trial caused tree reconciliations during bursts of reset writes. The deeper queues are part of the dual configuration. Neither prototype belongs in a production build.

## Trial conditions

Each experiment ran one independent service with the three registered expressions, retained readers, normal scheduling across all 24 logical processors, in-place saves, the overlap mailbox and complete private client copies. There was no CPU selection, priority adjustment, editor hint or periodic query. Before the save the client checked the advertised parked state after a 250 ms sleep. The full timer begins after close. The transaction timer starts before saving. No samples were removed from a completed arm except the predeclared warmups. All measured results and reset answers passed byte and count checks.

The schedule used the first 36 measured rounds per seed and all 12 preceding warmups. Each workload thus has 72 measurements across two seeds. Per-workload p99 is the slowest observation at this size. The pooled p99 is the seventh slowest. These are diagnostic trials with instrumentation. The [longer release run](../dispatch/README.md#independent-service-after-250-ms-idle) is the reference for the shipped host.

Run order was [idlecontroltrace](idlecontroltrace/) with cpython, blood, python, [idleownertrace](idleownertrace/) with python, blood, cpython, [idledualtrace](idledualtrace/) with blood, python, cpython, then [idlelatetrace](idlelatetrace/) with python, blood, cpython. Here python denotes the 725-file subset. Compilation of the first prototype overlapped part of the smaller-tree control. No candidate build ran during a candidate replay. CPU placement and background activity varied. Treat differences between runs as observations, with no claim that the code alone caused them.

The two-queue prototype drains its second queue before the normal refresh. That cost appears in other refresh work. Its drain column covers only the primary queue. Collection times include the work done before recording the newly added path, which can include refilling slots depending on the trial.

## Complete post-close results

**Keep direct polling.** All four trials missed the target in all nine cases. None of the experiments reduced the observed miss count or the pooled post-close p99. All time columns are µs. Each row has 648 measurements. Early counts refer to a path collected during the save. Values at exactly 100 µs count as misses.

| Strategy | Early | Misses | Median | p95 | p99 | p99 range by case | Save included p99 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Direct poll | 548 | 56 | 51.15 | 114.8 | 164.6 | 131.7–224.0 | 471.3 |
| Two waiters, one issuer | 508 | 69 | 53.20 | 126.8 | 165.4 | 136.4–307.1 | 467.1 |
| Two queues | 399 | 143 | 67.05 | 148.6 | 249.0 | 157.8–549.2 | 510.6 |
| Deferred refill | 537 | 87 | 56.85 | 124.1 | 176.4 | 125.1–312.0 | 550.1 |

The [deferred refill experiment](late.diff) used one waiter. It collected completed requests before loading the changed file and postponed filling spare slots until a callback without a new path. An exhausted queue still refilled immediately. Median drain fell from 1.1 to 1.0 µs and drain p99 rose from 10.8 to 14.5 µs. Dispatch p99 also rose from 58.5 to 83.5 µs. E-core entries rose from 124 to 189. This does not justify a production change.

An early callback alone did not establish the deadline. In the control even the 492 requests with an early callback and a P-core entry had 10 misses. The next investigation should separate time spent waiting for the host from the cycles used to read and compare file bytes. Keep all CPU classes eligible, the complete byte oracle and the full-copy boundary.
