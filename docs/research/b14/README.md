# B14 · Parked wakeups and result ownership

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · High performance · Rust 1.100.1 · x86-64-v3

**Paired events brought p95 wake-to-handler latency below 100 µs on all three workloads.** The [adaptive mode](adaptive/README.md) cleared that target for both wakeup and full burst copies in each run order. A complete search after an idle pause remains above budget.

[Adaptive follow-up](adaptive/README.md) · [Methods](../../tools/lab/b14.md) · [Decision](../../decisions/0014-parking.md) · [Reproduction](../../tools/lab/README.md#b14) · [Program hashes](programs.csv)

## After a pause

Each p95 in µs starts when the edited file closes. Wake ends at handler entry in a separate instrumented run. View ends once the full mapped answer is readable. Owned ends after copying every result byte into a reusable client vector. View and owned are uninstrumented. These percentiles come from different observations and cannot be added or subtracted to attribute costs.

| Workload | B13 wake | Event wake | B13 view | Event view | B13 owned | Event owned |
|---|---:|---:|---:|---:|---:|---:|
| Hot | 145.2 | **52.9** | 261.6 | 204.0 | 277.2 | 237.8 |
| Mixed | 117.4 | **72.1** | 280.7 | 218.3 | 302.7 | 249.9 |
| Resize | 166.6 | **72.3** | 264.5 | 227.3 | 281.9 | 257.6 |

[Raw requests](edits.csv) · [All arms and individual trees](service.csv) · [Passes and sleep counts](passes.csv) · [Phase means](phases.csv)

The client requested a 2 ms pause before the write. The observed median was about 2.6 ms. Every measured paused request saw the server advertising sleep before the edit. Four-worker event wake p95 was below 100 µs in both orders. Detecting the request is only the first step. The service still drains the watcher, opens and verifies each modified file, reads all its bytes, scans dirty entries, patches the answer and returns control to the client. The copy alone reached 46–48 µs at p95 after a pause. The largest uninstrumented event view took 14.43 ms. All stalls remain in the data.

Pinning both processes to logical CPU 14 with a single worker brought wake p95 to 7.6 / 7.8 / 7.5 µs. Owned p95 still reached 122.0 / 142.1 / 147.6 µs. This placement changes scheduling, locality and the worker budget.

## Full copies during bursts

| Workload | B13 mailbox | B14 mailbox | B14 mailbox, CPU 6 client | Events | Events, same CPU |
|---|---:|---:|---:|---:|---:|
| Hot | 96.5 | **69.6** | 74.7 | 141.7 | 70.9 |
| Mixed | 92.9 | **93.0** | 83.8 | 159.9 | 85.9 |
| Resize | 85.2 | **81.6** | 87.7 | 155.8 | 88.5 |

The B13 rerun also cleared all three pooled targets. Its [original resize result](../b13/README.md) was 103.9 µs. Variation matters. B14 mixed reached 84.9 µs and 110.8 µs in the two orders. For mixed edits that changed the requested answer, B14 mailbox p95 was 101.2 µs. The CPU 6 mailbox and single-CPU blocking variants cleared the full-copy targets in both orders. The latter did not always enter its wait before the next write.

## CPU use and controls

[Five-second idle samples](idle.csv) recorded zero additional whole CPU-time ticks for both processes on all three quiet connections. The event server recorded 767,685 cycles, consistent with occasional pipe liveness checks. Cycle counts and coarse time ticks do not measure energy use. The `--park` transport has no spin interval. A continuously busy mailbox can consume CPU throughout a burst.

The main comparison at `23e9ace` used two reversed passes, seeds 1401 and 1402. Each arm and workload has 2,160 measured first queries after twelve excluded warmups per invocation across two CPython trees and Blood. Use nearest-rank percentiles. Four workers use logical CPUs 8, 10, 12 and 14 with an unrestricted client unless specified. The server receives the query only, without a file hint or an explicit refresh. Every first answer, owned copy and repeat was checked against the [B10 oracle](../b10/fixtures.csv). Tree digests were verified before and after the run. Exclude starting the processes, initial load, the pause, the write, validation and terminal rendering. These results apply to warm query sets on resident, independent processes.
