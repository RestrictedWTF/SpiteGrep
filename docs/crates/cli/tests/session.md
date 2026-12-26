# Session integration tests

[Source](../../../../crates/cli/tests/session.rs)

Drive the executable through live pipes. Wait for the banner and each reply before continuing. Check file sharing, release, missing paths, reload, zero bytes and fresh results. The live reader changes its input between requests and cycles through more patterns than fit in the cache. Exercise invalid commands and regex recovery, conflicting arguments, quit and EOF.

Read length-prefixed chunks as bytes on both paths. A 150,000-byte line forces multiple frames. The remaining input includes status-like records, invalid UTF-8, NUL, CRLF and a final unterminated record. Require the exact output, count and successful follow-up query.

The tree tests check empty trees, dot entries, nested paths, zero-byte files, repeated counts, large split records, ordering, snapshot staleness, mapped sharing, release and a new traversal. They also hold an exclusive handle during a two-worker reload and verify that a different file from the failed load is writable after the error.

B8 exercises incremental additions, renames, deletions, empty-to-populated snapshots, no-op refresh and same-size updates with restored timestamps. Locking an unchanged file verifies reuse. Locking a new file verifies recovery after a failed merge. Compare two schedules on uneven inputs, verify changed partitions and exact ordered output, and reject incremental updates to a mapped tree.

Index a tree with an absent query, replace a file and check the cached answer, an uncached anchored search and removal of the old term. Worker cut tests in [tree](../src/tree.md) compare retained boundaries with fresh partitions after deterministic resizes.
