# Session integration tests

[Source](../../../../crates/cli/tests/session.rs)

Drive the executable through live pipes. Wait for the banner and each reply before continuing. Check file sharing, release, missing paths, reload, zero bytes and fresh results. The live reader changes its input between requests and cycles through more patterns than fit in the cache. Exercise invalid commands and regex recovery, conflicting arguments, quit and EOF.

Read length-prefixed chunks as bytes on both paths. A 150,000-byte line forces multiple frames. The remaining input includes status-like records, invalid UTF-8, NUL, CRLF and a final unterminated record. Require the exact output, count and successful follow-up query.

The tree tests check empty trees, dot entries, nested paths, zero-byte files, repeated counts, large split records, ordering, snapshot staleness, mapped sharing, release and a new traversal. They also hold an exclusive handle during a two-worker reload and verify that a different file from the failed load is writable after the error.
