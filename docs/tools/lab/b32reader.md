# Timing two file preparation experiments

[Source](../../../tools/lab/b32reader.py) · [Measurements](../../research/b32/reader/README.md) · [Lab steps](README.md#b32-file-read-experiments)

The worker family runs shadow then control. A candidate is late if the helper has not handed off its allocation by the time the listener checks. This classification is independent of the 100 µs full-reply deadline. The native client checks replies, and the shadow server also compares all accepted candidates against actual post-dispatch reads. The worker thread reports its timestamps only on results received in time. A stamp rejection or a failed read cannot produce a verified candidate.

The prime family runs page, control, stamp and copy. The warmed field is zero for no action, one for a successful stamp query or the returned byte count for a prefix read. Actions count successful preparations in this family and submitted jobs for the worker family. The analyzer checks the [shared timeline](b32trace.md), matches paired inputs and output dimensions, counts callback time overlapping the request and separates read transfer from other file work. Each family uses a different scratch host. Compare against the control in the same family.

The nine-workload comparison includes the control, stamp and copy CPython runs from the pilot plus paired runs on CPython 725 and Blood. The 4 KiB page trial remains CPython-only. The same host and driver run all archive trials. The [CPU group](b32cores.md) and [stage](b32trace.md) analyzers filter to the three complete arms. The output in combined.csv sums the number of actual archive bytes read by the copy arm, including only measured requests. It excludes warmup and reset activity.
