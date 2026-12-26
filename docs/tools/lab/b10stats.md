# Comparing delivery and cache pressure

[Source](../../../tools/lab/b10stats.py) · [Driver](../bench/src/delivery.md) · [Results](../../research/b10/README.md)

`run` hashes the four binaries, verifies the three inputs and runs the matrix one service at a time. Seed 1011 runs in forward order. Seed 1012 reverses the order and reshuffles. Every invocation excludes twelve warmup edits and records all further samples. The code checks version masks, balanced permutations, aligned schedules, input sizes, reply receipts and timing order. The Rust driver has already compared the complete bytes. Recheck tree digests after shutdown.

The query column includes numerical IDs and pooled rows. `changed` and `same` compare the independent oracle digests for the requested query immediately before and after that edit. They refer to answer content, independent of the query requested last. Summaries give medians, nearest-rank tails and counts strictly below 100,000 ns. The inclusive median adds each sample's write to its first response before aggregating. A channel setup time repeats in every raw row of one invocation. Count it once using round zero. Use a directory argument to recompute summary.csv from the archived samples without launching services.
