# Per-document trigram signatures

[Source](../../../../crates/engine/src/index.rs) · [Tree ownership](../../cli/src/tree.md)

Hash every overlapping three-byte window into a bit array. Round one bit per byte up to a power of two with an eight-byte minimum and 32 KiB maximum per document. The [vector builder](../../scan/src/trigram.md) uses a wrapping 32-bit multiply and high bits. Check at most the last 24 windows per required string. Collisions, saturation, cross-line windows and ignored windows can only admit extra documents.

An exact or mandatory string needs all tested bits. Either alternative may qualify for a literal pair. Both ordered prefixes must qualify. A short string or unsupported expression cannot exclude a file. This scalar test precedes the ordinary search, which can use SIMD and always verifies candidates. No postings, answer bytes or positions live in this index.

## B29

Query::requirement exposes a conservative filter independent of storage layout. Literal requires one byte string. Either permits either of two strings. Both requires both without promising their positions. All means no admissible rejection proof. Use it for the in-memory Signature and mapped [catalog](../../../tools/catalog/src/lib.md). A positive filter decision still requires exact matching.

## B30

`Query::exact_literals` returns a sufficient match condition for an exact anchor or a pair of literal alternatives. A mandatory substring of a richer expression does not qualify. The [line index](../../../tools/catalog/src/words.md) applies additional restrictions before using these bytes.
