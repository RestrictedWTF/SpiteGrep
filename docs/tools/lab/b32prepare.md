# B32 · Preparing the cached file read

[Collector](../../../tools/lab/b32prepare.py) · [Experiment](../../research/b32/prepare/README.md) · [Commands](README.md#b32-preparing-a-read)

The two-argument form creates a new capture directory and records the CPU topology and hashes of the supplied host and driver. Each process sets SPITE_SIGNAL. The other two switches vary by trial. Each run uses a separate pair of CSV files and fails on driver errors. Use the one-argument form to analyze a completed capture offline.

The [trace join](b32trace.md) checks the edit schedule, result counts, serials and timestamp order. The [CPU report](b32cores.md) checks matching masks, queries and output sizes across all four trials. preparation.csv classifies each observed reply by the final collection callback.

* **Ready** means the path arrived during the save and the preparation callback returned by close. The callback can exit early when a query interrupts it.
* **Overrun** means the path arrived during the save and preparation ended after close.
* **Other** includes no early callback and collection outside the save.

Preparation spans collection through the end of the callback work. Spill measures the portion within the post-close dispatch interval, including time descheduled. Each is zero without a callback. File overhead includes both post-close metadata checks and the other work surrounding the timed transfer. Delivery ends after copying all results. No pre-close interval is added to the full timer. Transaction spans the entire save and query.
