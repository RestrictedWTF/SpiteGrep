# B14 · Adaptive event results

**One connection mode cleared both separate thresholds in both run orders.** Handler entry after a pause and a full copy during a burst each took under 100 µs at p95. The entire first search through copy after a pause missed in every workload.

[Main comparison](../README.md) · [Raw samples](edits.csv) · [Per-pass latency](passes.csv) · [All trees](service.csv) · [Phase means](phases.csv) · [Program hashes](programs.csv) · [Idle CPU](idle.csv)

## Independent service on i7-14650HX

All columns show p95 microseconds since final file close. The wake interval includes the client request, event signaling, scheduling and server dispatch to handler entry in a separate profiled run. View and copy use uninstrumented builds. View means a complete mapped reply. Copy includes transferring every result byte into a reusable vector owned by the client.

| Workload | Parked wake | Burst view | Burst copy | After pause view | After pause copy |
|---|---:|---:|---:|---:|---:|
| Hot file | **71.5** | 55.3 | **67.5** | 209.7 | 237.8 |
| Mixed files | **48.0** | 73.3 | **86.4** | 250.1 | 274.9 |
| Changing sizes | **72.5** | 80.8 | **92.5** | 204.1 | 232.7 |

Each column has 2,160 observations per workload across three trees. The first order measured 69.5 / 84.5 / 90.3 µs through copy in bursts and 71.5 / 54.5 / 83.4 µs for parked wake. The reversed order measured 66.3 / 91.3 / 92.5 µs through copy and 70.9 / 41.2 / 56.0 µs for wake. Across all 6,480 burst edits, 6,258 copies finished under 100 µs. An immediate repeat is excluded from each first-query distribution.

| Tree | Hot copy | Mixed copy | Resize copy |
|---|---:|---:|---:|
| CPython subset | 93.6 | 77.8 | 110.9 |
| Expanded CPython | 63.6 | 105.2 | 101.5 |
| Blood | 65.9 | 91.3 | 83.8 |

Three of nine individual cells exceeded the target. Half the mixed and resizing edits changed the requested answer. On just the changed-answer samples, burst copy p95 was 67.5 / 94.4 / 102.5 µs. With the burst client pinned to CPU 6 the pooled copy p95 was 64.8 / 90.2 / 92.7 µs. The main comparison used an unrestricted client.

## Waiting policy

The [original adaptive prototype](../polling/README.md) polled on the client after signaling a sleeping server. The final client tries to park immediately in that case. During bursts the server can poll for 600 µs and the client for 160 µs. Once parked they wait on paired events. The [quiet sample](idle.csv) recorded 899,438 server cycles and zero client cycles across five seconds. Both process CPU time deltas rounded to zero. Scheduled pipe liveness checks still run. This test excludes the cost of active polling during a burst.

Each paused run requests 2 ms before the write, with median measured pauses around 2.65 ms. Every measured paused request saw the server's sleep state and every measured unrestricted burst request saw the active state. The pause and write precede timing. Even after dispatch the service must drain notifications, read and verify files, update results and return control. The copy alone took 42–48 µs at p95 after the pause. The largest paused view took 13.25 ms.

Use the [B14 procedure](../../../tools/lab/README.md#b14), seeds 1403 and 1404, four server workers and the same oracle as the original campaign. The prototype and final runs are sequential experiments with the same schedule. Compare them as observations on this host. No affinity changes were made to unrelated processes.
