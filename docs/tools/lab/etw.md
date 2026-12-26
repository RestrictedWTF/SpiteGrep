# ETW attribution

[Source](../../../tools/lab/etw.py)

Load the xperf event dump with local symbol resolution. Check trace loss statistics and align each child independently to the [raw QPC clock](native/clock.md) using process start as the shared anchor. Output offsets are in microseconds. Use the earliest created thread as primary. Reconstruct its scheduled intervals from context switches and record ready delays, image starts and process exit. Running intervals include interrupts and any work charged while the thread was scheduled. The blocked estimate includes waits with an observed ReadyThread event.

For the generated log, pair FileIoRead starts with FileIoOpEnd using outstanding IRPs in each process. Check offsets, status, elapsed-time agreement and the byte total. Include EOF. Sum intervals and intersect them with the primary thread's running intervals. Record process-attributed hard faults and disk reads separately. Match CPU samples and stacks by primary thread ID and timestamp. A stack may satisfy several categories. Treat these counts as sampled evidence. The optional extension argument gives a DLL basename to count locally. Its name stays out of the summary.

The launcher starts two pipe-reader threads per invocation. Match their creation and readiness inside the parent process to estimate the delay from child exit to the first observed helper readiness. This identifies a post-exit interval without identifying the cause of every wait. Export only numeric per-run aggregates and workload labels.
