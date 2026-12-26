# 0016 · Watcher and result delivery after idle

[Measurements](../research/b16/README.md) · [Launcher](../tools/lab/b16.md) · [Watcher](../crates/cli/src/watch.md) · [Result storage](../crates/cli/src/results.md) · [Transport](../crates/ipc/src/lib.md)

B15 spent much of the automatic tail opening and reading files. In both modes a length change could shift a large suffix in the answer cache, then copy it again into a shared slot before the client's own copy. Keep the original post-close measurement and full ownership check. Change how the server represents edits and how quickly it can process notifications.

## Separate watcher policies

Keep ordinary protected file opens as the default. Offer retained handles for compatible writers. Bound the cache, invalidate it on structural uncertainty and reread every notified file. A held reader can obstruct an exclusive open. A shared writer can modify a file during the read. Metadata checks before and after cannot prove exclusivity. These costs are part of choosing the policy.

An eager service can block on the notification and client events together. It collects changes and prefetches the old bytes of recent documents while waiting. It does not publish data early or require cooperation from the writer. Check the notifications again at request time. Keep the optional above-normal listener priority separate from normal operation and measure file-write latency in every arm. Scheduler contention can move work across the close timestamp.

## Preserve full ownership

A gap at a result-part boundary lets a length-changing edit reuse adjacent space. A single moving gap bounds metadata and handles local edits well. Moving it between distant parts still costs a copy. Preserve the flat wire protocol for existing clients. Offer a separate segmented connection with two ordered slices and one checked mapping generation. Always copy both slices into ordinary caller-owned storage before stopping the benchmark. Compare each slice and the assembled bytes with the oracle afterward.

This design uses no polling core, file-content hints, timestamps as a substitute for dirty-file reads, or client-side reuse of old answer bytes. The benchmark assumes one trusted local client, a warm result cache, a short pause and a completed save. Cold queries, long idle periods and concurrent modifications require different measurements.
