# Editor differential test

Compare indexed and cached output with an independent uncached whole-document reader after each batch and after two accumulated edits. A 600,000-byte fixture covers the last unbounded slot, long lines, exact cuts, boundaries removed and inserted, invalid UTF-8, CRLF, empty input and regrowth. Compare ordered output and matching-line totals with anchored, literal and alternation patterns. Exercise out-of-order, overlapping, empty, overflowing and out-of-bounds batches and check that disk bytes remain unchanged.

A deterministic second test runs 200 batches of four splices around 8 KiB cuts. Build the reference buffer by forward concatenation, scan its raw lines with literal windows and compare both counts and prefixed bytes for alternating queries.
