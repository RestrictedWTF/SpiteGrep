# B32 · Preparing the archive when the watcher wakes

**Keep this opt-in.** After 250 ms idle, querying archive metadata on wake lowered pooled post-close p99 from 120.8 to 113.7 µs. Only one of nine workloads cleared 100 µs with the probe. Both modes passed all nine at p95. The first warm comparison and the repeat in reverse order both favored the unmodified read signal policy at p99.

[Implementation](../../../tools/catalog/src/live.md) · [Decision](../../../decisions/0032-postings.md#archive-metadata-on-wake) · [Reproduce](../../../tools/lab/README.md#b32-parked-preparation) · [Analysis](../../../tools/lab/b32gate.md)

## What the clocks include

Windows 10, i7-14650HX, 24 logical processors available, normal scheduling. No CPU selection, priority boost, editor hints or periodic search. Both configurations run the same [regular binaries](idle/programs.csv) with retained handles, read signals, [cached reader positions](../rank/README.md), an independent host and three registered patterns. The client requests one pattern after each in-place save. It validates counts and the first complete private answer byte for byte after stopping the clock. Both modes still read the saved file and apply the incremental update. Use the default reopening policy for incompatible editors.

The control is `signal`. The `prime` option can query file metadata on the immutable source archive after the parked listener gets one successful notification break. It discards the result. Active polls skip the operation. An eligible probe can overlap a write but can also delay a request that arrives while it is running.

All times are µs. Post-close runs from return of the write through the complete client copy. Save through reply starts before the write. Save alone ends when the file closes. Each percentile is computed from individual durations on that clock. A miss is at least 100 µs. All samples after the scheduled warmups count.

## After 250 ms idle

The listener reported itself parked before each save. There were 240 measurements per workload and arm, 80 per pattern. The third slowest response determines each workload's p99. The control ran first on CPython 725 and Blood. The probe ran first on CPython 3,196.

| Mode | Post-close median / p95 / p99 | Misses in 2,160 | Save p99 | Save through reply p99 | Max after close |
|---|---:|---:|---:|---:|---:|
| Control | 50.6 / 84.1 / 120.8 | 45 | 362.2 | 445.5 | 2,688.1 |
| Probe | 44.2 / 79.5 / 113.7 | 38 | 361.8 | 440.8 | 191.4 |

| Tree | Edit | Control p99 | Probe p99 | Misses control → probe | Probe save through reply p99 |
|---|---|---:|---:|---:|---:|
| CPython 725 | Hot | **94.7** | 119.0 | 2 → 6 | 452.5 |
| CPython 725 | Mixed | 251.1 | **91.1** | 9 → 2 | 435.8 |
| CPython 725 | Resize | 136.4 | 121.2 | 8 → 7 | 445.6 |
| CPython 3,196 | Hot | 100.3 | 112.8 | 3 → 3 | 399.0 |
| CPython 3,196 | Mixed | 136.1 | 126.0 | 7 → 5 | 448.3 |
| CPython 3,196 | Resize | **96.6** | 107.0 | 1 → 4 | 448.1 |
| Blood 6,228 | Hot | 119.9 | 112.4 | 4 → 3 | 398.2 |
| Blood 6,228 | Mixed | 120.4 | 112.5 | 8 → 4 | 454.8 |
| Blood 6,228 | Resize | 101.6 | 113.7 | 3 → 4 | 429.6 |

Five workload p99s improved. Each mixed workload improved. The hot file accounts for half of all edits, including some mixed and resizing edits. Its misses increased from 18 to 24. The largest input group fell from 16 to eight misses. Even the smallest answer pattern missed 11 times in 720 requests with the probe.

[Pooled](idle/pooled.csv) · [Workloads and clocks](idle/clocks.csv) · [File and query groups](idle/groups.csv) · [Raw paired observations](idle/idle1/)

## Warm release and reversed order

Both campaigns ran all six tree orders with alternating arms. The repeat swapped which arm ran first within every pair. Each campaign contains 1,440 observations per workload and arm. The combined rows pool raw samples before taking percentiles.

| Campaign | Mode | Post-close median / p95 / p99 | Misses | Workloads below 100 at p99 | Save through reply p99 |
|---|---|---:|---:|---:|---:|
| Original | Control | 18.9 / 32.3 / 93.1 | 112 | 7/9 | 189.1 |
| Original | Probe | 18.5 / 32.2 / 104.6 | 142 | 4/9 | 188.3 |
| Reversed | Control | 18.7 / 31.8 / 74.8 | 73 | 9/9 | 178.9 |
| Reversed | Probe | 18.8 / 33.8 / 85.9 | 93 | 8/9 | 193.9 |
| Combined | Control | 18.8 / 32.1 / 82.4 | 185 | 9/9 | 183.9 |
| Combined | Probe | 18.6 / 33.1 / 95.5 | 235 | 7/9 | 192.4 |

Ordering matters. Across both runs when executed first, the control and probe had p99s of 93.2 and 84.2 µs. When executed second they measured 71.1 and 104.6 µs. The largest write took 62.3027 ms in the reversed control. The original probe had a 36.2345 ms write. Both remain in the distributions. The separate [warm trace](burst/events.csv) recorded zero wake callbacks or probes in 2,160 measured requests per mode. Regular builds omit these counters, so the warm difference cannot be attributed to specific probe calls.

[Original](warm/pooled.csv) · [Reversed](reverse/pooled.csv) · [Position within the pair and combined times](order.csv)

## Diagnostic builds

After idle the [shorter trace](phases/latency.csv) measured 648 requests per arm. Each of the nine workloads has only 72 samples, so its p99 is its maximum. Pooled p99 fell from 107.1 to 97.6 µs and passes rose from 2/9 to 6/9. Save through reply p99 rose from 431.6 to 446.0 µs. The longer release results above take precedence.

Of 646 requests with a qualifying parked break, 630 ran the probe. Every attempt succeeded. Median probe duration was 10.8 µs and p99 was 26.4 µs. In 13 requests part of the probe ran after close. Median post-dispatch file work fell from 28.6 to 21.2 µs. Median data transfer barely moved, from 16.2 to 16.25 µs. The remaining file work fell from 12.4 to 4.7 µs. This does not isolate a particular Windows cache.

The five late replies with the probe policy break down as follows.

- Two had no probe. Preparation finished 37.1 and 33.9 µs after close. Dispatch took 38.7 and 35.1 µs.
- One spent 101.2 µs transferring an 8,041-byte file.
- One spent 76.3 µs in refresh work outside draining and loading.
- One finished preparation 76.0 µs before close and still took 77.8 µs to enter the handler.

From host publication to client completion each of the five took under 3 µs. An earlier dispatch timestamp on the client would distinguish stalls before submission from a slow host handoff. The current measurements cannot separate those causes.

[Events](phases/events.csv) · [Breakdown](phases/breakdown.csv) · [Individual misses in ns](phases/misses.csv) · [Processor groups](phases/groups.csv) · [Diagnostic binaries](phases/programs.csv)
