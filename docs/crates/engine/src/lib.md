# Line search

[Source](../../../../crates/engine/src/lib.rs)

A Query keeps a compiled bytes regex for every pattern. Reference checks each LF-delimited line. Unsupported plans use that path automatically. Sparse, fused and filtered use the same [pair classifier](../../scan/src/lib.md) on tiles with one byte of overlap. Sparse and filtered locate a candidate's containing record with memrchr and memchr. Fused reads nearby newline bits and searches beyond tile edges as necessary.

Verify each candidate line once, then advance the search floor beyond its end. Filtered always delegates verification to the regex. A literal plan can accept a full prefix hit directly and checks the whole line with the regex on a false prefix. The [ordered verifier](plan.md) handles multiple occurrences and field ordering on ASCII. Non-ASCII records use the regex.

Search emits borrowed records without LF and returns a u64 count. Stream starts with 256 KiB, processes the complete prefix through the last LF and retains the suffix. It doubles capacity for long records and processes the final unterminated record at EOF. Memory usage can grow with the longest line. Read and callback errors propagate.
