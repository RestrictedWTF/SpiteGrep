# Watched Rust API

[Source](../../../../crates/cli/src/lib.rs) · [Usage and defaults](../../../../crates/cli/README.md) · [Integration tests](../tests/library.md)

The package exports `spitegrep` alongside the binary. `Searcher` owns a watched, byte-balanced [tree](tree.md), its worker pool and the [query cache](session.md). There is no CLI parsing, service or required protocol string. `&mut self` serializes updates and queries. Each query drains notifications before searching, preserving the same dirty-document and output cache logic as the service. `count` discards per-path formatted output and returns a matching-line total. `lines_into` writes all ordered records to caller-owned memory and returns that same total. A caller can reuse capacity across requests. Both use the default backend and automatic strategy.

The CLI runner is hidden from the public API documentation. The crate guide is also the rustdoc landing page and is compiled in the doc tests.

## Host-controlled edits

The [Editor](editor.md) reuses the Searcher option checks, owned documents, worker scheduling and query plans. Choose it when the caller supplies a complete ordered edit stream. Searcher remains the watcher-backed interface. [Usage and limits](../../../../crates/cli/README.md).

B16 keeps both embedded interfaces on ordinary owned snapshots. The additional retained-handle and event-wake policies are specific to the command service. Searcher concatenates logical slices from the cached answer, excluding the unused gap.

## B17 automatic search in the caller

Set `Options::retain_handles` to keep up to eight read handles across saves with compatible writers. This also opts the watcher into [queued notifications](watch.md). The default is false. A host can call `Searcher::rearm` after delivering a response to refill consumed slots before sleeping. It accepts no path, contents or query. Calling it is optional. The next automatic search still checks the directory.

`lines_into` clears the caller's vector and uses [append_slices](../../ipc/src/lib.md) for every callback, preserving all chunks and skipping any cache gap. The editor has its own snapshot and uses no directory notification queue.

The public Rust watcher uses on-demand draining. It does not register the service's eager IPC wait event. The queue is available whenever the host opts into shared readers.


The B23 [one-shot selectors](flags.md) and [formatting](output.md) are private to the command. Library users keep raw LF-delimited output and the existing inventory rules.

## B26

Re-export [PathOptions](disk.md) for a fresh search in a running process. This interface makes no changes to Searcher state.

## B32

The private watch import now references [spitegrep-watch](../../watch/src/lib.md). No library option or CLI command changes.
