# B32 · Post-idle timeline viewer

[Generator](../../../tools/lab/b32wake.py) · [Analysis](b32cores.md) · [Timings](../../research/b32/wake/README.md)

Run `python tools/lab/b32wake.py docs/research/b32/wake report.html` after verifying the summaries. Open the resulting file locally. It embeds the joined records and needs no network access. It uses the CPU sets recorded on the measurement machine.

Choose a trial by its table row, then filter by tree, edit, host class, notification timing or query. Inspect samples with the pointer or focus the chart and use the arrow keys. A selection starts at the nearest-rank p99 for that group. The table's p99 with save included uses a separate sort of the transaction times. Filtering affects all trials at once.

The stacked phases represent consecutive wall-time intervals. Update and emit combines the two work intervals after refresh. Delivery ends after private result assembly. Hover text and table quantiles use the independent elapsed timer. The 250 µs display cap applies only to the plotted heights.

For the [changed-line follow-up](../../research/b32/lines/README.md) substitute `docs/research/b32/lines` as the input. This mode reads the prior control from its sibling wake directory and checks that both recorded CPU topologies match.

For the [read preparation trials](../../research/b32/prepare/README.md) pass `docs/research/b32/prepare`. The request details include total callback preparation, its overlap with dispatch, kernel transfer and other file work. These timings are subdivisions or overlapping intervals. The stacked chart still covers the post-close path exactly once.

Use `docs/research/b32/window/trace` to compare [private result starts](../../research/b32/window/README.md) with the same optional signals and ordinary prefetch. Each trial has a separate host process per tree.
