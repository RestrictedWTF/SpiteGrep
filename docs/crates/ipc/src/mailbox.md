# Mailbox protocol v1

[Source](../../../../crates/ipc/src/mailbox.rs) · [Transport](lib.md) · [Mapping ownership](shared.md)

One client and one server share a second, writable mapping named by appending `-control` to the validated result region name. Fresh Windows pagefile-backed storage starts at zero. The layout is C-compatible for this x64 build. Request and answer records start on separate 64-byte boundaries. Aligned atomic integers have no invalid bit patterns. The server copies inline atomic bytes into private storage, checks the length, UTF-8 and request syntax and never follows a shared pointer.

Only one request can be outstanding. Before posting, the client resets the previous answer to idle. Each producer writes its fields then swaps the corresponding state to ready with acquire/release ordering. A consumer polls briefly, then attempts to change idle to sleeping. If publication won the race the consumer acquires ready. If parking won the producer must send a pipe notification. The server resets the request to idle after copying. The client cannot overwrite a request until receiving its answer.

For an inline request up to 4,096 bytes, a sleeping server reads a single LF. Longer requests always send one normal line, which also wakes a parked reader. The server waits up to 600 µs before blocking. The client waits up to 160 µs. A mapped answer publishes the result generation before the control fields. A sleeping client receives the normal view frame. Errors and oversized results always travel over the pipe, so a polling client takes the timeout path in those cases. Pipe EOF ends a parked connection. A connected but unresponsive peer can still block the single-client service.

Use only between trusted peers. The control mapping carries lengths, offsets and counts, with normal result bounds and generation checks on receipt. The client retains a read-only view of the independent result mapping. A reply borrows the channel until its last use. No concurrent reader may retain that view across requests.

## Event mode

The `park-v1` variant uses the same shared record layout with an additional [event pair](event.md). The client posts the request and signals the event before sending any long inline-overflow request through the pipe. The server waits for this signal even when the request is already visible. This consumes exactly one signal per request and avoids leaving a stale event for the next one.

Publish the mapped result generation and metadata before signaling the response. Before writing a framed error or overflowing the arena, publish a frames marker and signal once. This lets the reader drain the pipe while the server writes a large response. The closed state is reserved for teardown. The original polling protocol remains compatible with B13.

## Adaptive event waits

`adaptive-v1` lets the server poll for 600 µs. The client polls for up to 160 µs when it finds the server active. If the request exchange observed a sleeping server the client instead tries to park immediately. After posting, signal the corresponding auto-reset event only when the previous state was sleeping. If publication wins the race, the peer observes the ready state without waiting. The same ordering covers the frames marker. Long requests wake the server before the client can block on a pipe write. The server may also observe a closed state during polling.

The `split-v1` handshake uses paired events without a polling interval. The parked server can service directory notifications while it waits for the client. The sleep flag advertises that wait loop and can remain set while processing a directory event. A failed callback removes the extra event from subsequent waits. Client messages and completion still use the same mailbox state transitions.

## B19 burst waits

`burst-v1` uses the adaptive state machine with a different polling policy. The server advertises sleep immediately while idle. After a directory collection, it attempts to switch the request from sleeping to idle. If that transition succeeds, the server polls for at most 300 µs and accepts a request directly. A producer seeing idle omits the signal. If a client has already claimed the sleeping state, the server consumes its pending signal. This avoids leaving a stale wake for the next exchange. Refills have no polling window. Client closure remains a terminal state.

After publishing, a burst client can issue cache hints while the answer is pending. It then polls for up to 160 µs before using the existing event wait. A waiting producer or consumer observes shared data through the existing release and acquire ordering. These are time budgets for polling, with possible scheduler overruns. A sustained stream of directory changes can still cause substantial active CPU time.

## B20 · Claim the wait before prefetch

On a directory wake, the burst server attempts `SLEEP → IDLE` before invoking the idle callback. If that fails, the client has already published a request or closed the channel and owes a signal. Consume that auto-reset signal before reading the state. On success, a client that observes `IDLE` publishes directly. An acquire load lets the callback end optional preparation early.

After the callback, use the same compare-exchange as other polling paths to restore `SLEEP` or accept a racing request. A real collection allows the existing 300 µs poll budget. A refill or callback failure uses zero. Failure also disables the extra events for that connection. Closing remains terminal. The client and reply protocol are unchanged.

## B32

Negotiate overlap-v1 to combine the existing 600 µs adaptive wait for a follow-up request with burst staging and the bounded notification wake path. After the window, use the event wait. This option spends CPU time during a burst. The existing burst-v1 mode still parks immediately after a reply. Neither mode sets scheduler policy.

## Polling the watcher

When the listener explicitly opts in, the client uses overlap and the listener has event handles, check the callback at intervals of at least 8 µs during the existing 600 µs wait. Stop checking the callback after it reports activity or reports an error. Check request readiness throughout. At the end of the budget attempt the normal atomic transition to sleep, preserving a racing request. Idle waits still use Windows events. The callback may poll the kernel for completed requests and must tolerate no work. This avoids an additional wait on all event handles in every iteration.

[Results and rejected event probe](../../../research/b32/dispatch/README.md)

The overlap callback now passes Dispatch::Poll during active polling. An auxiliary event accepted by wait_io leads to Dispatch::Wake. If a burst request wins the state transition the listener handles that request directly. A timeout that merely checks pipe liveness never calls the watcher. The 250 ms liveness timeout, 600 µs burst budget and 300 µs post-notification budget are unchanged. A Wake by itself cannot establish the duration of an OS sleep.

The [diagnostic timing feature](timing.md) brackets the ready-state swap, records the prior sleep state, and marks completion of the optional signal. The receiver clears the previous receipt on entry and timestamps the ready-state validation before copying or decoding the inline request.

The timing build also records [client staging and observation](timing.md#reply-observation) around the existing event wait. An event wait can return immediately. The flag reports entry into that path, without measuring scheduler residency.
