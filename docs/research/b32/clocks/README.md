# B32 · What the user waits for during a save

[Release test driver](../../../tools/catalog/examples/edits.md) · [Reproduction](../../../tools/lab/README.md#b32-release-clocks) · [Earlier signal study](../notify/README.md) · [Interactive report](../../../tools/lab/b32view.md)

The previous [release comparison](../notify/README.md#regular-release-after-250-ms-idle) started timing when the writer closed the file. An early read signal can move some service activity into the save. This repeat measures that time directly without instrumenting the host. The host binary matches the prior release by SHA-256. Only the benchmark client changed. Each row uses three instants around the real file write and first complete response. The row must satisfy write time plus post-close time equals transaction time. Each percentile is computed independently from individual observations.

Both modes run the independent catalog service over the persisted occurrence index, under normal scheduling on the Windows i7-14650HX. Both use retained readers, the automatic directory watcher, three registered queries and a private movable client result. Signal additionally uses the opt-in NTFS read notifications. No editor hints, processor placement, thread priority changes or scheduled keepalive. This comparison uses in-place writes compatible with retained readers. The default reopening policy remains available for atomic replacement. The sleep, construction of the edited file contents and correctness checks are outside all three timers. Every initial, measured, warmup and reset reply must match all expected bytes and counts.

## Warm burst

Six permutations of the three trees, alternating first arm across trees and runs. There are 12,960 measured requests per mode, 1,440 per workload. Time columns are µs. A miss is a sample at or above 100 µs on the specified clock.

| Mode | Interval | Median | p95 | p99 | Misses | Workloads below 100 at p99 |
|---|---|---:|---:|---:|---:|---:|
| Directory | Write through close | 55.9 | 81.3 | 146.6 | 309 | 0/9 |
| Signal | Write through close | 56.0 | 79.7 | 118.3 | 214 | 2/9 |
| Directory | Close through reply | 18.9 | 32.4 | 92.4 | 100 | 8/9 |
| Signal | Close through reply | 19.0 | 35.1 | 96.1 | 121 | 7/9 |
| Directory | Save through reply | 75.4 | 116.8 | 193.5 | 2,236 | 0/9 |
| Signal | Save through reply | 75.5 | 117.6 | 178.8 | 2,282 | 0/9 |

Signals had a lower warm save-through-reply p99 on seven workloads, yet 46 more transactions missed 100 µs. The warm post-close p99 ranged from 88.5 to 105.5 µs for signals. Only three of those nine p99s improved over directory notifications. The earlier warm pair passed 5/9 with signals and 6/9 without. Neither pair supports a sustained nine-workload pass.

[Workloads and patterns](warm/clocks.csv) · [Pooled results](warm/pooled.csv) · [Programs](warm/programs.csv) · [Raw trials](warm/)

## After 250 ms idle

**The repeat reduced post-close misses by 68.5%. The whole transaction changed little at pooled p99.** This pair includes 2,160 measured saves per arm, 240 per workload. The service had to be parked immediately before each save. Directory ran first on the smaller CPython tree and Blood. Signal ran first on the larger CPython tree. Each paired input matches on edit, pattern, output size and payload size. As in the warm run, the native client also checked all answer bytes.

| Mode | Interval | Median | p95 | p99 | Misses | Workloads below 100 at p99 |
|---|---|---:|---:|---:|---:|---:|
| Directory | Write through close | 211.4 | 325.3 | 360.4 | 2,160 | 0/9 |
| Signal | Write through close | 215.9 | 326.7 | 356.9 | 2,160 | 0/9 |
| Directory | Close through reply | 49.55 | 121.2 | 153.9 | 257 | 0/9 |
| Signal | Close through reply | 51.4 | 92.6 | 137.5 | 81 | 0/9 |
| Directory | Save through reply | 275.25 | 395.0 | 440.9 | 2,160 | 0/9 |
| Signal | Save through reply | 272.8 | 395.7 | 438.2 | 2,160 | 0/9 |

The fastest measured write alone took 116.3 µs with directory notifications and 135.0 µs with signals. Even a zero-time search would have missed 100 µs from save start on every parked observation in this run. This observation describes these saves on this machine. The post-close service goal remains separate.

| Tree | Edit | Post-close directory p99 | Post-close signal p99 | Save through reply directory p99 | Save through reply signal p99 |
|---|---|---:|---:|---:|---:|
| CPython 725 | hot | 188.5 | 149.2 | 403.4 | 462.2 |
| CPython 725 | mixed | 146.6 | 136.5 | 440.9 | 431.9 |
| CPython 725 | resize | 147.1 | 144.7 | 429.4 | 439.7 |
| CPython 3,196 | hot | 162.8 | 150.8 | 413.5 | 425.5 |
| CPython 3,196 | mixed | 152.2 | 132.5 | 481.8 | 471.6 |
| CPython 3,196 | resize | 149.7 | 150.9 | 444.6 | 437.7 |
| Blood 6,228 | hot | 169.3 | 109.6 | 450.6 | 380.4 |
| Blood 6,228 | mixed | 140.5 | 139.7 | 427.7 | 444.0 |
| Blood 6,228 | resize | 160.2 | 102.8 | 456.5 | 430.8 |

Signal improved post-close p99 in eight cases and the longer p99 in five. After close, CPython 3,196 mixed edits measured 101.8 µs at p95 with 13 misses, leaving 8/9 below the threshold at p95. The [previous release pair](../notify/README.md#regular-release-after-250-ms-idle) cleared all nine at p95. Both pairs missed all nine at p99. Keep the signal option explicit. The results support fewer long waits after file close in this setup, with no reliable speedup across complete saves.

[Workloads and patterns](idle/clocks.csv) · [Pooled results](idle/pooled.csv) · [Programs](idle/programs.csv) · [Raw trials](idle/idle1/)
