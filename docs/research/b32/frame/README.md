# B32 · Reusing client request storage

**The client reaches the mailbox sooner. The whole search still has a variable tail.** Reuse saves a median of 1.5 µs before submission after 250 ms idle. In two warm release comparisons, the median improved by 0.4 µs both times. Pooled p99 rose by 8.2 µs in the first and fell by 11.7 µs with the order reversed.

[Implementation](../../../crates/ipc/src/lines.md#request-storage) · [Decision](../../../decisions/0032-postings.md#reusing-client-request-storage) · [Paired runner](../../../tools/lab/b32pair.md#pairing-clients-instead) · [Phase runner](../../../tools/lab/b32frame.md) · [Commands](../../../tools/lab/README.md#b32-requests-before-submission)

## Conditions

Windows 10, i7-14650HX. All 24 logical processors were eligible. No affinity controls, priority boosts, editor hints or periodic searches. Both clients ask an independent prime service to search after a real in-place save. The service uses the persisted occurrence index, reader positions, optional NTFS read signals, three registered queries and incremental updates. The client receives a complete private answer on the first request. It checks the bytes and hit count after stopping the timer. The parked trials verify sleep before every save.

The original client builds a new request string on each call. The revised client retains string capacity up to 4 KiB per line state and avoids repeatedly acquiring an already owned connection identity. Patterns, versions, commands and returned bytes are unchanged. The complete timer runs from write return through the client copy. The transaction timer starts before writing. Times are µs, percentiles use nearest rank, and elapsed times at or above 100 µs count as misses.

## Same service with different clients

The regular release trials use one fixed host from add3541. Both clients use identical build settings. The first warm run covers all six tree orders. The reverse run flips the order of clients in each pair. Each workload has 1,440 samples per warm campaign. The short parked trial has 72 per workload, making its individual p99 the slowest observation.

| Campaign | Client | Requests | Post-close median / p95 / p99 | Misses | Workloads under 100 at p99 | Save through reply p99 |
|---|---|---:|---:|---:|---:|---:|
| Warm | Original | 12,960 | 19.0 / 32.9 / 78.9 | 67 | 9/9 | 164.8 |
| Warm | Reuse | 12,960 | 18.6 / 35.0 / 87.1 | 90 | 9/9 | 179.4 |
| Reversed | Original | 12,960 | 19.1 / 34.7 / 92.2 | 100 | 7/9 | 170.8 |
| Reversed | Reuse | 12,960 | 18.7 / 32.0 / 80.5 | 85 | 7/9 | 172.3 |
| Parked | Original | 648 | 45.45 / 79.5 / 113.1 | 12 | 2/9 | 432.7 |
| Parked | Reuse | 648 | 42.65 / 76.2 / 126.0 | 12 | 2/9 | 439.9 |

The original parked client had a 1,953.9 µs post-close outlier. The longest write during the reverse campaign was 35.8737 ms with reuse. Both remain in the distributions. These samples do not establish an overall p99 win.

[Warm](warm/pooled.csv) · [Reversed](reverse/pooled.csv) · [Parked](idle/pooled.csv) · [Parked workloads](idle/clocks.csv) · [Regular program identities](idle/programs.csv)

## What changed before publication

A separate diagnostic pair uses the same instrumented host for both clients. The pre-submission interval starts when the write returns and ends immediately before the atomic state swap. All three parked trees show similar reductions.

| Tree | Original median / p95 / p99 | Reuse median / p95 / p99 |
|---|---:|---:|
| CPython 725 | 3.6 / 4.7 / 5.5 | 2.15 / 2.6 / 2.9 |
| CPython 3,196 | 3.6 / 4.7 / 5.3 | 2.1 / 2.6 / 2.8 |
| Blood 6,228 | 3.6 / 4.5 / 4.8 | 2.2 / 2.6 / 2.8 |
| All | 3.6 / 4.6 / 5.1 | 2.1 / 2.6 / 2.8 |

In the warm phase trial, median time before submission fell from 0.4 to 0.2 µs. In the parked phase trial full p99 fell from 114.6 to 101.6 µs, but handoff p99 also changed from 33.9 to 16.6 µs. The instrumentation cannot assign that change to client allocation. The regular and instrumented samples stay separate.

[Warm phases](warmstages/stages.csv) · [Parked phases](idlestages/stages.csv) · [Original](idlestages/idlebeforetrace/programs.csv) · [Reuse](idlestages/idleaftertrace/programs.csv)

## Rebuilt release

**9/9 warm p99s and 2/9 parked p99s cleared 100 µs.** Both programs were rebuilt after adding a test for storage reuse, invalid requests and reconnects. This check uses the rebuilt binaries throughout. Its executable digests differ from the earlier pairs, which held the host constant. It measures the prime configuration on its own.

The warm run covers six tree orders with 1,440 measured samples per workload. The parked run covers one order, with 240 observations per workload and 80 per pattern. The third slowest reply decides each parked p99. All nine workloads passed p95 in both runs. Blood hot measured exactly 100.0 µs p99 after idle, which misses the strict target.

| Run | Requests | Post-close median / p95 / p99 | Misses | Save p99 | Save through reply p99 |
|---|---:|---:|---:|---:|---:|
| Warm | 12,960 | 18.5 / 32.7 / 81.6 | 84 | 146.7 | 189.7 |
| 250 ms idle | 2,160 | 43.1 / 77.7 / 114.1 | 38 | 363.1 | 439.0 |

| Tree | Edit | Warm p99 | Parked p95 | Parked p99 | Parked misses | Parked save through reply p99 |
|---|---|---:|---:|---:|---:|---:|
| CPython 725 | Hot | 80.4 | 80.5 | 127.6 | 6 | 416.3 |
| CPython 725 | Mixed | 79.3 | 74.0 | **97.5** | 2 | 449.5 |
| CPython 725 | Resize | 62.8 | 77.7 | **95.0** | 2 | 428.8 |
| CPython 3,196 | Hot | 97.2 | 77.5 | 112.3 | 4 | 414.3 |
| CPython 3,196 | Mixed | 99.3 | 87.6 | 134.1 | 8 | 477.5 |
| CPython 3,196 | Resize | 98.0 | 77.8 | 114.1 | 5 | 435.8 |
| Blood 6,228 | Hot | 57.0 | 64.9 | 100.0 | 3 | 395.5 |
| Blood 6,228 | Mixed | 81.6 | 77.3 | 102.8 | 5 | 432.6 |
| Blood 6,228 | Resize | 67.6 | 77.4 | 104.2 | 3 | 439.1 |

The prior [longer parked run](../gate/README.md#after-250-ms-idle) also had 38 misses with prime. The two campaigns differ in time and binaries. The phase reduction is measurable, but no evidence establishes a reliable change to total p99.

[Programs](verify/idle/programs.csv) · [Pooled observations](verify/pooled.csv) · [Warm clocks](verify/warm/clocks.csv) · [Parked clocks](verify/idle/clocks.csv) · [Raw parked saves](verify/idle/idle1/)
