# Summaries

[Source](../../../tools/lab/summary.py)

Read the B0 and B1 CSV files in the selected directory. Exclude the five negative warmup rounds. Require one positive sample per arm in every round from zero to 29. Calculate inclusive quartiles and the median.

B0 ratios divide the rg16 time by the arm time in each round. B1 divides the arm throughput by the Rust intrinsic throughput. A ratio above one favors the arm. The interval uses percentiles from 4,000 fixed-seed bootstrap resamples of paired ratios. Treat the intervals as exploratory. The calculation does not remove thermal drift or correct for multiple comparisons.

The script resets the seed before B1. A directory with only b1.csv can reproduce the follow-up in isolation.
