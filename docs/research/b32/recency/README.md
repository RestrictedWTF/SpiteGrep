# B32 · Choosing stores for a recently reused output buffer

[Decision](../../../decisions/0032-postings.md#recent-output-buffers) · [Client](../../../crates/ipc/src/lines.md#recent-output-buffers) · [Study design](../../../tools/lab/b32recency.md) · [Reproduction](../../../tools/lab/README.md#b32-recent-output-buffers)

**Keep adaptive staging experimental.** The paired test passed 9/9 warm and 6/9 parked workloads. The [rebuilt confirmation](#rebuilt-confirmation) passed 8/9 and 3/9. A pooled p99 below 100 µs in one run did not establish that each workload met the target. The default client continues to stream eligible writes.

## Which gaps favor cached staging?

The [earlier fixed policy trial](../stores/README.md) found that the largest query finished sooner in warm bursts but missed more deadlines after long pauses. Here we use the [same diagnostic programs](gaps/programs.csv) for a sweep of 2, 8, 32 and 64 ms between edits. The warm and 250 ms rows below come from the [earlier rotation](../stores/rotation/programs.csv). Use all four store combinations in separate passes with the selection rotating on each request. Compare the same scheduled edit across passes. The table isolates the speculative writes. Both sides use streaming stores on eligible final appends.

Times below are µs unless marked otherwise. The measured gap spans consecutive client send timestamps. That includes the preceding reply, the byte check, the pause and the new save. It approximates the time between staging decisions. A 2 ms requested sleep produces a longer interval. The client confirms a parked service before every save with a positive pause.

| Requested pause | Median gap with streaming | Largest reply staging median, streaming → cached | Full p95, streaming → cached | Cached faster on matched full replies |
|---|---:|---:|---:|---:|
| None | 87.1 | 17.6 → 10.85 | 40.2 → 33.3 | 676/720 |
| 2 ms | 2,994.4 | 25.7 → 25.1 | 74.0 → 68.4 | 121/216 |
| 8 ms | 8,973.3 | 30.2 → 30.75 | 83.3 → 89.0 | 119/216 |
| 32 ms | 32,973.45 | 30.7 → 33.6 | 87.0 → 90.7 | 117/216 |
| 64 ms | 64,967.6 | 30.9 → 33.9 | 86.7 → 92.4 | 125/216 |
| 250 ms | 250,830.7 | 31.2 → 33.7 | 82.2 → 88.2 | 126/216 |

For the largest warm reply, median staging decreased from 19.25 to 9.6 µs after the same query, 17.0 to 12.4 after the middle query and 16.0 to 11.0 after the smallest query. Requiring a repeated pattern would miss many useful opportunities. See [transitions and percentiles](gaps/intervals.csv) and [matched differences](gaps/pairs.csv).

## Policy and transition check

Record the integer address of the output allocation and a monotonic timestamp inside the preparation callback. Select cached staging if the same address returns on this channel within 600 µs. This threshold matches the listener's existing burst budget. The gap sweep separates sustained bursts from longer pauses but cannot locate an optimal threshold between them. An address match gives no assurance that the data are still cached or that the same allocation remains live. The client always writes a new private answer. Final appends, offsets, the limits on speculative work and the fixed-start interface are unchanged.

A [mixed replay](mixed/coverage.csv) interleaves the five positive pauses with unpaused saves on one connection per tree. Across 648 measured requests, the adaptive client selected cached staging on all 378 unpaused requests, including 261 where the pattern changed. It chose streaming on all 270 paused requests. These are branch decisions. Very small answers can bypass copying during staging altogether. The short replay verifies switching behavior. The separate uninstrumented comparisons below measure performance.

## Release comparison with one fixed service

Use the i7-14650HX, Windows 10 Pro 19045, all 24 logical processors eligible, ordinary priority and x86-64-v3 builds. No editor hints, affinity changes, priority boosts or periodic keepalives. The prime service uses automatic filesystem notifications, mapped postings and retained readers for compatible in-place saves. The default reopen policy remains available for editors that replace files. The existing polling windows remain bounded. Every timed request asks for one of three registered queries. Check the first full reply against the count and byte oracle after the application timer stops.

Before uses the original streaming client. After uses adaptive staging. Keep the [same host](release/warm/programs.csv) and alternate the first client by tree and pass. Warm results cover six permutations with 1,440 samples per workload. The [parked comparison](release/idle/programs.csv) covers one pass with 240 samples per workload after 250 ms idle. Each seed has twelve additional warmups. Post-close timing includes the full private answer. Transaction timing includes the write. P99 uses nearest rank. Equality at 100 µs counts as a miss.

| Run | Post-close median / p95 / p99 | Misses | Workloads below 100 at p99 | Write p99 | Transaction p99 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Warm before | 18.3 / 30.8 / 62.8 | 50 | 9/9 | 107.8 | 155.4 |
| Warm after | 17.2 / 28.9 / 52.8 | 27 | 9/9 | 132.1 | 163.8 |
| Idle before | 39.7 / 76.8 / 118.3 | 37 | 1/9 | 390.4 | 455.8 |
| Idle after | 40.4 / 74.2 / 96.9 | 18 | 6/9 | 378.1 | 440.4 |

| Tree and edit | Warm p99 before → after | Parked p99 before → after | Parked misses before → after | Parked p95 after | Transaction p99 after idle |
| --- | ---: | ---: | ---: | ---: | ---: |
| CPython 725 hot | 70.8 → 55.1 | 112.2 → 84.6 | 3 → 1 | 70.9 | 403.2 |
| CPython 725 mixed | 51.4 → 57.8 | 108.7 → 88.4 | 5 → 2 | 73.6 | 422.5 |
| CPython 725 resize | 49.3 → 54.8 | 132.2 → 128.4 | 6 → 4 | 79.1 | 411.6 |
| CPython 3,196 hot | 67.8 → 58.9 | 127.2 → 120.0 | 6 → 4 | 74.7 | 468.2 |
| CPython 3,196 mixed | 62.8 → 46.0 | 117.1 → 95.1 | 5 → 1 | 73.9 | 456.3 |
| CPython 3,196 resize | 48.7 → 60.7 | 92.3 → 98.2 | 1 → 2 | 74.7 | 433.0 |
| Blood 6,228 hot | 66.9 → 27.2 | 104.8 → 103.4 | 4 → 3 | 65.1 | 403.9 |
| Blood 6,228 mixed | 65.8 → 50.2 | 122.7 → 93.4 | 4 → 1 | 71.6 | 445.2 |
| Blood 6,228 resize | 73.8 → 45.7 | 140.9 → 89.7 | 3 → 0 | 73.0 | 490.5 |

[Warm clocks](release/warm/clocks.csv) · [Parked clocks](release/idle/clocks.csv) · [Per pass](release/passes.csv) · [Bytes](release/volumes.csv)

For the largest warm answer, the adaptive client had a lower median on all 18 tree pairs and a lower p95 on 17. Overall warm final assembly fell from 677.44 MB to 479.05 MB, but discarded speculative output grew from 312.73 MB to 396.02 MB. The increase in logical writes is a tradeoff. These figures exclude padding, page changes and cache effects. Warm save-through-reply p99 rose from 155.4 to 163.8 µs, including higher write latency.

With a 250 ms pause the adaptive branch should select the same streaming loop as the original. An improvement in this one parked comparison cannot be credited to switching stores. Each of the three trees individually had a pooled p99 below 100 µs, yet each missed the target on one edit pattern. The post-close median was higher for the adaptive client on every tree after idle.

## Rebuilt confirmation

Rebuild the service and adaptive client and repeat the release schedule without interleaving the control. The executable code sections were byte-identical to the paired adaptive run. The client file hash matched as well. No processor affinity controls or priority changes were used. Compare the [paired identities](release/warm/programs.csv) with the [rebuilt warm](verify/warm/programs.csv) and [parked](verify/idle/programs.csv) programs.

| Run | Measured saves | Post-close median / p95 / p99 (µs) | Misses | Workloads below 100 µs at p99 | Save through reply p99 (µs) |
|---|---:|---:|---:|---:|---:|
| Warm | 12,960 | 17.6 / 31.1 / 80.7 | 86 | 8/9 | 165.9 |
| After 250 ms idle | 2,160 | 39.5 / 78.1 / 106.5 | 33 | 3/9 | 488.1 |

| Tree and edit | Warm p99 (µs) | Warm misses | Parked p99 (µs) | Parked misses |
|---|---:|---:|---:|---:|
| CPython 725 hot | 73.7 | 12 | 124.0 | 6 |
| CPython 725 mixed | 57.9 | 8 | 91.9 | 1 |
| CPython 725 resize | 86.0 | 7 | 112.3 | 4 |
| CPython 3,196 hot | 87.2 | 11 | 108.4 | 5 |
| CPython 3,196 mixed | 83.1 | 9 | 97.2 | 1 |
| CPython 3,196 resize | 105.0 | 15 | 122.4 | 5 |
| Blood 6,228 hot | 67.6 | 8 | 91.9 | 2 |
| Blood 6,228 mixed | 69.7 | 10 | 103.8 | 5 |
| Blood 6,228 resize | 66.8 | 6 | 122.5 | 4 |

[Pooled clocks](verify/pooled.csv) · [Warm workloads](verify/warm/clocks.csv) · [Parked workloads](verify/idle/clocks.csv)

All three parked resize workloads missed the target. A warm workload can have up to 14 misses among 1,440 observations and still pass. Full CPython resize had 15. Each parked workload allows two misses among 240 observations. Keep every observation in the report, including the slowest calls.

The new measurements include 10,368 intermediate-gap observations, 648 mixed-pause observations, 30,240 paired release replies and 15,120 confirmation replies. Each of the 56,376 measured first replies passed the count and byte oracle. Warmups and previously published endpoint data are excluded from that total.

The [original experiment patch](policy.diff) preserves the measured source against `477ca34`. The current implementation requires the opt-in `experimental-staging` Cargo feature and was checked separately for correctness. The timings above describe the original experiment.
