# B3 statistics

[Source](../../../tools/lab/results.py)

Require contiguous complete rounds, unique slots, correct CPU masks, positive durations and consistent output receipts. Check the log digests against B0. The sweep has 15 measured rounds. All other groups have 30. Report the arithmetic mean and median per B2 phase and verify each decomposed wall time exactly.

For the comparisons, calculate inclusive quartiles of process time in milliseconds. Divide each arm's time by the default B3 time in the same round, or the 256 KiB arm in the sweep. Summarize by median and bootstrap 4,000 median ratios with replacement using seed 43118. Report the 100th and 3900th sorted resampled medians. A ratio above one favors the baseline. Treat these as within-session intervals. They do not account for machine drift or multiple testing.
