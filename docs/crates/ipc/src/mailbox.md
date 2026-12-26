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
