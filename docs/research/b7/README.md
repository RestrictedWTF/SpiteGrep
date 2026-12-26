# B7 · Persistent source trees, mapping costs and exit stalls

26 December 2026 · Core i7-14650HX · Windows 10 Pro 19045 · High performance

**A four-worker CPython snapshot answered warm literal counts in 0.88–0.99 ms.** The first result took about 16 ms including startup. Two other experiments isolated first-touch page faults on the log and a recurring process-exit wait in a platform driver.

[Reproduction](../../tools/lab/README.md#b7) · [Session protocol](../../crates/cli/src/session.md) · [Decision](../../decisions/0007-trees.md) · [Statistics](../../tools/lab/b7stats.md) · [Binary hashes](programs.csv)

## CPython source sessions

Use the [B5 subset](../b5/trees.csv) of 725 files, 27,274,968 bytes from Objects, Python and Modules. L is `PyErr_SetString|PyErr_Format` with 4,898 lines in 312 files. R is `Py[A-Za-z]+_Check\(` with 2,719 lines in 275 files. Tree count outputs positive per-file counts and lines outputs path-prefixed records. The Rust launcher checked every output byte and session total against the [Python oracle](../../tools/lab/b7.md).

Run five warmups and 40 shuffled rounds on four separate P-cores, logical CPUs 8, 10, 12 and 14. Each cell shows median milliseconds in [run 712](tree712.csv) / [run 715](tree715.csv). [Full summaries including p95 and p99](sessions.csv).

| B7 path | L count | L lines | R count | R lines |
|---|---:|---:|---:|---:|
| Fresh process | 11.46 / 11.18 | 13.47 / 11.89 | 11.14 / 10.85 | 12.41 / 11.30 |
| Warm snapshot | 0.99 / 0.88 | 1.49 / 1.22 | 0.77 / 0.70 | 0.83 / 0.77 |
| Warm mapped tree | 1.21 / 0.86 | 1.51 / 1.30 | 0.88 / 0.71 | 0.96 / 0.79 |

A fresh command includes process creation, traversal, scanning, pipe collection and exit. A warm request starts at the write and ends at receipt of the terminal frame, including data transfer. Every request searches all loaded files. The pool retains bytes or mappings, output capacity and up to eight compiled patterns. It does not cache results.

### What the first requests cost

The first two requests are counts, alternating which pattern goes first each round. Readiness and both milestones include startup. Quit measures a separate interval after the complete suite of warm queries.

| Path | Ready ms | Through first count ms | Through second count ms | Quit to exit ms |
|---|---:|---:|---:|---:|
| Two fresh commands | — | — | 22.65 / 22.26 | Included |
| Snapshot | 15.27 / 14.61 | 16.42 / 15.75 | 17.65 / 16.80 | 4.95 / 4.77 |
| Mapped | 11.91 / 10.91 | 16.69 / 14.70 | 17.74 / 15.71 | 8.40 / 8.27 |

For a client keeping the session open, two results were available sooner than the combined time of two separate commands. The one-shot comparison sums the two count launches within a round. A short-lived client that also waits for shutdown pays an additional exit cost. These measurements do not establish a two-query break-even including shutdown.

The snapshot used a median **79 handles** and 32.73 / 32.82 MiB of process working set after warm queries. The mapped tree used **1,529 handles** and 33.69 / 33.76 MiB. Working set includes shared pages. The default snapshot leaves files writable. Use `reload` to refresh it. Mapped sessions keep read-sharing handles on all 725 files until release or shutdown. Results varied enough across runs that neither storage option has a consistent warm speed advantage.

### Other inputs and worker counts

| Tree | Files | Workers | Fresh L count ms | Warm snapshot L count ms | Warm snapshot R count ms |
|---|---:|---:|---:|---:|---:|
| [CPython](tree711.csv) | 725 | 1 | 23.69 | 2.783 | 1.776 |
| [ripgrep Rust sources](tree713.csv) | 91 | 4 | 7.81 | 0.101 | 0.086 |
| [Highway C++ sources](tree714.csv) | 213 | 4 | 7.71 | 0.784 | 0.786 |

The two smaller trees use their own B5 patterns and have different match densities. All five tree suites together checked 900 fresh commands and 2,700 session responses including warmups. The sessions divide sorted paths by file count and retain one output buffer per worker. Input and result size both affect memory consumption.

## Where the first-touch time goes

Use the 50,347,177-byte B0 log and the default `ERROR|WARN` plan on CPU 8. All 390 trials, including five warmup rounds, returned 50,029 on both scans. The filesystem cache was warm. [Raw trials](touch.csv) · [Summary](mapping.csv) · [Probe](../../crates/cli/examples/touch.md)

| Treatment | Prepare ms | First scan ms | Open through first result ms | Repeat scan ms | Faults during prep / first scan |
|---|---:|---:|---:|---:|---:|
| Direct mapping | 0.00 | 17.65 | 17.76 | 3.75 | 0 / 12,316 |
| Touch every 4 KiB | 14.22 | 3.79 | 17.99 | 3.72 | 12,316 / 0 |
| Touch every 16 KiB | 4.33 | 13.75 | 18.23 | 3.78 | 3,097 / 9,219 |
| Touch every 64 KiB | 1.22 | 16.43 | 17.72 | 3.75 | 793 / 11,523 |
| PrefetchVirtualMemory | 3.47 | 16.63 | 20.17 | 3.75 | 24 / 12,292 |
| Read into a pre-touched buffer | 8.67 | 3.81 | 12.52 | 3.80 | 0 / 0 |

Direct opening took 0.042 ms, mapping 0.027 ms, unmapping 2.740 ms and closing the guard 0.023 ms. Touching one byte per 4 KiB shifted virtually all the first scan penalty into preparation. The median second scan recorded zero faults on all six paths. Windows prefetch increased elapsed time on this fixture. These are process fault deltas, which cannot identify physical I/O or the exclusive cost of each fault. The read control reuses memory that was already allocated and touched. It excludes the cost of providing that buffer for the first time.

Keep streaming for one-shot log searches. The file session can amortize first access when a client searches the view repeatedly. No automatic prefetch was added.

## Why some launcher waits last another 15 ms

### Untraced controls

The same B6 instrumented `--version` child ran on CPU 8 in all cases. Vary parent affinity after spawn and whether it waits for the process handle before collecting two short pipes. Each arm has 500 measured launches per shuffle. [Run 701](tail701.csv) · [Run 702](tail702.csv) · [Latency summaries](latency.csv)

| Parent strategy | Wall median ms | Wall p95 ms | Wall p99 ms | Body end to completion over 5 ms |
|---|---:|---:|---:|---:|
| Normal | 5.18 / 5.19 | 9.66 / 15.96 | 18.99 / 19.70 | 24 / 28 |
| Pinned | 5.19 / 5.24 | 9.48 / 16.80 | 19.50 / 20.49 | 25 / 29 |
| Wait first | 5.20 / 5.26 | 17.00 / 8.05 | 21.15 / 19.43 | 37 / 21 |
| Both | 5.11 / 5.20 | 7.27 / 15.55 | 19.49 / 20.64 | 22 / 25 |

The tail occurs near the p95 boundary, making that statistic unusually sensitive to a few extra waits. All four strategies had long p99s. In the wait-first arms the p99 for the remaining pipe collection was under 0.16 ms. Waiting first risks deadlock on general search output, so this control stays limited to the tiny version response.

### ETW attribution

The process-end event precedes completion of some kernel teardown work. Use it as an alignment marker. The table below examines launches where the interval **from that event to parent completion** exceeded 5 ms. This threshold starts later than the untraced post-body interval above. Medians refer to the slow subset.

| Capture | Slow / measured | After process-end event | Parent blocked | Parent ready | Longest child block |
|---|---:|---:|---:|---:|---:|
| [Scheduler](phases.csv) | 35 / 1,200 | 13.251 ms | 13.229 ms | 4 µs | 12.716 ms |
| [Context-switch stacks](stacks.csv) | 38 / 600 | 12.520 ms | 12.462 ms | 3.5 µs | 11.823 ms |

[Breakdown by arm](teardown.csv) · [Alignment and stack method](../../tools/lab/tail.md)

In the first capture, 34 of 35 slow launches had a child wait over 5 ms after the process-end event. The launcher spent very little time ready for a CPU. Child and parent waits overlap. Adding those intervals would double-count time.

In the second capture, all **38 measured slow launches** showed this call chain on the exiting thread when it resumed. One further match occurred during warmup.

```text
ntoskrnl!PspExitProcess
  ntoskrnl!PspCallProcessNotifyRoutines
    nvpcf.sys
      ntoskrnl!KeWaitForSingleObject
```

The local driver metadata identifies NVIDIA Platform Controllers and Framework. The stack places a synchronous wait inside its process-exit notification callback. The capture does not identify the internal object being waited on or predict the effect of changing drivers. The driver stayed enabled. This finding concerns shutdown on this machine. The [B6 pre-main exclusion experiment](../b6/README.md) measured a different interval.

Both traces reported zero lost events and buffers. The xperf dump emitted invalid-event warnings for another event type. All required child start/end pairs matched the launch log and raw QPC anchors, including reused PIDs. The 38 measured long waits in the stack run each had a matching resume stack. Tracing changes system activity, so use the untraced runs for latency distributions. Only derived measurements are public.

## Reproducibility and limits

The [program manifest](programs.csv) distinguishes the original tail launcher (`diag.exe`), the scheduler capture build (`trace-launch.exe`) and the final launcher used for tree runs and stack capture. The initial launcher predates optional trace logging. The probe was built before the CLI version bump. The entry child is the same as B6. The final benchmark commands implement the same tests.

These results describe a single warm Windows configuration. Tree sessions load an entire source subset and use explicit refresh. They do not follow file changes automatically. Benchmark timings alone cannot establish behavior on cold storage, an active build directory, or another driver configuration.
