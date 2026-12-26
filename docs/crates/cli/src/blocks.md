# Line-aligned blocks

A document has up to 64 slots. For cut k, take the first LF at or after byte k × 8192 − 1 and include it in the preceding block. The last slot takes everything left. A long line can span several cut points. Empty intervening blocks keep their numbers. Empty input still has one addressable slot. This partition only applies to LF-delimited search.

`visit` walks the bits set in a dirty mask. For a skipped run it finds just the last skipped cut. A cut past EOF yields the file length, so visiting a slot lost to shrinking replaces its old result with an empty one.

`changed` checks exact byte equality of corresponding old and new slices on filesystem refresh. `affected` uses pre-edit coordinates when the host supplies edits. Start with the slot containing the beginning of the affected line, which may precede the slot containing the edited byte. Include the block at the end of the removed range in case line boundaries move. On any length change, invalidate through the end of both versions. Union masks across the batch and across successive edits to a cached query.

The module tests joined output across large lines, truncation, regrowth and empty input. [Editor integration](../tests/editor.md) compares the resulting cache with whole-document search.

## B16 comparison

The AVX2 build compares equal-length blocks by OR-reducing the XORs of eight unaligned 32-byte vectors per complete 256-byte group. Any differing bit survives. Compare the final partial group exactly with slice equality. Builds without AVX2 in their compilation target use slice equality throughout. The eager watcher issues a cache prefetch per 64 bytes of a previously loaded document. No hash, sampling or prefetch result establishes equality.

## B17 retained reads

Issue a temporal prefetch at 128-byte intervals within the previous document prefix for queued reads. Keep the eager idle callback at its B16 stride of 64 bytes and avoid a second pass before the read. This reduces hint count and lets the retained path start issuing hints before the new read. The [tree](tree.md) caps this work at 512 KiB. Every byte still participates in the exact comparison for equal-sized blocks. No individual gain is attributed to the stride in the combined benchmark.
