# A mapped corpus and transposed trigram rows

[Source](../../../../tools/catalog/src/lib.rs) · [Decision](../../../decisions/0029-catalog.md)

A document has a nonempty UTF-8 key and raw bytes. Require strictly increasing keys. Split the index into one row for each bucket of the existing trigram hash. Each bit in a row identifies a file. Use the scan crate’s builder to mark one file at a time and transpose the set bits. The table uses 2^bits × ceil(files / 64) words. Only 10–18 address bits are permitted. Reject oversized input before serialization. Serialized data is limited to one GiB plus a 16-byte checksum.

Create a new file with no sharing and sync it before reporting success. A failed write can leave a partial file. The reader retains its read-sharing file guard with the read-only mapping. Use only private archives built by this tool on a stable local filesystem. XXH3-128 covers the serialized payload for accidental corruption. It does not establish trusted provenance. Checked rkyv access and a second schema check enforce version, row dimensions and sorted names. The archive contains all source bytes and inherits their sensitivity.

A snapshot view borrows the validated memory. A reconciled view borrows a separately supplied, sorted set of documents. Compare names and contents exactly. Old ranks translate to new positions only for identical files. A missing rank skips that file. A changed or added live file bypasses the negative filter. This gives a consistent view of the supplied bytes. The optional filesystem reader visits files sequentially and cannot make a multi-file read atomic.

Intersect at most the final 24 trigram rows of each required literal. Combine operands using the query's [requirements](../../../crates/engine/src/index.md). Accept every file when a proof is unavailable. Verify each candidate through the search engine. The row layout changes the work to select candidates while leaving the final matching semantics intact.

## B30

Use [Catalog::words](words.md) on a validated mapping to build a reusable in-memory line index. The mapping format stays at version 1. Neither the file nor ordinary snapshot queries pay for postings.

## B32

Retain the source generation digest after validating the archive. Items may own live replacement data or borrow saved bytes. Reconciled views record whole-file ranges for nonindexed documents. The [watcher](live.md) narrows those ranges on incremental refresh. A candidate already admitted by the saved trigram filter appears only once after adding live files.

The phases feature exposes [timeline](timeline.md) so the independent caller and server use the same counter conversion.
