# Cross-process event pair

[Source](../../../../crates/ipc/src/event.rs) · [Mailbox](mailbox.md)

For the `park-v1` handshake the listener creates two named auto-reset events with the pipe's per-user ACL. Names derive from the fresh, validated result region ID and use the suffixes `-request` and `-answer`. Reject existing objects. The connecting side requests modify access to the request event and synchronize access to the answer event. Owned handles close on drop.

One request can be outstanding. Each direction has one producer and one waiter. A signal before the wait stays pending until consumed. The waiter blocks immediately and checks pipe liveness after a 250 ms timeout so an abruptly terminated peer cannot leave it asleep forever. Normal client teardown marks the control record closed and signals the server immediately. An unresponsive peer holding its pipe open can still occupy the service.

The events carry readiness. The actual data travels through the [control and result mappings](shared.md) or the existing pipe. Acquire and release operations publish each record independently of event timing.

B16 uses a wait set containing the request event first and, when configured, a duplicated directory notification event second. A ready request wins a simultaneous wake. A directory wake runs the idle callback then returns to the blocking wait. Pipe liveness checks keep their existing timeout. The client waits only for replies.

## B19 directory event vector

`wait_io` accepts up to 63 additional handles. Slot zero always contains the request event, so it wins simultaneous readiness. A result index from one through the number of extra handles invokes directory maintenance. Each wait uses a fixed stack array and retains the 250 ms pipe liveness check. Reply waits pass an empty slice.

With [timing](timing.md) enabled, record the first wait, final returned event slot, timeout count and most recent PeekNamedPipe start and end. The 250 ms timeout and wait order stay unchanged.
