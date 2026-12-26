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

Both single-file modes keep up to eight recently used compiled patterns. A hit promotes the pattern. Every request scans the input again. No matches are cached. The response buffer drains at record boundaries once it reaches 128 KiB. Buffer sizes can grow to fit the longest record. The protocol expects a trusted local client.

## Directory sessions

`spitegrep --session --tree -j4 DIR` takes a directory snapshot. It retains the [worker pool and file contents](tree.md) until `release`, `reload` or shutdown. The default reads each file once and leaves it writable. `--no-mmap` selects this same tree behavior. Use `refresh` to reconcile additions, edits and deletions, or `reload` to rebuild from scratch. Keep the directory stable during loading if consistent versions matter. A failed reload leaves the session released, including any views opened by other workers.

`--mmap` uses a guarded view per nonempty file and a read handle even for an empty file. Keep the directory stable throughout the session. Release before editing or replacing files. Consider the number of open handles on large trees.

**Tree count requests also emit data frames.** The payload matches directory CLI output. Each positive file contributes `path:N` for count or one `path:line` per selected line for lines. Read each payload by length and concatenate them. Tree frames can split records at 128 KiB. The terminal `ok<TAB>N` reports matching lines across all files. An empty tree or zero hits yields only `ok<TAB>0`. Compiled queries are shared across workers and survive reload. Per-document counts survive only while the same document and query remain cached.

## Incremental updates

| Tree command | Result |
|---|---|
| `refresh` | Reconcile added, modified, renamed and removed paths with the owned snapshot |
| `refresh<TAB>path` | Force a reread of one existing root-relative file using its exact tracked spelling |
| `layout` | Return `layout` followed by one tab-separated `files:bytes` field per active range |
| `auto<TAB>count<TAB>pattern` | Drain the watcher or reconcile metadata, then answer the query |
| `changed<TAB>path<TAB>count<TAB>pattern` | Reread one tracked file, then answer the query |

The two combined forms also accept `lines`. An explicit successful refresh replies `refreshed<TAB>loaded<TAB>removed<TAB>bytes` with file counts and bytes reread. A failed refresh returns an error and retains the previous snapshot. It does not run the attached query. A mapped tree requires release and reload for updates.

A metadata pass compares size, creation time and last-write time. Same-size rewrites that preserve both timestamps may go unnoticed. Force a reread for that path or use `reload`. Additions and deletions require the inventory pass. Use raw `count` or `lines` only when the caller wants the current snapshot. The [service](../../ipc/src/lib.md) uses the combined forms for ordinary clients. `--cache-counts` and `--cache-lines` control [output reuse](results.md) independently. Services watch by default. Standard-input tree sessions use metadata unless `--watch` is set. With either setting, only `auto` selects automatic refresh. See [watch semantics](watch.md).

## Persistent client session

`--connect=NAME --shared --session` negotiates one [channel](../../ipc/src/lib.md) and prints `ready`. Send `lines<TAB>pattern` or `count<TAB>pattern`. The client prefixes each with `auto<TAB>` and converts replies into the same data and status frames used by tree sessions. Send `quit` or close stdin to release the channel. The service stays alive. Reconnect on transport failure.

The session passes byte slices to a sink, together with a dirty interval when the tree has a cached result. File sessions, standard output and ordinary pipe clients use length frames. Tree sessions and servers can retain 1–64 compiled patterns. Evicting one allows its weakly keyed results to expire.

The [library](lib.md) and the wire command handler reuse `Queries`. A hit promotes the compiled query to the front. On a miss, compile before evicting the least recently used entry. Result entries reference compiled queries weakly.

The service can duplicate the tree notification event and call the tree's idle handler between requests. Only the normal request path updates the snapshot. The stream session frames the two logical output slices in order, skipping any internal result-cache gap.

## B18 block requests

`Channel::update_lines` uses the automatic prefix on every call. The session applies normal filesystem refresh before splitting the revision from the pattern and looking up its compiled query. The underlying `blocks-v1` operation requires a tree with line caching. The request uses a version token from the previous response and has no fields for changed files or content.

## B19 event collection

`Session::events` returns owned duplicates of every active watch slot, or an empty vector when no directory is watched. `idle` forwards a maintenance result to the listener. A nonzero result opens a short polling window on the opt-in burst transport. A zero result indicates refill, so the listener can return directly to the kernel wait. A normal request always performs the automatic check before obtaining results.

## B20 · Yielding to an incoming search

The private session's `idle` accepts a borrowed predicate from the listener. Only the active tree uses it. A query still runs automatic refresh before accessing its cached results. The predicate carries no path, text or editor revision.
