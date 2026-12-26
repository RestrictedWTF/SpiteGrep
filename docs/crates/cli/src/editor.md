# Editor-owned search

[Library usage](../../../../crates/cli/README.md#editor-owned-buffers) · [Wire format](../../ipc/src/edit.md)

`Editor::open` loads one owned snapshot with the same query capacity, worker, index and result options as Searcher. It retains a relative-path lookup table and no watcher. The caller owns the source of truth. Use the original relative name, including case. Reopen for external changes, changes to the file list or an uncertain revision history.

`apply` checks the expected global revision and file membership, then delegates to [Tree](tree.md). One batch changes one file. Revisions begin at zero. `lines_into` copies all path-prefixed lines into the supplied vector, clearing it on error. `count` returns matching lines.

The service accepts `revision`, `count`, `lines` and compound `edit` requests. Read the revision from the reply's matches field. Invalid operations and invalid patterns fail before mutation. Once applied, a revision stays committed even if publication or receiving the reply fails. Query the revision before replaying and resynchronize if another writer or a restart is possible. This interface assumes one authoritative writer. It provides no persistent history or disk synchronization.

B16 copies the two logical result slices in order into the caller's buffer. The gap inside the result cache stays private. The editor protocol and revision rules are unchanged. The [segmented IPC client](../../ipc/src/lib.md) can consume the same logical slices directly.
