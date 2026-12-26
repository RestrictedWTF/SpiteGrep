# B32 · Independent service dispatch

[Original B32 report](../README.md) · [Decision](../../../decisions/0032-postings.md#watcher-polling) · [Methods](../../../tools/lab/b32trace.md) · [Commands](../../../tools/lab/README.md#b32-dispatch) · [Binary hashes](programs.csv)

On the i7-14650HX, directly polling pending directory requests during the overlap channel's existing active wait brought pooled warm p99 from 98.2 to 88.6 µs. **Six of nine individual workloads passed.** The three cases on the 3,196-file tree were still 5.3–7.4 µs over the target. A pooled pass cannot establish a per-workload guarantee.

These are real file saves, automatic notifications, three registered expressions, an independent process and a complete private reply. The timer begins at file close. Both processes ran at normal priority with all 24 logical CPUs eligible. No editor hint, priority adjustment or affinity selection. The client verifies every byte against the original fixtures. Both arms use the optional retained readers. Check [atomic replacement compatibility](../README.md#file-sharing-and-atomic-saves) before using that option.

## Warm release comparison

Run six passes with all six permutations of tree order, alternating binary order by tree position and pass. Use 1,440 measured calls per workload per arm. The two trees labeled CPython are the 725-file subset and the full 3,196-file fixture. Times are µs. See [per-query results](edits.csv) and [payload totals](traffic.csv). The paired series are pollbefore and pollafter.

| Tree | Save | Control p99 | Direct poll median / p95 / p99 | Control misses | Direct misses |
|---|---|---:|---:|---:|---:|
| CPython 725 | Hot | 75.9 | 22.95 / 36.0 / 81.3 | 8 | 11 |
| CPython 725 | Mixed | 100.4 | 21.1 / 45.5 / 85.3 | 15 | 13 |
| CPython 725 | Resize | 84.6 | 20.8 / 42.0 / 78.8 | 11 | 8 |
| CPython 3,196 | Hot | 111.1 | 23.85 / 39.4 / 105.3 | 18 | 15 |
| CPython 3,196 | Mixed | 117.9 | 21.3 / 44.5 / 106.4 | 19 | 18 |
| CPython 3,196 | Resize | 101.1 | 21.0 / 47.4 / 107.4 | 15 | 17 |
| Blood 6,228 | Hot | 83.9 | 17.7 / 37.1 / 63.3 | 11 | 9 |
| Blood 6,228 | Mixed | 94.8 | 17.9 / 44.2 / 69.8 | 11 | 4 |
| Blood 6,228 | Resize | 102.9 | 17.8 / 42.2 / 64.9 | 16 | 8 |

Direct polling lowered every workload median. Across 12,960 requests per arm the control had 124 misses and direct polling had 103. Two workloads had higher p99 after the change. The control passed four workloads. Run-to-run variation near the cutoff remains material.

## How we chose the polling method

Earlier code checked only the shared request word during the 600 µs active wait. A parked service woke on directory events, but a busy one left them queued until the next query. In an initial experiment the loop issued a zero-time Windows wait on the extra event handles at 8 µs intervals. On a single known modification the service issued bounded cache hints on the archived source and a reusable read buffer. The host still reread the file when the request arrived. An event can arrive while a write is incomplete.

The separate event-probe release comparison (before and after) reduced pooled median from 26.6 to 21.6 µs, but p99 rose from 118.8 to 120.4 µs and misses increased from 198 to 201. It passed one workload. The [experimental patch](event-probe.diff) preserves that approach. The selected version checks existing overlapped requests directly in an opt-in idle callback, eliminating the additional event wait syscall. Polling stops after useful activity or when the existing time budget expires. With no more requests the service parks.

## Tracing two processes

[All phase percentiles](stages.csv) · [Trace summaries](latency.csv) · [Clock](../../../tools/catalog/src/timeline.md)

These instrumented samples compare the original handler with the **event probe prototype**. Each measured step has a client and a server record joined by sequence. There were 2,160 saves per warm arm and 648 per idle arm. The prototype order was reversed across the three trees after idle. No event probe runs in the selected version. The trace measurements include observer overhead. The original active-wait loop recorded no completed callback during a warm save. The probe recorded 2,130. After 250 ms idle the respective counts were 544 and 557 out of 648. Callbacks can also refill an older request. Use the last collection in the current save interval as a timing marker.

| Metric | Warm control | Warm probe | Idle control | Idle probe |
|---|---:|---:|---:|---:|
| Drain median | 5.6 | 0.5 | 1.1 | 1.1 |
| File load median | 13.8 | 13.9 | 29.65 | 25.6 |
| Remaining refresh median | 4.4 | 4.4 | 14.8 | 7.25 |
| Dispatch p99 | 74.1 | 62.4 | 84.1 | 64.0 |
| Complete reply median | 28.0 | 22.8 | 63.2 | 52.1 |
| Complete reply p99 | 139.3 | 113.8 | 169.2 | 192.5 |
| Start of save to complete reply p99 | 246.6 | 234.5 | 520.1 | 558.7 |
| Misses after close | 50 | 32 | 87 | 59 |

Starting preparation during a write can shift work across file close. Median save-to-reply time in the idle run was 278.0 µs with the control and 279.25 µs with the prototype. The faster post-close median did not translate to a faster complete median including the save. The prototype's smaller miss count also did not guarantee a lower p99. Do not attribute a scheduling pause to one kernel or function solely from these wall times.

## Independent service after 250 ms idle

**Zero of nine workloads cleared 100 µs p99.** Across the 2,160 requests, median / p95 / p99 changed from 62.3 / 132.1 / 179.1 µs to 51.8 / 123.7 / 171.4 µs. The number of requests taking at least 100 µs fell from 290 to 250. Five individual p99s increased. These were separate runs of [the original B32 release](../idleservice/) and the selected release on the same machine. They show the range of observed behavior and cannot isolate the effect of polling.

The client checked that the service was asleep before each save. Each case used seeds 1901 and 1902 with 12 warmups and 120 measured edits per seed. At 240 samples the nearest-rank p99 is the third slowest observation. As in the warm test, each timing covers file close to the end of the private copy, with retained readers. Raw rows are linked by tree.

| Tree | Save | Earlier p99 | Direct poll median / p95 / p99 (µs) | Earlier misses | Direct misses |
|---|---|---:|---:|---:|---:|
| [CPython 725](idleafter/python-overlap.csv) | Hot | 169.7 | 50.15 / 116.9 / 235.8 | 36 | 21 |
| CPython 725 | Mixed | 170.0 | 52.9 / 128.8 / 178.8 | 31 | 28 |
| CPython 725 | Resize | 186.7 | 54.4 / 121.6 / 155.2 | 38 | 31 |
| [CPython 3,196](idleafter/cpython-overlap.csv) | Hot | 162.0 | 51.65 / 124.7 / 171.4 | 44 | 36 |
| CPython 3,196 | Mixed | 162.3 | 52.8 / 119.4 / 197.8 | 26 | 29 |
| CPython 3,196 | Resize | 266.5 | 51.4 / 107.6 / 130.3 | 32 | 15 |
| [Blood 6,228](idleafter/blood-overlap.csv) | Hot | 179.1 | 49.25 / 134.0 / 174.7 | 20 | 38 |
| Blood 6,228 | Mixed | 164.4 | 52.0 / 122.4 / 154.7 | 34 | 25 |
| Blood 6,228 | Resize | 155.5 | 51.75 / 133.3 / 158.7 | 29 | 27 |
