# B32 · Remembering document positions in the watcher

[Implementation](../../../tools/catalog/src/live.md#reader-positions) · [Regression tests](../../../tools/catalog/tests/answers.md) · [Paired runner](../../../tools/lab/b32pair.md) · [Reproduction](../../../tools/lab/README.md#b32-paired-hosts)

## What changed

The service used to search the current document names and saved archive names twice on a typical notified edit, once during prefetch and again at refresh. The eight reusable readers now remember the exact file name and both positions. Changes in membership discard these positions. Each query still reads and compares every byte of each changed file. This optimization does not rely on the [archive metadata experiment](../reader/README.md).

Both sides use the independent host, retained readers, optional NTFS signals, three registered patterns and a complete private reply. The client, taken from 3cd1829, is identical in both arms. It checks counts and exact first reply bytes on every call. The measurement includes the time to create the client's complete contiguous result. The timer starts before the write for the longer clock. Windows scheduled both processes on the i7-14650HX without affinity, priority settings, editor hints or scheduled keepalive.

## Results

All times are µs. The longer warm campaign uses six passes covering each tree order. The parked comparison uses one pass per tree after 250 ms idle, with 36 measured rounds per seed and workload. The client verifies park before the save. Each warm workload has 1,440 observations and each parked workload has 72. At 72 samples p99 is the slowest observation. Do not infer a stable tail from a single short pass.

| Run | Requests | Post-close median / p95 / p99 | Misses | Workloads below 100 at p99 | Save through reply p99 |
|---|---:|---:|---:|---:|---:|
| Warm control | 12,960 | 19.0 / 32.0 / 84.8 | 93 | 6/9 | 170.2 |
| Warm cached positions | 12,960 | 18.8 / 32.1 / 87.6 | 90 | 7/9 | 176.6 |
| Parked control | 648 | 50.8 / 84.6 / 116.0 | 15 | 2/9 | 441.5 |
| Parked cached positions | 648 | 49.75 / 84.7 / 114.4 | 13 | 2/9 | 445.7 |

**The position cache removes repeated lookups. The data show little change in overall latency.** Warm pooled p99 rose by 2.8 µs while the number of misses fell by three. The worst warm write reached 26.3094 ms in the new arm. It stays in the longer-clock distribution. The parked control includes a 925.6 µs post-close observation. Both builds passed only the hot and resize cases of CPython 3,196 at parked p99. The Blood resize p95 reached 100.1 µs with cached positions. The service still needs work after idle.

[Warm workloads](warm/clocks.csv) · [Warm pooled](warm/pooled.csv) · [Warm binaries](warm/programs.csv) · [Parked workloads](idle/clocks.csv) · [Parked pooled](idle/pooled.csv) · [Parked binaries](idle/programs.csv) · [Raw warm runs](warm/) · [Raw parked runs](idle/)
