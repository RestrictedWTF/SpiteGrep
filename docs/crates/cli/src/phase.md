# Service phase recorder

[Source](../../../../crates/cli/src/phase.rs) · [Launcher](../../../tools/bench/src/delivery.md)

Compile with `phases` only for attribution. The listener starts a thread-local row at handler entry. Each marker charges elapsed QueryPerformanceCounter ticks to the phase just completed. A repeated marker adds to the same bucket. The last marker accounts for cache housekeeping and handler return. Retain at most 65,536 requests in memory. On clean service shutdown, write the rows to a new file named by `SPITE_PHASES` if supplied. Existing paths fail instead of being overwritten.

A request without a marker charges that work to the next marker. For example, a cache miss includes worker fan-out and merge in the return bucket. The B12 attribution tables cover warmed, cached edit requests. The launcher timestamps the final file close and supplies the QPC frequency. The [service lab](../../../tools/lab/b12service.md) computes the outer intervals. Neither interval is a pure measure of scheduler time.
