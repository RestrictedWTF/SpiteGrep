# B12 statistics

[Source](../../../tools/lab/b12stats.py) · [Measurements](../../research/b12/README.md)

Pass a directory containing fresh.csv and edits.csv. Validate schedules and sample counts before summarizing. The edit checks include query balance, fixture masks, answer lengths, match counts, input lengths, timing order and phase sums. Compare every arm at the same seed, tree, case and round. Negative rounds remain in the raw files.

Compute medians and nearest-rank p95 and p99. In process.csv the ratio divides each arm's statistic by B12's corresponding statistic. For literal count bootstrap 5,000 sets of paired rounds and recompute differences between marginal medians and between marginal p95s. Positive savings favor B12. For phases.csv report arithmetic means for all requests and for the slowest 5% ranked by complete latency. These phase means add to the mean of the same requests.

B13 supplies a different service schedule to the same validator, preserving the B12 default when run directly.

B14 passes an explicit set of profile arms to the shared service validator. Multi-profile tables include the arm name. The B12 and B13 output schemas remain unchanged.

## B17 single requests

`service` accepts an optional set of arms with no repeat. Require exactly zero for their absent repeat measurement. All other arms still require a positive measurement. Keep matching each row against the same schedule, size, count, state mask and output length. Use the [B17 cells](../../research/b17/cells.csv) for ownership and delay-specific comparisons.

B18 supplies the number of measured rounds explicitly and retains the 360-round default elsewhere. Validate every warmup, shuffled block, query mask, expected count and size, timing boundary and optional phase sum. [B18](b18.md) documents when readiness already includes a complete owned result.
