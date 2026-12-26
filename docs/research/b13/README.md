# B13 · Rust library and independent service

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · High performance · Rust 1.100.1 · x86-64-v3

**The separate service cleared 100 µs p95 on all three pooled workloads during bursts.** Both run orders individually cleared the target. After a pause the same service took 277–295 µs at p95. These are warm, automatic full-line queries on a resident snapshot.

[Reproduction](../../tools/lab/README.md#b13) · [Decision](../../decisions/0013-mailbox.md) · [Service binaries](programs.csv) · [Library driver](local-program.csv) · [Rust API](../../../crates/cli/README.md)

## Time from closing the edited file

All values are microseconds. Each cell summarizes 2,160 measured first requests across three trees, two run orders and three cached patterns. The separate service receives only the pattern and automatic line command. The client writes the file and never tells the server which file changed.

| Workload | B12 p95 | B13 pipe control p95 | Mailbox median | Mailbox p95 | Mailbox p99 | Through copy p95 | Library through copy p95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Same file | 156.2 | 157.8 | 41.5 | **68.0** | 121.8 | 74.3 | 83.5 |
| Mixed files | 165.7 | 163.4 | 47.05 | **82.3** | 146.3 | 94.9 | 85.1 |
| Changing sizes | 181.8 | 164.7 | 47.8 | **90.1** | 171.7 | 103.9 | 91.7 |

[Service distribution](service.csv) · [Raw requests](edits.csv) · [Per-pass p95](passes.csv) · [Library distribution](embedded.csv) · [Raw library requests](local.csv)

Mailbox p95 was 2.30×, 2.01× and 2.02× faster than the B12 executable rerun here. The B13 pipe control uses the same current executable with `--shared`. Both transports use the same result arena. Mailbox timing ends once the client can read the entire answer. Through-copy timing includes copying every byte into client memory. The library always produces an owned buffer. It ran separately and shares the writer process, so differences include scheduling and locality.

Of 6,480 measured burst requests, 6,292 were below 100 µs and the worst was 318.3 µs. Only half the mixed and resize edits changed the answer for the requested pattern. Restricting to changed answers gives 68.0, 85.5 and 97.3 µs p95. The immediate repeats took 0.9–1.0 µs at p95. They are separate from the edit measurements.

| Tree | Files | Same file p95 | Mixed p95 | Resize p95 |
|---|---:|---:|---:|---:|
| CPython subset | 725 | 62.0 | 97.0 | 78.3 |
| Expanded CPython | 3,196 | 76.7 | 79.1 | 77.2 |
| Blood | 6,228 | 56.5 | 71.7 | **107.7** |

The aggregate hides one missed service cell, Blood resize. The embedded caller missed expanded CPython resize at 100.7 µs. Neither approach guarantees this bound. The two independent burst passes measured 73.4 / 82.6 / 94.8 and 63.7 / 81.7 / 88.3 µs p95. Pinning the client to logical CPU 6 yielded 67.8 / 75.2 / 89.3 µs, with 74.7 / 88.7 / 99.9 µs through copy. The headline uses an unrestricted client.

## Active versus idle

The [mailbox](../../crates/ipc/src/mailbox.md) polls for up to 600 µs on the server and 160 µs on the client. A sustained burst can occupy a logical CPU on each side. The default pipe transport remains available without these polling windows.

Request a 2 ms pause before each write, long enough for the server to park. The pause and write are outside the timer. P95 rises to **276.6 / 291.2 / 294.5 µs**. This comparison includes wakeup, CPU power state and cache effects. It cannot isolate a scheduler cost. A user typing intermittently should not expect the burst numbers. Terminal rendering, starting a new client, tree loading, initial query compilation and new patterns are outside this experiment.

## What changed

The [first mailbox build](initial/service.csv) cleared hot and resize but missed mixed at 105.2 µs. [Initial phases](initial/phases.csv) showed 29.81 µs in the read interval of the slowest mixed 5%, including buffer sizing. A single spare was often exchanged between different-sized files. B13 now reuses up to four buffers by document index. This preserves full rereads and both metadata checks. In the final matched run, the old mailbox binary reached 101.4 µs mixed p95 versus 82.3 µs with reuse. Resize changed only from 90.6 to 90.1 µs. Noise is visible in the same-file control. The initial embedded caller was faster in all three pooled cases, so the measurements do not establish a general library speedup.

The [instrumented build](phases.csv) recorded 11.37 µs before the handler and 9.30 µs after it on average in the slowest 5% of hot requests, down from 93.24 and 54.03 µs in the [historical B12 profile](../b12/phases.csv). The new mixed tail averaged 18.40 µs reading and 18.04 µs scanning. These are conditional means in independent runs. Profiling changes timing. Its resize p95 reached 101.1 µs. Use the uninstrumented release for comparisons.

## Audit

Run the [launcher](../../tools/bench/src/delivery.md) against the disposable [B10 fixtures](../b10/fixtures.csv) with four server workers on logical CPUs 8, 10, 12 and 14. Seeds 1303 and 1304 reverse job order. Each invocation excludes 12 warmups and measures 360 first requests plus repeats. Every block of twelve balances three patterns against one or four files. Resize appends one to four LF bytes to the edited variant. Each request and immediate repeat is compared byte-for-byte and by matching-line count to the independent oracle after timing. Validate the copy too. Retain all measured outliers. The library replays the same schedule and affinity. Quantiles use nearest rank.

The driver checked all three tree digests before and after each campaign. The initial campaign used seeds 1301 and 1302. Its [raw service requests](initial/edits.csv), [passes](initial/passes.csv), [raw local requests](initial/local.csv), [library summary](initial/embedded.csv), [service binaries](initial/programs.csv) and [local driver](initial/local-program.csv) are archived separately. The initial service executable appears again as `unkeyed` in the final runs.
