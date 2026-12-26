# B4 summaries

[Source](../../../tools/lab/b4stats.py)

The process summary requires five warmups plus 30 measured samples, complete slots, matching receipts, fixed affinity and no duplicates. Report milliseconds and the median of per-round arm time divided by auto time. Resample 30 round ratios with replacement 4,000 times using seed 81273. The 100th and 3900th ordered bootstrap medians bound the reported interval. Values greater than one favor adaptive search. Intervals describe one session and do not adjust for multiple comparisons.

The detail summary checks complete round sets and instrumented launch accounting within two nanoseconds of rounding. Report inclusive quartiles of each counter or timing. The three phase medians need not sum to the median total. Do not add Popen time to the launch phases.
