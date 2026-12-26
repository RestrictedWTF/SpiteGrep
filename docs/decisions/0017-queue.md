# 0017 · Queue directory reads and measure refill separately

Accepted for B17 on Windows x64.

B16's best aggregate watcher latency used a listener priority change. Its largest answers often still missed 100 µs at p95. B17 keeps the normal thread priority. The service comparison uses the retained-handle mode on both releases. The library comparison removes the process boundary and preserves the watcher, query rotation, full-file reread and full answer copy.

## Keep spare reads outstanding

With shared readers and on-demand draining, issue five directory reads before inventory. This is a bounded experimental depth. Five slots require 320 KiB of user buffers per watched tree, four more events and some per-operation storage beyond the ordinary watcher. Each slot owns its event and storage until cancellation or completion. All use one directory handle. Treat completions as a set of paths. Fall back to reconciliation on lost information. Preserve the single-slot default for callers needing ordinary open semantics.

Drain all completed slots. When none remain outstanding, refill and poll again before proceeding. Otherwise the next drain refills consumed slots. The eager listener waits on only one directory event. Keep its single read and idle prefetch to preserve early wakeups for every completion. Hosts using the library can call `Searcher::rearm` when the previous answer has already been consumed. That call accepts no edit information and never updates the snapshot.

## Count the cost where it occurs

An immediate repeat can pay the refill expense. Preserve that historical schedule for a matched B16 comparison. Add consecutive saves without a repeat, then time explicit library refill separately. Always publish the per-row sum of response and refill time for that arm. Separate the independent service from embedded delivery. Neither the host nor the server receives changed paths or replacement data through the search API.

Use a request timestamp immediately after file close. End the measurement only after the full logical result is in caller-owned memory. Keep the save duration separately and compute save-inclusive tails from paired samples. Evaluate each tree and edit combination separately for the largest query. Vary idle before the save to expose wake and cache costs on the same host.

[Measurements](../research/b17/README.md) · [Runner](../tools/lab/b17.md) · [Watcher ownership](../crates/cli/src/watch.md)
