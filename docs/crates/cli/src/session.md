# Persistent file sessions

[Source](../../../../crates/cli/src/session.rs) · [Tests](../tests/session.md)

Run `spitegrep --session FILE` with pipes. The process opens a single regular file, prints `ready` and flushes. Send one UTF-8 request per LF or CRLF line. Separate the verb and regex with one literal tab. Only the first tab is structural. Use regex escapes for bytes that cannot fit on one request line.

| Request | Response |
|---|---|
| `count<TAB>PATTERN` | `ok<TAB>N` for N matching lines, including zero |
| `lines<TAB>PATTERN` | Zero or more data frames, then the same count response |
| `release` | Drop the file and mapping, reply `released` |
| `reload` | Drop the old source, open the path again and reply `ready` |
| `quit` or EOF | Exit without another frame |

Every response header ends with one LF. A data frame starts with `data<TAB>B` and LF. Read exactly B **bytes**, including the LF after each selected record. Resume header parsing immediately. Output can include CR, NUL, invalid UTF-8 and text identical to a header. Use a binary pipe reader. Flush occurs after each request. Read responses as they arrive to avoid filling both pipes.

An `error<TAB>message` line ends a failed request. Discard any data frames for that request. Unknown commands, bad regexes and read errors allow another request. A failed reload leaves the session released. Invalid request encoding, initial open failure or a broken connection can end the process. Treat EOF before the final status as incomplete output.

## File lifetime

Mapped mode holds a read-only file handle with Windows read sharing for the lifetime of the view. Use a stable ordinary file with no other writable views. The handle denies ordinary attempts to open it for writing or deletion. A zero-byte file retains its handle without a view. To replace a file, send `release`, wait for `released`, change the file, then send `reload`. Reload alone drops the current handle before reopening.

`--no-mmap` checks the path at open and reopens on each search. This allows a producer to update the file between requests. Concurrent writes during a scan may give inconsistent results. This mode retains a reusable read buffer.

Both modes keep up to eight recently used compiled patterns. A hit promotes the pattern. Every request scans the input again. No matches are cached. The response buffer drains at record boundaries once it reaches 128 KiB. Buffer sizes can grow to fit the longest record. The protocol expects a trusted local client.
