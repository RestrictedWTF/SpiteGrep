# IPC request clocks

[Source](../../../../crates/ipc/src/timing.rs) · [Mailbox](mailbox.md) · [Host timeline](../../../tools/catalog/src/timeline.md)

Only available with the IPC `timing` feature. The catalog enables it for `phases`. Read the local snapshots on the calling thread. There is no shared trace buffer or wire format change. A submission and a receipt belong to the most recent operation in the corresponding role on this thread. The driver joins separate processes by serial number.

QueryPerformanceCounter timestamps use nanoseconds since the counter origin after scaling by its frequency. Their resolution depends on the host. Record the client immediately before and after the atomic publish, whether the prior request state was asleep and the end of optional event signaling. Reading the receipt inside the host callback gives the time of the first blocking wait, the last successful return, its event index, timeout count, last liveness check interval and time just after readiness validation. A zero time denotes a step that did not run.

The host's ready time includes any delay after it first saw the state change. It precedes decoding the inline request. The receipt can precede the client's post-swap timestamp. Use the two client timestamps to bracket the handoff interval. No field measures time executing on a CPU.

## Reply observation

In event-backed mapped replies, prepared marks the end of the caller's staging callback, parked records entry into the event wait path, and observed follows the check for a ready mapped answer. Submission resets these fields to zero. Framed responses and paths without paired events lack this observation. The marker follows the check even when a previous staging poll has already noticed the new state.

The [cycle experiment](../../../research/b32/cycles/README.md) combines these wall times with separate thread counters. No fields cross the mailbox.
