# Local search transport

[Source](../../../../crates/ipc/src/lib.rs) · [Client examples](../../../decisions/0008-refresh.md)

The server opens one Windows byte-mode named pipe at `\\.\pipe\spitegrep-NAME`. Use 1–64 ASCII letters, digits, underscores or dashes for NAME. The first-instance flag rejects duplicate names. Pipe creation requests rejection of remote connections and a protected access list granting access to the process token's user SID. Clients request identification-level impersonation. Use a trusted local account and a name you control. A name does not authenticate the server to the client.

A default connection carries one UTF-8 request terminated by LF, with a maximum of 1 MiB before LF. A raw client sends `auto<TAB>count<TAB>pattern` for automatic refresh or `changed<TAB>relative-path<TAB>count<TAB>pattern` for one known edit. Substitute `lines` for full records. Plain `count` and `lines` query the existing snapshot. The single word `stop` shuts down the server. Read [response frames](../../cli/src/session.md) through the terminal status, then close. A failed request invalidates any earlier data frames.

`ipc::request` connects, sends the line, uses a 64 KiB buffered reader to pass available slices directly to a writer, consumes exactly each declared payload length, and returns the total matching lines. It retries a busy endpoint for a limited time. The listener processes one connection at a time and waits for the response to drain. A stalled local client can hold up the service. There is no idle timeout. Run as an ordinary user for trusted local development. No network listener, autostart or installed Windows service is required.

## Persistent protocol

`ipc::Channel::connect(name, true)` sends `shared-v1` and receives `map<TAB>NAME`. The client opens the [mapping](shared.md) read-only. The false option sends and expects `stream-v1` for a persistent framed connection. A live channel owns the single pipe until dropped. Use regular `ipc::request` for service shutdown after dropping it.

Call `channel.request("auto\tlines\tpattern")` for an automatically refreshed search. It returns `Reply { matches, bytes, mapped }`. A mapped reply carries only `view<TAB>matches<TAB>offset<TAB>length` over the pipe. The client borrows the byte range until its next mutable channel operation. The server publishes a generation after writing. Both sides count successful mapped replies. Overflow and stream mode return ordinary framed data in a client-owned reusable buffer. Query errors allow another request. Framing failures invalidate the channel.

A cooperative client sends exactly one request and consumes its complete reply before sending another. Pipelining can overwrite the previous shared result. The Rust API enforces that lifetime by borrowing the channel.

## Mailbox

`Channel::mailbox` negotiates `mailbox-v1` on the same trusted endpoint. The server creates both mappings before sending the usual region name. The [control record](mailbox.md) handles the active request and answer. Oversized and parked transfers retain the existing pipe framing. The server serializes clients as before. A transport failure leaves the channel closed, while a query error permits another request.

## Immediate event waits

`Channel::parked` requests `park-v1`. Use this for blocking on both sides without a polling interval. `server_sleeping` samples the control record at one instant. A true value indicates the server has committed to the wait path. It may still be entering the kernel. An event connection retains the existing data limits and borrowing contract. See the [event pair](event.md).

`Channel::adaptive` combines the mailbox polling limits with paired events and skips client polling when waking a sleeping server. The server may run continuously between closely spaced requests. It parks after a quiet interval. Use `Channel::parked` to avoid polling entirely.

The public [edit helpers](edit.md) encode host-owned mutations using the existing single-request framing. They share the request limit and text checks. The service selects the interpretation at startup. No event handshake, mapping layout or reply contract changes in B15.

## Segmented replies

`Channel::segmented(name)` negotiates `split-v1`. Call `request_parts` to borrow two ordered byte slices and the match count. Either slice can be empty. The borrow lasts until the next mutable use of the channel. `Parts::copy_into` always materializes the entire answer in a caller-owned vector. Replies exceeding mapping capacity use the normal framed fallback. `request` remains available on a segmented connection and assembles a divided answer in the channel buffer.

```rust
let mut channel = ipc::Channel::segmented("search")?;
let mut owned = Vec::new();
let reply = channel.request_parts("auto\tlines\tTODO|FIXME")?;
reply.copy_into(&mut owned);
```

The AVX2 copy path reserves space for both slices first. For each slice of at least 16 KiB, copy the leading bytes to align the destination to a cache line. Stream eight unaligned vector loads to aligned stores per 256-byte group, prefetch in-bounds future source bytes, fence the stores and copy the remainder before extending the vector length. Shorter slices and CPUs without AVX2 use normal vector extension. Both paths overwrite every logical result byte.

Server sinks receive physical bytes plus optional patch metadata. Use `ipc::slices` for logical bytes. The listener can wait on the duplicated watch event and calls its handler with no request to drain pending changes. This idle work is outside the phase logger. Existing connection handshakes retain their single-slice replies.

## B17 shared copy routine

`append_slices` reserves space for both logical slices relative to the vector's current length and appends them in order. The embedded library can receive several output callbacks for one query. It clears once before searching. `Parts::copy_into` clears first and then uses the same append routine. This keeps the B16 large-copy path, including its alignment handling and store fence. No handshake or shared-memory layout changes.

## B18 owned results

[Lines](lines.md) keeps a private answer beyond the lifetime of a mapped reply. Each channel owns a unique reference-counted identity used to reject updates across connections. The service emits block packets through the existing reply channel. Plain `request` and `request_parts` retain their semantics. When the optional directory event fires, the listener runs the idle handler and can prefetch [shared result slots](shared.md) for segmented clients.

## B19 burst client

`Channel::burst` negotiates `burst-v1` for [bounded polling around activity](mailbox.md). It uses ordinary mapped packets, with pipe fallback for large replies. Existing transport names keep their original wire behavior. `run_watched` still accepts an optional single event and delegates to `run_events` for an arbitrary supported wait set.

The private `exchange_with` callback runs after request publication and any long pipe write. It allows [copy preparation](lines.md) on a burst connection. The response still uses normal bounds and publication checks. A client must connect to a service supporting the selected transport.

## B20 · Interruptible listener

`Listener::run_interruptible` accepts a callback with the optional query, a borrowed `Fn() -> bool` predicate and the sink. When processing a directory wake in burst mode, true means that optional preparation can end. Preserve any collected events. Actual queries and other transports receive a false predicate. The two-argument `run_events` interface delegates to this listener and ignores the predicate. No handshake or shared memory layout changed.

## B21 · Independent copy assembly

The public IPC crate re-exports [PendingCopy and CompletedCopy](lines.md#b21--overlap-the-independent-copy-with-the-service). Ordinary output and `Lines::copy_into` retain the original 16 KiB streaming threshold. The staged path selects 2 KiB because it handles one page or part of a page at a time. On AVX2, the existing kernel aligns the destination, streams complete 256-byte groups and fences before the scalar tail. Other copies use the slice extension path. The caller reserves capacity for the entire result or limits staging to the vector's current capacity before the pointer copy. The wire format stays at `blocks-v1`.

The final build checks remaining destination capacity before a streaming pointer write. The safe slice extension fallback can allocate if the available capacity is too small.

## B32

The opt-in Channel::overlap constructor requests overlap-v1. Both sides must support this negotiation. The blocks-v1 payload is unchanged. The [catalog host](../../../../tools/catalog/README.md#receive-only-changed-results-from-a-separate-process) uses the same listener, sink and client-side result pages. See [wait behavior](mailbox.md#b32).

## B32 follow-up

[Listener::poll_during_overlap](mailbox.md#polling-the-watcher) opts the server into extra idle callbacks while an overlap client is active. The callback must handle a poll with no new events and must return promptly. It may run before an event is signaled. The catalog opts in during serve. Existing listeners keep their prior behavior by default.

B32 also exports [PendingWindow and CompletedWindow](lines.md#owned-replies-with-a-movable-start). The client can pick the start of a complete private copy independently of the shared transport. The server uses the same block protocol for both choices.

## Dispatch source

Listener::run_dispatch distinguishes Dispatch::Poll for an active wait, Dispatch::Wake for a watched event returned by the OS wait and Dispatch::Request for a submitted query. The existing run_interruptible adapter maps Poll and Wake to None. The interruption callback and reply sink keep their previous contract. A wake indicates how the callback was entered. More than one event may have completed by the time the callback drains the watcher.

The optional [timing module](timing.md) exposes thread-local request measurements for diagnostic builds. It shares no data between processes.

## Buffered result stores

The private AVX2 append helper takes a compile-time store choice. Both loops align to 64 bytes, copy 256 bytes per iteration with unaligned source loads and prefetch the same source range. The streaming path issues an SFENCE after non-temporal writes. The cached path uses ordinary aligned stores. The 32-byte destinations stay aligned after the prefix. The fallback handles small inputs, insufficient spare capacity and CPUs without AVX2.

Only builds with `experimental-staging` add a [history of recent staging](lines.md#recent-output-buffers) for movable outputs. The state is local to the client and adds no shared-memory fields. Generic byte appends and final result assembly retain their original store policy.
