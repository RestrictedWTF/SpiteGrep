# Line search

[Source](../../../../crates/engine/src/lib.rs)

Auto can skip regex compilation for a short plain literal. Other queries keep a compiled bytes regex. Reference checks each LF-delimited line. Unsupported plans use that path automatically. Sparse, fused and filtered use the same [pair classifier](../../scan/src/lib.md) on tiles with one byte of overlap. Sparse and filtered locate a candidate's containing record with memrchr and memchr. Fused reads nearby newline bits and searches beyond tile edges as necessary.

Verify each candidate line once, then advance the search floor beyond its end. Filtered always delegates verification to the regex. A literal plan can accept a full prefix hit directly and checks the whole line with the regex on a false prefix. The [ordered verifier](plan.md) handles multiple occurrences and field ordering on ASCII. Non-ASCII records use the regex.

Search emits borrowed records without LF and returns a u64 count. Stream starts with 256 KiB, processes the complete prefix through the last LF and retains the suffix. It doubles capacity for long records and processes the final unterminated record at EOF. Memory usage can grow with the longest line. Read and callback errors propagate.

## Automatic planning

For two LF-free literal alternatives up to 32 bytes, Archmage visits candidate starts in order. Auto uses a [sampled probe](../../scan/src/probe.md) and First forces the B3 initial-byte scan. Both share the same full-literal verification. For lengths up to eight and sufficient remaining input, compare a single little-endian word under two length masks. Use safe prefix checks near EOF and for longer alternatives. Count only needs the next LF after a full match. Output also recovers the preceding boundary. An unsuccessful probe advances to the next candidate. The sampled offsets apply only to this chunk. They do not affect verification or ordering.

If the earlier plans fail and a [required literal](plan.md) exists, use a [SIMD probe](../../scan/src/trigram.md) on Archmage for anchors up to 64 bytes. Auto switches to memmem on slices of at least 4 KiB. Use `--strategy=trigram` to retain three-byte probes on larger slices. Longer anchors, First and other backends also use memmem. Verify the complete anchor and, for a nonliteral pattern, the whole candidate line. This covers mandatory text anywhere in a top-level concatenation. Otherwise use line-by-line regex checks. The count method and buffered count specialization suppress emission. The buffered API reuses the caller’s nonempty scratch vector across files. The shared `chunks` driver delivers only complete records until EOF, so a consumer can maintain per-file line numbers. Automatic exact counts on slices of at least 4 KiB use a dedicated finder loop that advances past the next LF without recovering line starts.

## B25

Automatic plain literals accept lengths 1–256. Exact counts choose the [short counter](../../scan/src/brief.md) when a one KiB prefix has at least two occurrences in a block of at least four KiB. Trigrams remain limited to lengths 3–64. The [case guard](case.md) allows the [folded probe plan](../../scan/src/fold.md) for simple case-insensitive literals on eligible blocks. The callback emits at most one line per hit line and returns the next eligible position.

## B29

Export [Requirement](index.md#b29) for use by separate candidate filters. Existing automatic search and explicit strategy selection continue to verify matching lines.

## B31

Automatic [simple pairs](plan.md#b31) omit the regex. SIMD probes of short pairs already check every candidate. The general pair path still checks the remainder of a line if its first candidate has the right prefix but the wrong suffix. Verify the two complete byte strings there. Explicit filtered mode continues to use the regex. Nonmatching prefixes must never skip a later hit.
