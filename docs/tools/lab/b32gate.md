# Measuring work after a parked wake

[Runner](../../../tools/lab/b32gate.py) · [Commands](README.md#b32-parked-preparation) · [Results](../../research/b32/gate/README.md)

Both arms run one client and one host build per campaign. The client selects either `signal` or `prime` at startup. The only extra operation requested in prime is a metadata query on the archive after an eligible wake. Both still read the saved file after the search request.

## Regular release runs

`warm` runs all six permutations of the three trees. The arm that starts each pair alternates with the pass and tree position. `reverse` repeats those permutations with each pair reversed. `idle` takes the first tree order with a 250 ms idle before every edit. Each session measures two seeds with 120 rounds per edit type after 12 warmups per seed and edit type. See [the driver](../catalog/examples/edits.md) for checks on the first reply.

Replaying a trial directory validates the schedule, saved sizes, match counts, answer sizes, payload sizes, park interval and timing arithmetic. [The paired report](b32notify.md) generates the pooled and per-workload results. In groups.csv, file is the edit bit from the schedule. Bit 1 is the hot file. Pass, file and pattern summaries overlap and must be read separately.

Run the report on the parent directory after processing each trial. It checks the binary manifests and combines raw observations from both warm runs in order.csv. First and second indicate position within each consecutive host pair. Both combines the positions before taking percentiles. Medians use the middle observations and p95 and p99 use nearest rank. A miss takes at least 100 µs.

## Instrumented runs

`burst` uses the warm schedule once per tree. `phases` sleeps 250 ms and uses 36 rounds per seed and edit type. The [serial join](b32trace.md) verifies that each client sample maps to the corresponding host request. The runner also checks signal counts, eligibility and timestamp order.

- events.csv counts measured requests with at least one event of each kind. Overlap means some part of the metadata query ran after the client finished writing.
- breakdown.csv reports microseconds. Probe duration and post-close overlap include only attempts. Preparation runs from collected through prepared. File overhead is elapsed reader time outside the data transfer.
- misses.csv retains individual observations with stage durations in **nanoseconds**. Lead is the time left before close when preparation ended. A negative value means the host was still preparing after close. A blank means no preparation timestamp. The compare interval includes refresh work outside file access and watcher drain. Full uses the client timer. Transaction uses shared timestamps in this diagnostic build.
- The parked run also reports [processor classes and phase sensitivity](b32cores.md). Neither class is selected by the benchmark.

A phase run can show that a probe ran. Regular release results measure the policy without tracing. The samples from the two builds stay separate.
