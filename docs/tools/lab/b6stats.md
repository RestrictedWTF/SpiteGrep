# B6 analysis

[Source](../../../tools/lab/b6stats.py)

Read CSV samples from a directory. Validate rounds, arms, slots, positive durations, the expected crossover module state and QPC phase sums before producing aggregates. Exclude negative rounds. Durations in the summaries are milliseconds. Metric names ending in `_ns` refer to the raw columns.

`summary.csv` reports medians and inclusive p95 by arm, seed, query, mode and phase. `launch_first` and `launch_two` add readiness and request durations within a session before taking the median. They exclude client bookkeeping between requests.

`startup.csv` pairs each left and right observation by round. Subtract excluded from present for treatment blocks and left minus right for controls. Pool both treatment directions for the final four rows. `launcher.csv` pairs the Python and Rust medians within each block and shows the same Python minus Rust estimate beside each distribution. Use the [B4 bootstrap](b4stats.md) with 4,000 resamples of paired differences and seed 81273. The interval describes sampling variability within this experiment. It does not cover variation across machines or days.

Validate six strictly increasing elapsed readings in each `series.csv` session and the alternating starting pattern. Pair the two session modes within each round. In `crossover.csv`, show cumulative medians and the paired streaming minus reuse interval for each starting order and for both orders combined.
