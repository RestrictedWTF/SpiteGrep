# B19 · Delivery distributions

[Plot generator](../../../tools/lab/b19plot.py) · [Matched rows](../../research/b19/paired.csv) · [Chart](../../research/b19/delivery.svg)

The chart takes the common scheduled prefix of each run in the [comparison](b19.md). Each point is the fraction of all those observations completing strictly below the specified time. Draw points at whole microseconds through 300 µs and connect them for readability. Slower samples stay in the denominator. The red guide marks 100 µs. The labels show the measured share at this cutoff.

The left panel includes all work through ready pages and the right panel extends the same timer through a complete second copy. These are pooled distributions. Use the per-case nearest-rank results to judge p99. Running the B19 comparison rebuilds the SVG with the Python standard library.
