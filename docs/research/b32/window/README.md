# B32 · Copying a complete result at a movable offset

[API](../../../crates/ipc/src/lines.md#owned-replies-with-a-movable-start) · [Decision](../../../decisions/0032-postings.md#choosing-where-a-private-answer-begins) · [Collector](../../../tools/lab/b32window.md) · [Reproduction](../../../tools/lab/README.md#b32-owned-results)

## What changes

A length change near the first result can displace every later byte. The client now has an optional way to keep the unchanged suffix in place. It writes a fresh speculative copy into its own allocation during the request. Once the host reports the changed blocks, the client chooses the start position that keeps more bytes from the current request. It fills gaps and returns a single contiguous private slice. Discard the service state and the reply still owns its data. The ordinary fixed-start vector remains available.

Each timed call starts with no usable bytes in the output. Reuse of a scratch allocation and the per-pattern pages is allowed. The full timer starts after the save closes and includes sending the request, notification handling, loading and comparing file bytes, incremental search, updating the client pages, choosing the offset and finishing every byte. The new path may initialize 1,024 bytes of prefix space. This work is timed and excluded from the output byte counts. Final assembly bytes equal output length minus staged bytes reusable at their final addresses. They exclude allocator moves, padding, separate page updates and cache effects.

All tests here use one independent host on the i7-14650HX, three registered patterns, retained readers for compatible in-place saves, no editor hints, normal scheduling and all 24 logical CPUs eligible. No priority changes, pinning or periodic wakeups. A 600 µs polling budget after a request lets a busy server avoid parking between rapid edits. Keep the [default reopen policy](../README.md#file-sharing-and-atomic-saves) for editors using atomic replacement. Each warm comparison uses six paired passes, all tree permutations, alternating first position by pass and tree. That yields 1,440 measured calls per workload for each policy, 480 per pattern. Each answer must pass the independent hit count and byte oracle on its first attempt.

## Warm pilot

The [pilot](pilot/edits.csv) used a separate scratch checkout with the [read preparation patches](../prepare/README.md) compiled in and all their switches disabled. The [driver patch](driver.diff) selects the window by environment variable. Both clients report overlap in the raw rows. See [program identities](pilot/programs.csv), [traffic](pilot/traffic.csv) and [copies](pilot/copies.csv). This is a separate experiment from the regular release.

| Copy | Median / p95 / p99 µs | Misses / 12,960 | Workloads below 100 µs p99 | Final assembly bytes |
|---|---:|---:|---:|---:|
| Fixed | 20.3 / 44.8 / 88.2 | 89 | 8/9 | 831,646,561 |
| Movable | 19.5 / 39.5 / 79.8 | 65 | 9/9 | 636,358,055 |

Both variants produced 2,190,607,128 bytes. The clearest change was on Blood. The largest query's median fell from 30.3 to 18.65 µs and its p99 from 93.7 to 71.9 µs. The remaining copy dropped from 320.63 MB to 120.21 MB for that query. The two CPython trees needed slightly more assembly traffic with the movable start. The relative timing of staging and publication can change the amount available to retain. Some individual workload percentiles regressed. A single nine-case pass does not establish a sustained latency guarantee.

## Instrumented comparison after 250 ms idle

This pair uses the same code as the pilot, with phases enabled and the experimental read signal turned on for both settings. The metadata and buffer-write switches are disabled. Both use ordinary cache hints. Before each save the client slept for 250 ms and checked that the service advertised a parked wait. Run order was Blood window first, full CPython fixed first and CPython subset window first. The two policies used [identical binaries](trace/programs.csv) in separate processes. The host recorded 308 signal breaks per process with no failed arms.

| Policy | Median / p95 / p99 µs | Misses / 648 | Final assembly bytes | Final assembly p99 µs | Save through reply p99 µs |
|---|---:|---:|---:|---:|---:|
| Fixed | 52.3 / 94.1 / 127.2 | 27 | 38,565,117 | 39.8 | 478.8 |
| Movable | 51.1 / 97.7 / 129.9 | 28 | 25,785,259 | 32.3 | 525.1 |

Neither policy passed a single workload after idle. Per-workload p99 is the maximum of 72 samples here. Among the 216 large replies per policy the median time between applying the response and finishing the copy fell from 9.15 to 4.2 µs. The 72 large Blood replies account for most of the savings. They needed 17,673,395 and 4,592,171 final assembly bytes respectively. Their median finish time went from 16.6 to 2.15 µs and full p99 from 174.4 to 143.8 µs.

The full CPython tree had 5 misses on fixed and 12 on movable across its 216 replies. The smaller subset went from 10 to 4. Blood had 12 for both. There were 117 and 121 entries on efficiency cores. Of these, 20 and 19 missed the deadline. Scheduling and file-read tails varied between runs. The reduced final write volume alone did not buy a consistent end-to-end improvement after idle. Keep both client options. See [copies](trace/copies.csv), [cases](trace/latency.csv), [groups](trace/groups.csv), [phase timings](trace/segments.csv), [fixed traces](trace/idlefixedtrace/) and [movable traces](trace/idlewindowtrace/).

## Regular release

**All nine warm workloads cleared 100 µs at p99 with the movable copy.** The fixed vector cleared eight. The [regular binaries](regular/programs.csv) exclude the optional read signal, early metadata query and diagnostic instrumentation. Use the window and overlap arm names respectively. All time columns are µs. The 12,960 requests per policy cover six paired passes. See [every query](regular/edits.csv), [bytes](regular/traffic.csv) and [pooled results](regular/copies.csv).

| Tree | Edit | Fixed p99 | Movable median / p95 / p99 | Fixed misses | Movable misses |
|---|---|---:|---:|---:|---:|
| CPython 725 | Hot | 69.1 | 21.7 / 41.2 / 87.8 | 4 | 11 |
| CPython 725 | Mixed | 82.6 | 19.9 / 43.4 / 75.8 | 8 | 4 |
| CPython 725 | Resize | 64.8 | 20.0 / 44.7 / 91.1 | 5 | 11 |
| CPython 3,196 | Hot | 89.3 | 22.7 / 38.6 / 77.2 | 11 | 7 |
| CPython 3,196 | Mixed | 73.2 | 20.4 / 37.7 / 77.6 | 7 | 5 |
| CPython 3,196 | Resize | 107.8 | 20.4 / 41.3 / 81.0 | 17 | 10 |
| Blood 6,228 | Hot | 76.2 | 16.4 / 29.1 / 75.9 | 10 | 4 |
| Blood 6,228 | Mixed | 74.5 | 17.0 / 41.5 / 87.1 | 6 | 9 |
| Blood 6,228 | Resize | 88.2 | 17.1 / 42.4 / 89.5 | 12 | 10 |

The pooled median / p95 / p99 went from 20.1 / 42.8 / 81.7 to 19.5 / 40.4 / 80.3. Misses dropped from 80 to 71. Five individual p99 values increased. Each workload combines three patterns. Split into 480 samples per pattern and four of the 27 movable cases exceeded the target. These were Blood mixed pattern 2 at 111.6, Blood resize pattern 1 at 112.5, small CPython hot pattern 0 at 100.3 and small CPython resize pattern 0 at 114.7. The slowest movable response took 315.4 µs.

Both clients produced 2,190,607,128 answer bytes. The fixed client wrote 833,695,318 bytes after staging and the new one wrote 637,308,202, a 23.6% reduction in this part of the copy. The difference is concentrated on the largest Blood query. There, final assembly fell from 321.18 to 121.23 MB and median full latency from 30.3 to 18.9 µs. The new method costs extra work when shifts do not help. It is opt-in. This experiment uses a warm service and does not establish the 250 ms idle target.

## Regular release after 250 ms idle

**Zero of nine workloads passed with either policy.** This longer idle run uses the [same program hashes](parked/programs.csv) as the regular warm trial. There is no experimental read signal or phase instrumentation. The client checked the parked state before each save. Each arm kept 240 measurements per workload, including 80 per pattern, after excluding the scheduled warmups. The third slowest answer sets each workload's p99. The table uses µs.

Run the smaller CPython subset with fixed first, full CPython with movable first, then Blood with fixed first. Background activity varied. The first small-tree fixed run included a repository commit and push. There were no CPU restrictions or priority changes. No timings were dropped. These measurements start after close and end at complete private ownership. The earlier instrumented trials also measure from save start. See [all replies](parked/idle1/), [per-pattern timing](parked/edits.csv), [copy accounting](parked/copies.csv) and [traffic](parked/traffic.csv).

| Tree | Edit | Fixed p99 | Movable median / p95 / p99 | Fixed misses | Movable misses |
|---|---|---:|---:|---:|---:|
| CPython 725 | Hot | 168.0 | 48.9 / 111.4 / 150.3 | 25 | 25 |
| CPython 725 | Mixed | 141.5 | 51.65 / 127.9 / 148.3 | 14 | 22 |
| CPython 725 | Resize | 168.3 | 50.25 / 119.9 / 173.5 | 13 | 24 |
| CPython 3,196 | Hot | 174.8 | 50.25 / 114.7 / 167.9 | 30 | 21 |
| CPython 3,196 | Mixed | 167.4 | 51.25 / 116.9 / 159.6 | 16 | 23 |
| CPython 3,196 | Resize | 162.6 | 50.3 / 125.7 / 145.1 | 22 | 27 |
| Blood 6,228 | Hot | 165.6 | 42.15 / 109.7 / 163.9 | 26 | 23 |
| Blood 6,228 | Mixed | 162.3 | 48.2 / 124.3 / 151.0 | 27 | 20 |
| Blood 6,228 | Resize | 149.2 | 47.75 / 117.9 / 170.4 | 27 | 19 |

The pooled median / p95 / p99 was 49.9 / 119.7 / 164.7 for fixed and 49.2 / 117.9 / 162.2 for movable. Total misses were 200 and 204 out of 2,160 respectively. Final assembly fell from 117,785,140 to 82,485,100 bytes for the same 365,101,188 answer bytes. Blood improved from 80 to 62 misses. The two CPython trees together rose from 120 to 142.

Pattern 2 produced only 303,360 bytes across 720 requests in each arm, with zero staging. Its p99 was 163.0 and 163.9 µs. The largest pattern reached 162.6 µs for both arms even though the movable copy cut its remaining writes from 99.25 MB to 64.19 MB. This comparison cannot attribute the delays to one phase. It does show that cutting large-result copy work alone leaves a similar tail on small answers. Future tests should keep the small pattern as a control for service wakeup and file refresh changes.
