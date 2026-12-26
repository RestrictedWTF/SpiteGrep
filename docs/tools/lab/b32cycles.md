# Thread cycles and client delivery

[Source](../../../tools/lab/b32cycles.py) · [Commands](README.md#b32-client-observation-and-thread-cycles) · [Results](../../research/b32/cycles/README.md)

Record the program digests and logical processor inventory. Read the [paired timestamps](b32trace.md) and verify the [request boundaries](b32handoff.md). Each independent prime run has two seeds per tree and workload and 120 measured saves per seed after 12 warmups. Require the same serials, edited state, queries, counts, byte lengths and payloads across warm and parked passes. Every result is checked in the client. Only rows with nonnegative rounds enter the report.

The interval from service publication to applied changes is split at the later of service publication and staging completion, then at the client's observation of the ready response. Overrun is time from publication until staging returns if it is still running. Observe includes any remaining host work, synchronization, wait and delays before the client records readiness. Patch ends once the client has applied the result. The last part of the private copy remains a separate finish interval. These disjoint pieces must sum with all other phases to the close-to-finish wall time.

- workloads.csv preserves all nine first-copy and save-through-reply distributions.
- stages.csv shows elapsed times by tree. Handler, read, apply, full and transaction are aggregates. The remaining columns use the [handoff definitions](b32handoff.md) with the split above.
- late.csv includes every full timer at or above 100 µs and identifies its largest disjoint interval. Time values are ns. Fields ending in cycles are counter deltas.
- rates.csv compares cycles per elapsed ns within each clock and mode. Use intervals of at least 5 µs to limit distortion from timer granularity. Flag rates below half the median of all eligible intervals for the same clock and mode. This descriptive threshold affects no deadline, timing or workload counts. Use the handler entry processor for read and handler, the final client processor for full and finish.
- totals.csv summarizes by query. Low misses count a request once if either full or handler has a flagged rate. Handoff can precede both handler samples. Processor changes indicate different endpoints. Equal endpoints cannot prove the thread stayed there throughout.

The [Windows counter](../catalog/src/timeline.md#thread-cycles) provides no portable conversion to elapsed time. A low ratio is a reason to inspect the interval with a scheduler trace. It does not by itself prove a context switch, interrupt or driver attribution.

For late requests, lead is the signed gap in ns from the last recorded host preparation return to the start of submission. Blank denotes no marker. Prep overlap is the positive part of the reverse difference, including any wait for that callback to start. Success indicates a completed archive metadata probe. Sleeping describes the host state at the request swap. Client waited describes the separate answer event wait. Low flags are empty for intervals below 5 µs.

When both captures include context switches, switches.csv groups them by mode and interval. Each group reports how many intervals had at least one switch, the sum of observed switches and how many misses had none. All includes the entire eligible set. Miss requires the full timer to reach 100 µs. Slow requires the selected wall interval to reach 30 µs. Low uses the exploratory rate flag. Groups overlap.

Handle read using the enclosing handler counter and finish using the enclosing client counter. A positive enclosing count does not locate a switch inside the smaller phase. For handoff only consider preparations returning between save start and request submission. The corresponding counter includes the entire time from just before the preparation return marker to just after entry, which can include part of the save. A zero switch count cannot rule out an interrupt.

The per-processor table also groups by the Windows efficiency class in cpus.csv. Each sample contributes once to all, once to its processor and once to its class. Compare the groups separately. The initial pilot has no switch columns in its captures. Leave those fields blank in its late table and omit switches.csv.

Files.csv groups by the host entry processor's efficiency class or by the edit mask bit identifying the file. Read includes its stability checks. Transfer covers the byte loop. The last two columns count full misses and the subset whose largest disjoint interval was transfer.
