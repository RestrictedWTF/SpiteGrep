# Service experiments and analysis

[Source](../../../tools/lab/b11stats.py) · [Launcher](../bench/src/delivery.md)

Use `run` after the fresh suite to verify binaries and B10 inputs, launch the matched service cases and summarize both suites. Pass a directory instead to regenerate process.csv and summary.csv offline from archived samples. The independent B10 fixture ledger supplies totals, output sizes and change labels.

Check row order, CPU experiment schedule, case balance, edit sizes, masks, oracle sizes, initialization times and matching schedules across arms. Include every nonnegative round. Report nearest-rank percentiles, strict counts below 100 µs and medians. Pair fresh times by suite, case and round. Bootstrap the median paired difference in milliseconds with 5,000 resamples. The interval describes these runs on this host. The speed ratio divides two marginal medians.

Use `colocated` after the main suite to bind both launcher and service to CPU 8 for B11 hot, mixed and resize cases. The server uses one worker under this control. Keep its rows in colocated.csv and its summaries in control.csv. This changes both scheduling and worker count. It cannot isolate a causal cost of any individual scheduler operation.
