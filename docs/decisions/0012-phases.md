# 0012 · Measure full output and separate post-edit phases

Accepted for B12. [Report](../research/b12/README.md) · [Previous decision](0011-parallelism.md)

## Reproduce the interfaces

Follow the website receipt for thread count, expression, numbering and output mode. Its compiler input predates the available public sources. Run the same numbered command against a pinned public release and publish the discrepancy in files, bytes, matching records and sorted output digest. Keep the 50 MB literal count as a separate control because it does not appear on the website.

Support numbered lines for one-shot searches. Number a file serially even with a higher worker budget. Parallelism across files remains available. Reuse existing complete-record chunks and count LF separators between borrowed results. Keep normal search output unchanged.

## Remove avoidable work

For a small, syntactically unambiguous ASCII literal in auto mode, build a finder directly. Exact count over a large buffer only needs the first hit and the following LF for each selected line. Use the existing memmem finder. A separate AVX2 first/last-byte probe did not produce a convincing pilot median advantage over the finder.

For watched edits the directory handle already names a stable root. Open a regular file beneath that handle with reparse traversal disabled. This removes separate parent metadata calls while retaining read sharing, handle validation, before and after stamps, staged updates, notification loss recovery and dirty-result invalidation. Keep the existing path for snapshots without an active watcher.

## Attribution

Instrument a separate build. Use the same QPC timebase across launcher and server. Save per-request measurements in memory, writing a new trace only after service shutdown. Include the entire interval between file close and validated shared view availability in the primary metric. The send interval includes client work, request transfer and scheduling. The receive interval includes reply construction, generation publication, scheduling and client processing. Neither can isolate a Windows scheduler or driver by itself.

Keep the persistent client blocking on the pipe. A bounded spin on the mapped generation used CPU and did not reliably lower p95 in a pilot. Pinning both processes to the same CPU is an additional one-worker control. It changes the scheduling and worker budget and is reported separately.

## In-process control

The profile attributed most time in the slowest hot requests to the two outer intervals. Replay the service schedule through the same watched session in the writer process to test how much latency remains without IPC. Copy the entire reply in the timed interval. The [example](../crates/cli/examples/local.md) is a separate experiment. Its results describe an editor embedding a Rust engine, and cannot be substituted for service or CLI timings.
