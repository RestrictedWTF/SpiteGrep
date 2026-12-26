# 0019 · Poll briefly around filesystem activity

Accepted for B19 as an opt-in client transport. The [measurements](../research/b19/README.md) cover its costs and limitations.

## Scheduling

B18 put both processes on one logical processor. For this study the Windows scheduler selects where each runs. Keep one search worker so a change in available processors cannot turn the comparison into a worker-count test. The [launcher](../tools/bench/src/main.md) checks that each process is eligible for all system processors and uses the normal priority class. No thread affinity, preferred processor or priority increase is requested.

A closed file may still have pending directory completions. The service maintains [five outstanding reads](../crates/cli/src/watch.md) and waits on all their events plus the mailbox. It drains completions into the pending set and prefetches the old bytes and spare buffers for retained handles. It defers refilling consumed slots until the query or the next idle callback. Automatic refresh still collects current changes, reads the file, checks both stamps, compares the blocks exactly and updates the requested answer.

The [burst protocol](../crates/ipc/src/mailbox.md) uses the existing shared state and named event pair. It polls briefly after an actual watch collection and while a client has a request in flight. A server waiting on a quiet directory blocks. Continuous unrelated directory activity can burn CPU, so only clients explicitly selecting this handshake get the two polling windows. The existing synchronous and parked modes remain available.

## Full delivery

Keep the [B18 client-owned result](0018-lines.md). When a caller asks for copy preparation, use some of the wait for cache hints on source pages and existing destination storage. Stop issuing hints after noticing reply publication. No copy uses a stale source. The timed second step still overwrites every result byte after applying the packet. This keeps the vector independent of both the result pages and the service. The two timestamps allow a caller to evaluate the cost of requiring that vector.

An exploratory attempt to read file contents before the client asked for them used a [Windows advisory read oplock](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ni-winioctl-fsctl_request_oplock). It added handle and cancellation work and delayed handler entry in the resize pilot. The selected implementation uses ordinary notifications and does the read on the request path. The pilot is excluded from formal comparisons.
