# B5 summaries

[Source](../../../tools/lab/b5stats.py)

Require complete slots and rounds, the expected child mask, consistent output receipts and positive process durations. Report inclusive quartiles and the median of within-round arm time divided by queue time. Use the B4 bootstrap with 4,000 resamples and seed 81273 for the 95% interval. Above one favors queue. Intervals describe within-session variability and are unadjusted for multiple comparisons.

Check 32 traced launches per command, each pre-main decomposition, total wall-time identity, read duration bound, call count and transferred bytes. Report totals, arithmetic means and medians for available fields separately by workload. Missing observations stay absent.
