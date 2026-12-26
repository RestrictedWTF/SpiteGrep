# Processor counter and interrupt summaries

[Analysis](../../../tools/lab/b32dpc.py) · [Collector](b32cpu.md) · [Findings](../../research/b32/handoff/README.md#processor-observations)

Run `python tools/lab/b32dpc.py docs/research/b32/handoff` to regenerate processors.csv from the 15 one-second readings per processor. The median row is the median across 24 per-processor means.

With the two original B20 merged ETLs and trace statistics present in target/b20/trace and target/b20/updated, append `--b20` to regenerate b20.csv using the local xperf summary action. The analyzer requires zero lost buffers and events and exactly 24 usage columns. It sums module times in µs separately for interrupts and DPCs. It retains dxgkrnl.sys, nvlddmkm.sys and the aggregate of all other rows. The graphics fraction is the sum of the first two columns divided by the total within a single event kind and processor.

The kernel captures predate these search tests. There is no event-level join between the B20 and B32 measurements. The report exports only timing statistics. Keep the raw system traces out of the repository.
