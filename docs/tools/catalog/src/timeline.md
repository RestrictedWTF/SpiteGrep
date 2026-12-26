# Shared clock samples

[Source](../../../../tools/catalog/src/timeline.rs) · [Host](live.md) · [Edit caller](../examples/edits.md)

Build the catalog and edits example together with the phases feature. Set SPITE_CATALOG_TIMELINE to an unused file outside the watched tree before starting the independent host. The host creates that file exclusively, buffers up to 8,192 successful requests in memory and writes the CSV when the listener returns. A crash or forced termination can leave an empty file. Each row uses the service's unique increasing reply version. No query strings, paths or matching contents enter this log.

Both processes read QueryPerformanceCounter and convert ticks to nanoseconds using the cached frequency. A request's first callback can be maintenance from a previous reply. Classify early collection using the last callback's collection timestamp within the current save. Callback counts and timestamps describe listener activity. They do not timestamp entry into the Windows kernel. CPU numbers are point samples at handler entry and after record emission.

The initial trace build logged every event callback, including a refill with no new paths. Direct polling logs callbacks that change the pending set size, so an empty poll never replaces a useful timestamp. The historical traces use the last collection during the save as a timing marker. It cannot show when the file became readable.

The phases build appends armed and signals to host rows. Armed counts active slots reported by the last rearming pass before the request, including any that were already pending. Signals counts completions collected since the preceding sample including errors. A request without a rearming pass reports zero armed even if an old request remains outstanding. The first 16 fields keep their prior meanings.

The next six columns record watcher activity. Wakes counts callbacks from a watched event during the OS wait. Parked_breaks counts those wakes with exactly one successful read signal completion and no other signal completion. Probe and probed bracket the optional archive stamp query. Success reports completion without an error. Prepared records return from the last path preparation, including any ordinary cache hints. The first 18 fields are unchanged. A signal completed when handling a client request can affect signals but cannot trigger the archive probe.

The [IPC timing module](../../../crates/ipc/src/timing.md) supplies the common clock. Nine appended fields record the first wait and last returned event timestamps, final event index, timeout count, last liveness check boundaries, validated request readiness and the two stamp durations in ns. See [the handoff report](../../../research/b32/handoff/README.md).

Column 34, duplicate_writes, counts modified names that exactly matched the only pending path. It covers the entire batch, including any collection before dispatch. The drain timer covers only the final call to drain. Neither measurement identifies which notification first queued the path.

## Thread cycles

The phases build adds host_cycles and read_cycles in columns 35 and 36. Read the current thread's counter using [QueryThreadCycleTime](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-querythreadcycletime). These counts cover kernel and user work attributed to the thread. The [analysis](../../lab/b32cycles.md) preserves counter deltas and elapsed clocks separately. Cycle counts cannot establish the duration or cause of a suspension.

## Dispatch counters

Create one [dispatch profile](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-enablethreadprofiling) for the current listener thread when opening its trace. Use no hardware counters. A second profile lives in the remote example on its own client thread. Both release their handles on drop. A repeated start, sleep and drop test exercises the switch counter and cleanup.

Sample [ContextSwitchCount](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-performance_data) via ReadThreadProfilingData. Columns 37 and 38 are wrapping deltas since preparation returned through handler entry, and from handler entry through emitting the answer. With no preparation marker, prep_switches is zero by convention and excluded from handoff analysis. The entry and exit snapshots lie slightly inside the handler timestamps. Only the cycle counter brackets the read itself.
