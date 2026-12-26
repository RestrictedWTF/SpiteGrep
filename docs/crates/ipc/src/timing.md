# IPC request clocks

[Source](../../../../crates/ipc/src/timing.rs) · [Mailbox](mailbox.md) · [Host timeline](../../../tools/catalog/src/timeline.md)

Only available with the IPC `timing` feature. The catalog enables it for `phases`. Read the local snapshots on the calling thread. There is no shared trace buffer or wire format change. A submission and a receipt belong to the most recent operation in the corresponding role on this thread. The driver joins separate processes by serial number.

QueryPerformanceCounter timestamps use nanoseconds since the counter origin after scaling by its frequency. Their resolution depends on the host. Record the client immediately before and after the atomic publish, whether the prior request state was asleep and the end of optional event signaling. Reading the receipt inside the host callback gives the time of the first blocking wait, the last successful return, its event index, timeout count, last liveness check interval and time just after readiness validation. A zero time denotes a step that did not run.

The host's ready time includes any delay after it first saw the state change. It precedes decoding the inline request. The receipt can precede the client's post-swap timestamp. Use the two client timestamps to bracket the handoff interval. No field measures time executing on a CPU.
