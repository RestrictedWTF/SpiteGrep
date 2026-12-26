# 0011 · Choose worker budgets and filter cold queries

Accepted for B11. [Measurements](../research/b11/README.md) · [Previous decision](0010-delivery.md)

## Worker budgets

Honor explicit `-jN` even when the machine has more CPUs. Without a flag use available logical processors up to 24 on directories. A worker sweep on the lab i7 favored more concurrent opens on small files. The cap limits scratch buffers and threads. It is a heuristic for this host. A regular streamed file gets up to eight workers with one worker per complete 4 MiB and a minimum of one. The automatic file path can fall back to streaming when a Windows writer prevents a stable read-sharing guard. Ordered parallelism buffers output. Use `-j1` when streaming latency or output memory matters.

## Exact cuts after edits

Keep byte totals beside the ordered ranges. Stage all reads first. After successful reads, update the affected totals by file-length deltas. For each interior cut compute its new target as the integer part of total bytes times cut number divided by worker count. Test the two neighboring feasible positions by subtracting the preceding file size or adding the following one. If the current position is strictly closer than both, monotone prefix lengths prove that no farther feasible cut can win. Apply this argument in order because each previous cut constrains the next one.

Rebuild using the original algorithm on ambiguous ties, zero total or a possible move. Membership changes also rebuild. Equal-file scheduling needs no work beyond updated totals on resize. Empty byte schedules now allocate every feasible worker so later growth can activate every range. The common update checks at most two file lengths per interior cut, with no new prefix vector.

## Cold searches

Search for mandatory LF-free anchors derived from regex syntax. Test every candidate against the full literal and check the containing record with the regex for nonliteral expressions. Exact count can advance straight to the next LF. A three-byte AVX2 probe is useful for short slices. Retain memmem from 4 KiB after a per-document sample and sparse byte scan regressed on larger files. Keep `--strategy=trigram` available as a controlled comparison.

A separate `--trigram-index` pays an initial pass and extra memory for a signature per document. It is opt-in because service startup and dense patterns can outweigh filtering. Document replacement invalidates the signature by ownership. Only full worker scans need to rebuild it. Cached results can be patched directly without paying that cost. A matching signature cannot establish a match by itself.

## Evidence boundaries

The four fresh process cases include startup, reading, matching and output to NUL with no application cache. Only the resident service experiments may reuse documents and answers. Keep cold misses, immediate repeats, mapped readiness and client-owned bytes separate. Report failures to meet latency targets alongside median improvements.
