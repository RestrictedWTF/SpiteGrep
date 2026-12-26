# B0 process baseline

[Source](../../../tools/lab/baseline.py)

Reproduce the [Blood CLI corpus](https://github.com/anomalyco/blood/blob/1027cde1f1bfc477f68654c6a83f4d7cdc5b113a/apps/bdev/bench/cli/corpus.blood#L36-L68) from its field definitions and generator recurrence. Compare the file digest with the [published receipt](https://github.com/anomalyco/blood-benchmarks/blob/a093f1b164ce82a11b5e2d418816631dace3a19e/results/v0.0.17/cli-suite.json). The file contains 500,000 ASCII lines with LF endings. Field predicates and Python byte regexes must agree on every output byte.

Pass zero or more `label=executable` pairs. An empty list generates only the input. The driver uses a deterministic shuffle for cases and tools. It pins the parent at launch, checks the child's affinity through the CPython process handle and drains both pipes. Each child must exit successfully with empty stderr and exact stdout. The clock includes process creation, affinity checks, pipe handling and termination. Hashing and output comparisons occur after timing. Negative rounds are warmups.

The count switch counts matching lines. The lines mode writes whole selected records. Both run with one requested worker, no configuration file and color disabled. The search tools receive one file operand. No cache eviction occurs.
