# Local search transport

[Source](../../../../crates/ipc/src/lib.rs) · [Client examples](../../../decisions/0008-refresh.md)

The server opens one Windows byte-mode named pipe at `\\.\pipe\spitegrep-NAME`. Use 1–64 ASCII letters, digits, underscores or dashes for NAME. The first-instance flag rejects duplicate names. Pipe creation requests rejection of remote connections and a protected access list granting access to the process token's user SID. Clients request identification-level impersonation. Use a trusted local account and a name you control. A name does not authenticate the server to the client.

Each connection carries one UTF-8 request terminated by LF, with a maximum of 1 MiB before LF. A raw client sends `auto<TAB>count<TAB>pattern` for automatic refresh or `changed<TAB>relative-path<TAB>count<TAB>pattern` for one known edit. Substitute `lines` for full records. Plain `count` and `lines` query the existing snapshot. The single word `stop` shuts down the server. Read [response frames](../../cli/src/session.md) through the terminal status, then close. A failed request invalidates any earlier data frames.

`ipc::request` connects, sends the line, uses a 64 KiB buffered reader to pass available slices directly to a writer, consumes exactly each declared payload length, and returns the total matching lines. It retries a busy endpoint for a limited time. The listener processes one connection at a time and waits for the response to drain. A stalled local client can hold up the service. There is no idle timeout. Run as an ordinary user for trusted local development. No network listener, autostart or installed Windows service is required.
