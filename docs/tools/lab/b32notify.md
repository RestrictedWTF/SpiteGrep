# Comparing optional file signals

[Collector](../../../tools/lab/b32notify.py) · [Client and host](../catalog/examples/edits.md) · [Results](../../research/b32/notify/README.md) · [Commands](README.md#b32-read-signals)

Run with a fresh destination, release directory and warm or idle. Both settings copy the entire response with the movable client. The window arm uses retained readers and the directory queue. The signal arm also enables eight optional early read notifications. Both processes use the same executables and three registered expressions.

The [paired runner](b32window.md) schedules all six permutations in the warm trial and one pass in the 250 ms idle trial. The driver checks the parked state on every idle save. The [edit analyzer](b32.md) checks the schedule and expected matches. Additionally require every paired row to agree on edit data, hits, answer size and payload. The native client checks actual output bytes before accepting a row. Report all measured replies including outliers. With one argument the collector validates an existing capture and regenerates the summaries without starting a service.

The phases mode collects an independent 250 ms idle comparison with both clocks enabled. Compare the two arms in reverse order from the long release test on each tree. The capture includes the CPU table and file hashes. Join the two timelines with [b32trace](b32trace.md), then run [b32cores](b32cores.md) for CPU groupings and arithmetic sensitivity scenarios. The coverage report counts measured requests with positive armed and signal counts, callbacks during the save, all deadline misses and the subset that followed an early callback. Lead time is file close minus the last recorded collection timestamp for those early callbacks. An early callback can come from either event source. An armed count includes slots that remained active. The phases arm uses 36 measured rounds per seed, with a separate binary from the release timings.

The current release driver records both sides of file close. Where these timings are present on every row, emit pooled.csv alongside the original post-close summary. Recompute the three percentiles from individual measurements for each interval. The same workload and pattern identities apply to all three clocks. See the [paired results](../../research/b32/clocks/README.md).

Traces, phases and report accept an optional arm pair for the [parked preparation trial](b32gate.md). The default remains window and signal so that all historical captures keep their original interpretation.
