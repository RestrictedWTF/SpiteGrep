# B9 comparison and analysis

[Source](../../../tools/lab/b9stats.py) · [Launcher](../bench/src/watch.md) · [Report](../../research/b9/README.md)

`run` records executable identities, runs each service separately and verifies tree restoration. Seeds 911 and 913 run both watched save shapes for 600 measured rounds each per tree, reversing tree and save order. Seed 912 runs 60 measured rounds per tree for each of three controls. Exclude the 12 warmup edits per invocation from statistics. Retain them in the raw file.

Check expected run order, balanced version pairs, query permutations, positive timings, totals and payload lengths. The Rust launcher has already checked complete bytes. The analysis reports medians, nearest-rank p95 and p99, maximum and the number of first replies strictly below 300,000 ns. Repeat and write times are separate medians. Compute save-to-reply by adding write and first time within each row before taking a median. Aggregate rows pool raw timings. Use the script with a data directory argument to rebuild summary.csv offline.
