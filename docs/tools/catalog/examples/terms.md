# Changing-query driver

[Source](../../../../tools/catalog/examples/terms.rs) · [Commands](../../lab/README.md#b30)

Run on the B29 inputs with a 16-bit archive. Verify a mapped snapshot against an independent byte search for each pattern. For count compare totals. For full lines compare every byte including names and terminators. The reference first skips documents containing neither literal. It does no filtering through an index.

Rotate the four combinations of mapped rows or line postings with counts or full lines over four timing positions. Use permutations of 0, 1, 3, 2 with a modular offset so each ordered pair of distinct arms occurs once as neighbors in four rounds. Fixed cases start with a compiled query and exclude four warmups. For changing queries draw unique patterns from sorted distinct 10–48 byte ASCII runs beginning with a letter. Use whole strings, remove two bytes from each end, append a synthetic absent suffix, or combine two strings. Check actual presence or absence. Each arm compiles each new expression inside timing. Check the joined query digest in build.csv to identify the set without publishing local input files.

Live cases change a 4–8 KiB document in memory. The insert case also removes the last document and adds a new two-hit document. Reconciliation precedes timing. Reload unmodified inputs for the changing stream. Run against stable, read-only sources.

## B32

Pass an optional final path to a saved posting file. Open the mapping before timing attachment. Build time then covers posting validation and scratch setup. The independent [reopen driver](reopen.md) includes both file opens.
