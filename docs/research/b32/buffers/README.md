# B32 · Which buffers should the watcher prepare?

**Keep hints on both inputs.** Of 108 parked edits to the largest files, 29 took at least 100 µs with neither hint, 10 with just the source, 13 with just the scratch buffer and two with both. Despite that improvement the two slowest replies with both hints still left this group's p99 at 128.1 µs.

[Reproduce](../../../tools/lab/README.md#b32-source-and-scratch-prefetch) · [Collector and method](../../../tools/lab/b32buffers.md) · [Previous experiment](../intent/README.md) · [Regular release reference](../duplicate/README.md)

## Conditions

Windows 10 on the i7-14650HX. All 24 logical processors were eligible at normal priority. Each study uses one instrumented host and client pair. The independent prime service loads the persisted occurrence index, collects automatic filesystem notifications, reads and verifies the changed file and returns a complete private answer for one of three registered patterns. No file hints, scheduler controls or keepalives. Retained handles require compatible in-place writes.

Each study rotates four policies within each process. The next policy depends on completed requests and the pass number. Across four passes every tree, edit type, seed and round appears exactly once under every policy. Every first response must match the hit count and all expected bytes. Each matching set must agree on query, input, edited state and payload dimensions. Processor placement, concurrent system activity and any effects from earlier requests can differ. Compare policies within a study. The two studies use separate builds and run at different times.

Per policy there are 2,160 warm and 648 parked saves across CPython 725, CPython 3,196 and Blood 6,228. The client verifies sleep before each save following 250 ms idle. Post-close runs from write return through the owned result. Transaction includes the write. Elapsed times are µs. Nearest-rank p99 in an individual parked workload is the maximum of 72 measurements. One miss can fail a workload. The pooled parked p99 is the seventh slowest search. These diagnostic runs cannot certify release performance.

## Source and destination

The [input patch](buffers.diff) selects the archived bytes used for comparison, the scratch allocation that receives the file read, both or neither. The wake-only archive metadata probe remains eligible under all four policies. Each hint loop covers up to 256 KiB per buffer. The largest edits changed 225,977–241,072 bytes.

| Run | Post-close median / p95 / p99 | Misses | Workloads under 100 at p99 | Transaction median / p95 / p99 |
| --- | ---: | ---: | ---: | ---: |
| Warm · Neither | 20.7 / 38.1 / 93.5 | 17 | 7/9 | 77.65 / 121.1 / 177.8 |
| Warm · Source | 20.6 / 36.0 / 73.1 | 9 | 7/9 | 77.05 / 115.0 / 172.9 |
| Warm · Scratch | 20.5 / 36.9 / 75.1 | 11 | 8/9 | 77.3 / 120.4 / 175.7 |
| Warm · Both | 20.4 / 34.2 / 71.4 | 10 | 8/9 | 77.3 / 116.3 / 180.7 |
| Parked · Neither | 52.85 / 107.1 / 125.9 | 39 | 1/9 | 274.5 / 392.1 / 457.9 |
| Parked · Source | 48.4 / 95.7 / 116.2 | 23 | 0/9 | 270.05 / 393.3 / 450.7 |
| Parked · Scratch | 49.6 / 95.3 / 142.1 | 26 | 1/9 | 268.65 / 401.9 / 455.7 |
| Parked · Both | 46.7 / 83.7 / 119.1 | 13 | 1/9 | 260.7 / 386.6 / 474.7 |

| Largest edits after idle | Preparation median / p95 / p99 | Transfer median / p95 | Comparison median / p95 | Post-close median / p95 / p99 | Misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Neither | 12.85 / 21.0 / 22.7 | 30.8 / 57.6 | 15.4 / 34.5 | 66.85 / 118.1 / 127.1 | 29 |
| Source | 23.25 / 52.3 / 56.7 | 32.05 / 58.3 | 9.7 / 15.0 | 60.7 / 108.0 / 116.2 | 10 |
| Scratch | 23.5 / 51.5 / 56.1 | 23.8 / 39.8 | 15.4 / 37.2 | 58.35 / 110.8 / 143.9 | 13 |
| Both | 33.7 / 79.7 / 100.5 | 23.6 / 39.2 | 9.7 / 15.6 | 52.55 / 86.1 / 128.1 | 2 |

For the largest edits, removing scratch prefetch added a median 7.0 µs to the transfer in 65 pairs where both handlers started on the same efficiency class. Removing source prefetch added a median 5.85 µs to comparison and related refresh work across 70 same-class pairs. Removing both increased post-close time by a median 11.85 µs across 62 such pairs. These are medians of signed paired differences. No class filter applies to either table.

Both hints made preparation longer. The final preparation marker came after submission on 41 of 648 parked requests with both, compared with 10 with neither. Both also produced the highest parked transaction p99 in this trial. The next test varies the order to see whether better use of the time before submission can preserve the downstream savings.

[Programs](inputs/programs.csv) · [Workloads](inputs/workloads.csv) · [Clock distributions](inputs/buffers.csv) · [Paired changes](inputs/paired.csv)

## Order of visits

The [order patch](order.diff) enables both inputs throughout. Forward visits one 4 KiB page of source and then the corresponding scratch page, in increasing page order. Reverse visits the highest pages first. Source first visits the whole source before starting scratch, and scratch first does the opposite. The two whole-buffer loops check for a pending request between individual pages. Forward and reverse check between page pairs. The time given up to interruptions can therefore differ.

| Run | Post-close median / p95 / p99 | Misses | Workloads under 100 at p99 | Transaction median / p95 / p99 |
| --- | ---: | ---: | ---: | ---: |
| Warm · Source first | 20.8 / 42.2 / 107.6 | 29 | 5/9 | 77.4 / 124.1 / 184.6 |
| Warm · Scratch first | 20.9 / 40.5 / 105.0 | 27 | 3/9 | 77.65 / 121.7 / 190.8 |
| Warm · Reverse | 20.85 / 42.0 / 104.2 | 25 | 4/9 | 77.5 / 124.8 / 182.4 |
| Warm · Forward | 20.7 / 40.0 / 99.8 | 21 | 6/9 | 77.6 / 121.8 / 200.7 |
| Parked · Source first | 45.4 / 81.6 / 120.4 | 13 | 2/9 | 258.1 / 374.1 / 433.8 |
| Parked · Scratch first | 45.9 / 83.4 / 134.5 | 17 | 1/9 | 259.95 / 391.0 / 444.0 |
| Parked · Reverse | 45.45 / 80.4 / 98.4 | 6 | 4/9 | 260.05 / 397.5 / 442.5 |
| Parked · Forward | 46.6 / 80.1 / 122.9 | 11 | 3/9 | 257.5 / 381.0 / 432.2 |

| Largest edits after idle | Preparation median / p95 / p99 | Transfer median / p95 | Comparison median / p95 | Post-close median / p95 / p99 | Misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Source first | 34.55 / 79.5 / 85.6 | 24.0 / 39.1 | 9.95 / 14.7 | 53.55 / 91.8 / 122.8 | 4 |
| Scratch first | 35.0 / 82.6 / 96.4 | 24.3 / 38.1 | 9.5 / 16.0 | 53.05 / 95.4 / 108.1 | 4 |
| Reverse | 35.05 / 80.7 / 88.4 | 24.3 / 38.5 | 9.7 / 15.0 | 53.7 / 88.0 / 109.2 | 2 |
| Forward | 31.7 / 78.4 / 85.4 | 24.25 / 38.4 | 9.6 / 15.1 | 52.4 / 85.6 / 91.2 | 1 |

Reverse order reduced the pooled parked p99 below 100 in this short run, with six misses against eleven for forward. Among the 380 parked pairs that started on the same processor class, the median paired difference in full search time was zero. For the largest edits in that subset reverse added a median 2.8 µs to preparation and 0.4 µs to the search. The pooled threshold warranted checking the complete service in a longer run with the counters removed.

[Programs](order/programs.csv) · [Workloads](order/workloads.csv) · [Clock distributions](order/buffers.csv) · [Paired changes](order/paired.csv)

## Release check

**Keep forward order in the service.** In a longer release comparison reverse order reduced parked misses from 36 to 22 but still missed the pooled target at 100.2 µs. It cleared only four individual parked p99s, regressed on all three parked resize workloads and raised warm misses from 101 to 149.

The [candidate patch](reverse.diff) only reverses the page range. Before means forward. After means reverse. The [regular client](release/idle/programs.csv) stayed identical across both hosts and both campaigns. Each pass measures 120 saves per seed after 12 warmups, with two seeds for every edit type. Six alternating warm tree orders give 1,440 samples per workload per host. The single parked order measures 240 per workload, making p99 the third slowest observation. The forward host ran first on CPython 725 and Blood and second on CPython 3,196. All measurements include the first complete answer in independent client storage. Every observation, including values equal to 100 µs and multi-millisecond delays, counts.

| Run | Post-close median / p95 / p99 | Misses | Workloads below 100 at p99 | Write p99 | Transaction p99 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Warm before | 18.3 / 32.5 / 87.0 | 101 | 7/9 | 152.3 | 196.1 |
| Warm after | 18.4 / 36.7 / 107.2 | 149 | 2/9 | 129.9 | 196.9 |
| Idle before | 40.4 / 74.9 / 108.4 | 36 | 1/9 | 369.5 | 437.7 |
| Idle after | 40.8 / 74.2 / 100.2 | 22 | 4/9 | 364.1 | 432.8 |

| Tree and edit | Warm p99 before → after | Parked p99 before → after | Parked misses before → after | Parked p95 after | Transaction p99 after idle |
| --- | ---: | ---: | ---: | ---: | ---: |
| CPython 725 hot | 68.1 → 117.1 | 131.0 → 83.5 | 7 → 1 | 69.8 | 398.8 |
| CPython 725 mixed | 67.8 → 101.9 | 141.0 → 102.9 | 5 → 3 | 75.5 | 445.3 |
| CPython 725 resize | 66.5 → 101.5 | 108.2 → 124.6 | 4 → 5 | 77.9 | 423.7 |
| CPython 3,196 hot | 129.1 → 101.0 | 100.9 → 86.1 | 4 → 2 | 75.0 | 401.3 |
| CPython 3,196 mixed | 108.0 → 85.5 | 104.2 → 81.8 | 4 → 0 | 75.4 | 439.7 |
| CPython 3,196 resize | 97.2 → 77.2 | 110.1 → 122.3 | 4 → 3 | 73.0 | 452.0 |
| Blood 6,228 hot | 63.6 → 108.5 | 106.5 → 120.9 | 3 → 4 | 63.9 | 450.8 |
| Blood 6,228 mixed | 68.8 → 119.4 | 100.6 → 92.9 | 3 → 1 | 70.9 | 403.9 |
| Blood 6,228 resize | 43.5 → 108.8 | 90.5 → 114.2 | 2 → 3 | 69.9 | 426.9 |

Parked misses by edit type changed from 14 to seven on hot edits, 12 to four on mixed edits and 10 to 11 on resizes. The 11 reverse-order resize misses covered all four file sizes and all three query sizes. Search timings on the two release builds are observations from this machine on this run. They do not establish a general effect of reversing the page order. The variability is visible even between the two diagnostic controls, which both visit alternating page pairs from the start.

[Warm clocks](release/warm/clocks.csv) · [Parked clocks](release/idle/clocks.csv) · [Warm pooled](release/warm/pooled.csv) · [Parked pooled](release/idle/pooled.csv) · [Interactive report generator](../../../tools/lab/b32view.md)
