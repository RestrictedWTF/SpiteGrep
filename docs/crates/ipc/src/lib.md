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
