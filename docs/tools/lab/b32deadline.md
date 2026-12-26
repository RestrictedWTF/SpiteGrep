# b32deadline.py

[Measurements](../../research/b32/wakerev/README.md) · [Commands](README.md#b32-page-order-on-wake) · [Trace join](b32trace.md) · [Timing intervals](b32cycles.md)

Read the existing pilot and dispatch measurements from the sibling cycles directory and both hosts in the current diagnostic comparison. Join each request to its host sample, verify the edit schedule, live read and phase order, and keep the original elapsed time as the sole pass criterion. Validate synthetic cases at exactly 100,000 ns and immediately below.

For each late reply, compare the host response preparation marker and the concurrent end of client staging to the same deadline. Count both if both timestamps are late. Otherwise count the branch that reached the deadline. When both timestamps precede the deadline, check response observation and line update completion in sequence. A remaining miss finished after the line update, including the final copy and the small difference between the outer timer and trace markers. The recorded host timestamp comes before the mailbox is signaled. The observation interval can include work on either side.

Write per-workload and pooled checkpoint p99s to deadlines.csv and the individual misses to crossings.csv. Each checkpoint is elapsed from the trace's close timestamp. The longest interval and the first marker at or beyond the deadline can differ. The diagnostic candidate also records page pairs visited in either direction. Check the reverse path requires an actual wake, read break and probe. The total visits are bounded by 64 per callback. Record coverage by tree and edit type in pages.csv.
