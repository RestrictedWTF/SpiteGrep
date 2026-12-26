# B32 · Moving read work out of the request

[Prior evidence](../notify/README.md#profiling-the-save-and-reply-together) · [Method](../../../tools/lab/b32reader.md) · [Commands](../../../tools/lab/README.md#b32-file-read-experiments)

These are instrumented trials on CPython 3,196 under Windows 10 on the i7-14650HX. Each run has 216 measured first replies, with three edit types, two seeds and 36 rounds per seed after 12 warmups. Pooled p99 is the third slowest reply. All arms check that the listener parked after 250 ms idle, save the file without providing a path hint, request one of three registered patterns and verify the complete private copy against the byte oracle. Both clocks include the entire reply. No affinity changes, priority boosts or scheduled keepalive. All times below are µs.

## Independent reader

**Reject this arrangement.** A worker produced a verified candidate in time for only 12 of 216 requests. All 12 matched the normal read byte for byte. Only one of those 12 was late at the full reply boundary. Even if accepting those candidates cost nothing and fixed that miss, the other 35 misses would remain in the recorded sample.

The [prototype](worker/worker.diff) sends an affected path, file identity, request generation and reusable scratch allocation to one parked background thread. It keeps a separate reader and read signal per file, up to eight files. It checks identity on open, requests a read oplock, reads up to the previous length plus 4 KiB, verifies the length and checks for a break. On the listener, only a ready answer from the expected generation, file and path with a matching stamp and an outstanding signal can enter the shadow comparison. The listener never joins a late job on the request path. The worker is joined on shutdown. This is a short-lived lab experiment with compatible local writers. No early result supplied any query bytes. The unused reuse switch is untested. Twelve matched samples cannot prove general freshness.

| Mode | Post-close median / p95 / p99 | Misses | Save p99 | Save through reply p99 |
|---|---:|---:|---:|---:|
| Shadow worker | 59.8 / 193.4 / 291.5 | 36 | 594.5 | 757.4 |
| Control | 53.1 / 95.8 / 122.1 | 9 | 371.1 | 464.7 |

Of 198 jobs sent, 172 had no result when the listener checked, 14 were rejected and 12 were verified. No job was issued in the remaining 18 requests. The helper interval is available for only 26 completed jobs, so its median of 193.35 µs is conditional. The ordinary post-close file read reached 206.3 µs at p99 with the helper versus 59.5 µs without it. Time outside the transfer within the file step reached 180.7 versus 20.2 µs. This does not identify a specific kernel lock or prove the cause of a long save. It rules out treating a separate thread as sufficient isolation.

[Results](worker/results.csv) · [Stages](worker/stages.csv) · [Shadow](worker/idleshadowtrace/) · [Control](worker/idlecontroltrace/) · [Binaries](worker/programs.csv)

## Warming the read path on the immutable archive

This [second build](prime/prime.diff) synchronously touches the archived source during notification processing. It leaves the edited file to the ordinary post-request read. The control issues only the usual cache hints for mapped source and scratch bytes. Stamp queries metadata on the open archive handle. Page and copy read the archived file's prefix into the reusable scratch allocation. Page caps the prefix at 4 KiB. Copy caps it at 256 KiB. Both also clamp to the source and scratch lengths. The normal read overwrites the scratch bytes, verifies the file stamps and compares the entire new content. No extra saved bytes are trusted.

| CPython 3,196 | Post-close median / p95 / p99 | Misses | File read median / p99 | Save p99 | Save through reply p99 |
|---|---:|---:|---:|---:|---:|
| Directory and read signals | 55.65 / 96.2 / 140.9 | 10 | 29.1 / 60.1 | 363.6 | 430.2 |
| Page | 48.7 / 114.1 / 136.9 | 15 | 23.35 / 73.2 | 347.0 | 435.5 |
| Stamp | 48.05 / 86.5 / 127.6 | 6 | 21.5 / 50.6 | 347.7 | 424.4 |
| Copy | 47.2 / 85.0 / 126.7 | 4 | 23.05 / 51.1 | 353.0 | 429.5 |

The stamp arm lowered median file work outside transfer from 12.35 to 4.7 µs. Its median preparation time increased from 15.8 to 27.75 µs. The copy arm lowered median transfer from 16.9 to 13.7 µs, with median preparation of 28.25 µs. Any synchronous preparation can still run across file close. The worker and archive pilots used separate controls and binary pairs.

[CPython results](prime/results.csv) · [Pilot phases](prime/pilot-stages.csv) · [Programs](prime/programs.csv) · [Page trial](prime/idlepagetrace/)

## Three-tree follow-up

**The metadata query is worth a longer release comparison.** It had the lowest pooled post-close p99 and fewest deadline misses. It also increased Blood's post-close p99 from 94.0 to 114.8 µs. None of the experiments cleared all nine workloads.

The follow-up takes the CPython 3,196 trial above once and adds CPython 725 and Blood using the same binary pair. Each row now has 648 measured requests. There are 72 per individual workload, so each workload p99 is the maximum. The analysis excludes the page variant. The remaining three variants were chosen after seeing the pilot. The two new trees add evidence, and the pilot portion contributes no independent replication.

| Variant | Early callbacks | Post-close median / p95 / p99 | Misses | Workloads below 100 at p99 | Save p99 | Save through reply p99 |
|---|---:|---:|---:|---:|---:|---:|
| Control | 624 | 52.5 / 91.5 / 135.0 | 15 | 2/9 | 363.6 | 426.8 |
| Stamp | 629 | 45.95 / 78.4 / 101.7 | 9 | 5/9 | 353.8 | 423.9 |
| Copy | 638 | 46.6 / 81.7 / 118.9 | 13 | 3/9 | 362.5 | 439.6 |

The stamp query succeeded on 627 measured requests. Median post-dispatch file work dropped from 28.5 to 21.0 µs while the median transfer moved from 16.05 to 15.95 µs. An extra query may warm the common metadata path, but these clocks do not identify which cache or code accounts for the difference. Processor class at service entry was similar, with 176 efficiency-core entries in the control and 174 for stamp. Copy read an additional 70,235,077 archive bytes during measured requests. It reduced the median live transfer to 13.1 µs at the expense of more total traffic. Its save-through-reply p99 increased.

[Aggregate times](prime/combined.csv) · [By workload](prime/latency.csv) · [Stages](prime/stages.csv) · [CPU groups](prime/groups.csv) · [Control](prime/idlecontroltrace/) · [Metadata](prime/idlestamptrace/) · [Archive bytes](prime/idlecopytrace/)

## Regular release

**Keep archive priming experimental.** The metadata arm reduced idle misses by 16 but increased warm misses by 27. Three of nine parked p99s cleared 100 µs. Both modes passed all nine parked p95s. A sustained p99 win would need an improvement on the larger CPython tree too.

This separate comparison runs the archived 3cd1829 host plus [prime.diff](prime/prime.diff) without phase instrumentation. Both sides have identical executable hashes for host and client. The [settings](release/idle/settings.csv) differ only in whether the metadata query is enabled. Neither side contains the [recent name lookup change](../rank/README.md). Both use optional read signals, the same complete first-answer checks and retained readers. Warm covers all six tree orders. Idle covers one pass of 240 measured saves per workload, 80 per pattern. The directory and signal control from the [previous study](../clocks/README.md) is a different run.

| Run | Requests | Median / p95 / p99 after close | Misses | Workloads below 100 at p99 | Save through reply p99 |
|---|---:|---:|---:|---:|---:|
| Warm control | 12,960 | 19.0 / 33.1 / 98.0 | 123 | 5/9 | 197.1 |
| Warm metadata | 12,960 | 19.1 / 33.6 / 104.8 | 150 | 3/9 | 216.2 |
| Parked control | 2,160 | 51.7 / 85.4 / 118.4 | 46 | 0/9 | 439.2 |
| Parked metadata | 2,160 | 43.9 / 78.6 / 110.3 | 30 | 3/9 | 437.7 |

| Tree | Parked control p99 | Parked metadata p99 | Control misses | Metadata misses | Metadata hot / mixed / resize p99 |
|---|---:|---:|---:|---:|---:|
| CPython 725 | 120.6 | 98.1 | 20 | 7 | 120.0 / 86.4 / 111.7 |
| CPython 3,196 | 124.1 | 124.8 | 15 | 18 | 113.4 / 166.6 / 124.8 |
| Blood 6,228 | 107.6 | 94.6 | 11 | 5 | 104.6 / 91.1 / 95.4 |

The control had a 43.0854 ms warm write and a 2.9051 ms parked post-close response. Both are included. The warm probe is eligible on a single changed path with an existing buffer and no pending client request. It can run during a rapid burst. The pilot used instrumented hosts with a much smaller sample. In the regular release there is no per-request record of whether the probe ran. The observed warm regression cannot be attributed to any one operation from these timings alone.

[Warm observations](release/warm/) · [Warm clocks](release/warm/clocks.csv) · [Warm pooled](release/warm/pooled.csv) · [Parked observations](release/idle/) · [Parked clocks](release/idle/clocks.csv) · [Parked pooled](release/idle/pooled.csv) · [Binaries](release/idle/programs.csv)
