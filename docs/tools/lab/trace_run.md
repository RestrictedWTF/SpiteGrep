# Traced launches

[Source](../../../tools/lab/trace_run.py)

Use the saved B4 entry example and the hash-verified B0 input. Request the [trace controller](capture.md) through Windows UAC. Keep the benchmark at normal privilege on the B4 logical CPU. Discard one version and one count warmup. Alternate the order of 32 pairs. Verify exit code, affinity, output, tick order and the expected version. Record private process IDs and QPC timestamps under target/b5/trace. Always signal completion even on failure. Keep these diagnostic runs separate from the competitive benchmark.
