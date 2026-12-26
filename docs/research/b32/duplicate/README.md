# B32 · Repeated directory notifications

**The final drain was faster, but the 250 ms idle target remains open.** In the regular release run the new watcher reduced the median for every parked workload. Pooled parked p99 rose from 102.9 to 115.3 µs. Three of nine parked workloads cleared the target, up from two. Both hosts passed all nine warm workloads.

[Parser](../../../crates/watch/src/lib.md#repeated-writes) · [Decision](../../../decisions/0032-postings.md#repeated-directory-writes) · [Reproduce](../../../tools/lab/README.md#b32-duplicate-notifications) · [Release runner](../../../tools/lab/b32pair.md#prime-hosts) · [Diagnostic runner](../../../tools/lab/b32frame.md#comparing-hosts)

## What changed

A save can queue the same name more than once. The old parser built a second path and tried inserting it into the pending set. The new parser compares the UTF-16 units of a modified name directly against the sole pending path. On equality the existing entry is sufficient. Renames, deletes and additions always take the full path. The service still drains notifications, reads the live file after the request, checks both file stamps and updates the index.

The [control](https://github.com/RestrictedWTF/SpiteGrep/commit/2b0aa8a) and new host ran on Windows 10 with an i7-14650HX. Both used normal priority with all 24 logical processors eligible, no editor hints and no periodic requests. Both arms of each pair used the same client. The independent prime host uses the mapped occurrence index, three registered queries and retained readers with NTFS read signals. This mode suits compatible in-place saves. Editors using exclusive opens or atomic replacement should use the [ordinary reopen policy](../README.md#file-sharing-and-atomic-saves).

The host polls for up to 600 µs after a reply and 300 µs after useful wakeups. Each idle save follows a 250 ms wait with the mailbox checked for sleep. Post-close timing starts on return from the save and ends with the first complete answer in private client storage. The transaction starts before the write. The client checks the count and every answer byte after timing. Both builds must agree on edit state, query, file length, hits, answer size and wire payload. Percentiles use nearest rank in µs. Exactly 100 µs counts as a miss.

## Regular release

The warm run alternates the first host by pass and tree across all six tree orders. The parked run uses the first order, starting with the control on CPython 725 and Blood and the new host on CPython 3,196. Each pass measures 120 saves per seed for two seeds after 12 warmups each. For each of the nine workloads this gives 1,440 warm saves and 240 parked saves per build. Each parked workload has 80 calls per query. Its p99 is the third slowest observation. A pooled p99 can hide individual failures.

| Run | Post-close median / p95 / p99 | Misses | Workloads below 100 at p99 | Write p99 | Transaction p99 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Warm before | 18.6 / 33.8 / 84.1 | 76 | 9/9 | 154.6 | 194.9 |
| Warm after | 18.4 / 32.1 / 83.9 | 81 | 9/9 | 120.9 | 173.8 |
| Idle before | 42.95 / 77.3 / 102.9 | 26 | 2/9 | 362.1 | 434.1 |
| Idle after | 40.15 / 74.4 / 115.3 | 28 | 3/9 | 377.0 | 443.7 |

| Tree and edit | Warm p99 before → after | Parked p99 before → after | Parked misses before → after | Parked p95 after | Transaction p99 after idle |
| --- | ---: | ---: | ---: | ---: | ---: |
| CPython 725 hot | 83.5 → 87.1 | 107.2 → 109.6 | 3 → 4 | 73.4 | 479.5 |
| CPython 725 mixed | 84.1 → 79.7 | 100.3 → 137.2 | 3 → 5 | 71.4 | 438.2 |
| CPython 725 resize | 86.0 → 95.8 | 89.3 → 127.3 | 1 → 4 | 80.0 | 425.8 |
| CPython 3,196 hot | 92.9 → 73.4 | 116.6 → 115.3 | 3 → 3 | 78.5 | 477.9 |
| CPython 3,196 mixed | 66.4 → 61.2 | 100.9 → 90.0 | 3 → 2 | 74.7 | 415.4 |
| CPython 3,196 resize | 89.9 → 78.0 | 139.8 → 101.1 | 5 → 3 | 76.6 | 443.7 |
| Blood 6,228 hot | 61.5 → 85.9 | 102.5 → 92.4 | 3 → 1 | 63.2 | 368.2 |
| Blood 6,228 mixed | 89.5 → 59.5 | 93.4 → 181.8 | 2 → 5 | 75.9 | 465.2 |
| Blood 6,228 resize | 92.8 → 99.3 | 114.9 → 87.9 | 3 → 1 | 71.3 | 423.7 |

The new host cleared all nine parked p95s. Parked p99 improved on all three larger CPython workloads and two Blood workloads. It rose on CPython 725 and Blood mixed. The worst parked request took 679.2 µs for a [386-byte reply](idle/idleafter1/python-prime.csv). The new host missed on 11 large, 10 intermediate and seven small answers. Even eliminating all seven small-answer misses would leave some individual workloads over budget. Keep both the release comparison and diagnostic run. Their p99 movements disagree.

[Warm clocks](warm/clocks.csv) · [Warm pooled](warm/pooled.csv) · [Parked clocks](idle/clocks.csv) · [Parked pooled](idle/pooled.csv) · [Program identities](idle/programs.csv)

## Diagnostic runs

The phases builds ran one pass in the opposite order within each pair. Warm used 2,160 measured requests per arm. Parked used 648 per arm, so each individual workload p99 is the maximum of 72 samples. The old host has no repeat counter. The new host skipped one repeated modified name on each warm request and two on every parked request. The counter covers the full batch. The final drain timer covers only the request-time drain. A repeat can match a name queued by a prior directory record or a file signal.

| Run | Final drain median / p95 / p99 | Post-close median / p95 / p99 | Misses | Transaction p99 |
|---|---:|---:|---:|---:|
| Warm before | 0.6 / 1.4 / 1.5 | 19.4 / 33.1 / 84.9 | 17 | 176.4 |
| Warm after | 0.2 / 0.2 / 0.4 | 18.7 / 31.5 / 63.1 | 9 | 186.0 |
| Parked before | 2.8 / 4.3 / 4.9 | 42.8 / 78.0 / 117.9 | 12 | 440.6 |
| Parked after | 0.4 / 0.7 / 0.9 | 42.6 / 74.4 / 94.7 | 5 | 418.6 |

The largest interval in seven of the nine new warm misses was between service publication and client application. Each of those seven ended on logical processor 8. Of the five parked misses on the new host, two were longest during that same interval, two during transfer and one during the first file metadata query. The slowest metadata query took 129.2 µs on its own. The final drain never exceeded 1.6 µs after idle. These samples locate delays within a request. They cannot attribute them to a particular driver or establish a stable 23.2 µs gain across workloads.

[Warm repeats](warmstages/coverage.csv) · [Warm stages](warmstages/stages.csv) · [Warm misses](warmstages/late.csv) · [Parked repeats](idlestages/coverage.csv) · [Parked stages](idlestages/stages.csv) · [Parked misses](idlestages/late.csv) · [Previous processor measurements](../handoff/README.md#processor-observations)
