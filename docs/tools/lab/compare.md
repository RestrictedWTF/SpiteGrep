# B2 analysis

[Source](../../../tools/lab/compare.py)

The standard-library script checks that all expected cells have five warmups and 30 measured rounds with no duplicates. Validate per-process output lengths and digests against the B0 receipts. Divide resident batch duration by iterations before taking inclusive quartiles. Process duration is wall time in milliseconds for one invocation.

For each measured round divide the arm time by the corresponding Archmage sparse time. Report the median of those ratios and the 100th and 3900th ordered medians of 4,000 bootstrap resamples of 30 ratios with replacement, seed 20261227. A value above 1 favors Archmage. The paired statistic may differ from dividing two displayed medians. These intervals describe round variation within this sample. They do not account for host drift, workload choice or multiple comparisons.
