# B32 · Cached writes while waiting for the service

[Commands](../../../tools/lab/README.md#b32-speculative-and-final-stores) · [Analysis](../../../tools/lab/b32stores.md) · [Prior deadline breakdown](../wakerev/README.md#where-the-deadline-passed)

**Keep streaming as the default.** Cached staging helped warm bursts. On the longer release run after idle it increased misses on the largest query from 8 to 19 in 720 searches. The candidate passed four of nine parked workloads, versus five for the control. See the [decision](../../../decisions/0032-postings.md#stores-during-client-staging).

## Choosing a copy policy

The service receives a request after a file save. It processes filesystem notifications, reads the changed file, checks both stamps, searches it and prepares a reply. While waiting, the client can copy its previous answer for that query into a cleared private output buffer. It stops staging at a chunk boundary once the reply is ready. The client then applies the service updates, chooses an offset that preserves more of the new copy and finishes every missing range. The first complete reply must match the expected count and bytes before a run is accepted.

The [diagnostic patch](stores.diff) compares four choices in one instrumented client against [one unchanged host binary](rotation/programs.csv). The client switches only the AVX2 store loop for eligible appends. Streaming uses non-temporal stores and a fence. Cached uses ordinary aligned stores. The source prefetch distance, 2 KiB threshold, 256-byte loop, alignment handling, tail copy and 8 KiB cancellation points are the same. Existing overwrites inside initialized output still use ordinary slice copies in every policy.

For each tree, edit type, seed and measured round, rotate the policy across four passes. Verify the schedule, payload length, live transfer, one reported change and no rescan. Warm runs include 2,160 measured requests per policy. After 250 ms idle there are 648 per policy, with only 72 in each workload. All statistics include slow samples. Times are µs, using nearest-rank percentiles. A miss means at least 100 µs from write return through ownership of the complete private answer. Transaction timing includes the save.

| Run | Cached vector writes | Post-close median / p95 / p99 | Misses | Transaction p99 |
|---|---|---:|---:|---:|
| Warm | Neither | 20.7 / 34.6 / 84.0 | 14 | 170.5 |
| Warm | Staging | 19.9 / 31.3 / 64.1 | 9 | 151.6 |
| Warm | Final appends | 20.4 / 33.8 / 71.5 | 11 | 157.0 |
| Warm | Both | 19.9 / 31.5 / 65.3 | 9 | 153.7 |
| Idle | Neither | 46.4 / 78.5 / 110.3 | 10 | 435.6 |
| Idle | Staging | 44.15 / 80.7 / 95.9 | 5 | 435.0 |
| Idle | Final appends | 46.65 / 85.0 / 102.1 | 7 | 417.8 |
| Idle | Both | 45.5 / 90.9 / 109.5 | 14 | 459.1 |

[Phase and volume data](rotation/stores.csv) · [Matched edits](rotation/paired.csv)

Cached staging alone gave the lowest pooled diagnostic p99 in both conditions. On the largest query, warm staging took a median 10.85 µs with cached writes versus 17.6 µs with streaming writes. Median final assembly took 1.2 versus 6.95 µs. The full answer arrived sooner on 676 of 720 matched warm edits. After idle, median staging increased from 31.2 to 33.7 µs and median final assembly decreased from 8.8 to 4.35 µs. The full answer arrived sooner on 126 of 216 matched edits. Staging overlaps the service and can end early. These medians do not add up to elapsed search time.

## Uninstrumented comparison

Intel Core i7-14650HX on Windows 10 Pro 19045, x86-64-v3 release. Prime uses registered queries, compatible in-place saves and retained readers with automatic notifications. No path hints, affinity changes, priority boosts or periodic keepalives. The ordinary reopen policy is still available for exclusive writers and atomic saves. The listener may poll during bursts. Check that it has parked before each idle save.

Use [the same independent service](release/warm/programs.csv) in each trial. Switch between the existing client and a candidate using cached stores only for movable-window staging. Each client has its own run. Alternate the first client by pass and tree, starting with the control on CPython 725. Include all six tree orders when warm and one pass in the parked run. For each pass, tree and edit type, run two seeds with 12 warmups and 120 measured saves per seed. Each workload has 1,440 warm and 240 parked observations per client. The parked p99 is the third slowest observation. [Parked programs](release/idle/programs.csv) · [Individual passes](release/passes.csv)

Before is the original streaming client. After is the [cached-staging candidate](client.diff).

| Run | Post-close median / p95 / p99 | Misses | Workloads below 100 at p99 | Write p99 | Transaction p99 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Warm before | 18.5 / 31.9 / 61.2 | 56 | 9/9 | 140.6 | 181.6 |
| Warm after | 17.5 / 29.0 / 57.7 | 37 | 9/9 | 111.2 | 152.8 |
| Idle before | 40.5 / 75.5 / 106.6 | 23 | 5/9 | 358.1 | 432.5 |
| Idle after | 39.5 / 77.4 / 102.8 | 25 | 4/9 | 354.1 | 426.5 |

| Tree and edit | Warm p99 before → after | Parked p99 before → after | Parked misses before → after | Parked p95 after | Transaction p99 after idle |
| --- | ---: | ---: | ---: | ---: | ---: |
| CPython 725 hot | 90.2 → 54.0 | 112.6 → 103.5 | 5 → 6 | 79.3 | 388.0 |
| CPython 725 mixed | 75.5 → 61.2 | 99.6 → 117.4 | 2 → 3 | 80.4 | 411.5 |
| CPython 725 resize | 82.5 → 60.3 | 91.1 → 88.7 | 2 → 1 | 78.3 | 428.9 |
| CPython 3,196 hot | 57.8 → 64.6 | 83.8 → 116.0 | 1 → 3 | 73.7 | 389.1 |
| CPython 3,196 mixed | 53.4 → 57.5 | 96.1 → 115.2 | 1 → 4 | 77.5 | 426.5 |
| CPython 3,196 resize | 53.8 → 63.0 | 117.9 → 102.8 | 4 → 4 | 82.5 | 460.9 |
| Blood 6,228 hot | 58.9 → 39.6 | 94.3 → 95.6 | 2 → 1 | 68.6 | 405.0 |
| Blood 6,228 mixed | 46.7 → 55.9 | 109.0 → 80.4 | 3 → 2 | 71.8 | 442.9 |
| Blood 6,228 resize | 43.4 → 45.7 | 116.4 → 92.7 | 3 → 1 | 72.4 | 431.0 |

[Warm pooled results](release/warm/pooled.csv) · [Parked pooled results](release/idle/pooled.csv) · [Warm workloads](release/warm/clocks.csv) · [Parked workloads](release/idle/clocks.csv)

The longest warm control write took 214.9 ms. The longest candidate write took 7.25 ms. Both are included. These runs cannot attribute write delays to a client policy applied after the save returns. A single parked pair per tree also limits how confidently the tails can be compared.

## Which answers changed?

| Pattern | Warm p99 before → after | Warm misses | Parked p99 before → after | Parked misses |
|---|---:|---:|---:|---:|
| Largest | 66.5 → 60.5 | 23 → 8 | 109.0 → 117.4 | 8 → 19 |
| Middle | 56.4 → 55.8 | 17 → 17 | 100.4 → 80.4 | 8 → 3 |
| Smallest | 55.0 → 51.5 | 16 → 12 | 92.7 → 79.3 | 7 → 3 |

The largest pattern improved its median in all 18 warm tree pairs and improved p95 in 14. After idle the median improved in all three trees while p95 got worse in all three. The smallest pattern never staged data. Its movement shows why improvements in pooled p99 alone cannot establish that the change helped.

## How much was copied?

| Run | Output MB | Staged MB | Kept MB | Replaced MB | Final assembly MB | Logical writes MB |
|---|---:|---:|---:|---:|---:|---:|
| Warm control | 2,190.607 | 1,842.021 | 1,521.725 | 320.296 | 668.882 | 2,510.903 |
| Warm candidate | 2,190.607 | 2,111.538 | 1,714.806 | 396.732 | 475.801 | 2,587.339 |
| Idle control | 365.101 | 325.898 | 268.473 | 57.424 | 96.628 | 422.526 |
| Idle candidate | 365.101 | 310.741 | 257.695 | 53.046 | 107.406 | 418.148 |

The warm client finished 193.08 MB less work after the updates but discarded 76.44 MB more speculative data. After idle it left 10.78 MB more for final assembly. These [logical byte totals](release/volumes.csv) exclude page updates, allocator moves, padding and cache effects. They do not measure memory bus traffic.

The byte oracle covered 11,232 measured diagnostic replies and 30,240 measured regular replies, plus warmups. The regular candidate passed all 11 IPC unit tests and 12 catalog integration tests. The alignment test compares cached and streaming appends with offsets 0 through 63. After removing the candidate, the code sections of both clients and both hosts matched the controls. Another 2,376 regular saves passed, and all three trees matched their reference bytes.
