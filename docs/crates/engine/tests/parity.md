# Search parity

[Source](../../../../crates/engine/tests/parity.rs)

Use an independent split-inclusive line loop and regex::bytes oracle. Compare counts and ordered record bytes for every strategy and available backend, both in memory and across limited reads. Assert both benchmark patterns select their intended plans. Include different literals and numeric ranges, invalid UTF-8, NUL, CRLF, reversed fields, later valid hits, empty lines, absent final LF, offsets around 32 KiB boundaries and a record larger than the stream buffer.

B3 adds automatic strategy and count-only checks. The held-out expressions exercise longer alternatives, a single literal, a literal followed by a range and mandatory text after a group.

B4 compares auto and forced first-byte search to the same independent oracle on many common-prefix near misses, different branch lengths, repeated candidates and matches across 511, 512 and 513 byte read boundaries. Also check the count-only specialization.

B11 adds forced trigrams and checks that a positive oracle result passes the signature. Sweep offsets across multiple SIMD blocks with invalid bytes, multi-byte literals, repeated matches, long anchors, optional text, misses and an unterminated suffix.

B12 exercises short exact counts over long dense lines and validates the ordinary regex path on wildcard, escaped, anchored and alternate expressions.

## B31

Run the same regex oracle and all available backends on false prefixes followed by true hits, unequal alternatives, equal strings, 2–257 byte branches, escapes, extra or empty branches, wildcards and invalid source bytes. Check streamed chunks as well as contiguous counts and lines.
