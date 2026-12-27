# b32stores.py

[Experiment](../../research/b32/stores/README.md) · [Commands](README.md#b32-speculative-and-final-stores) · [Driver](b32buffers.md) · [Clocks](b32cycles.md)

Use a fixed prime host and one instrumented client. Rotate the client policy across four passes using SPITE_STORE_PASS. For a request following n completed searches, the selection is (n + floor(n / 4) + pass) modulo four. Zero uses streaming writes in the eligible AVX2 loops. Bit 0 switches speculative writes to cached stores. Bit 1 switches final appends. All policies leave short copies, overwrites of initialized ranges, padding and the wire protocol unchanged.

Run 120 rounds per seed and workload when warm and 36 after idle. Check query, file identity within the schedule, edit, resulting state, hit count, answer length and payload size across all four observations. The [trace join](b32trace.md) checks serials, the original edit schedule, one real change per measured request, a live file transfer and no full rescan. Verify that 256-byte loop counts fit within the relevant logical copies.

- stores.csv contains pooled and individual workload totals for all queries together and for each pattern. Stage calls and finish calls count requests reaching the respective vector loop at least once. Volume columns are sums in bytes. Replaced is staged minus kept. Remaining is result size minus kept. Vector counts exclude the alignment prefix, tail and ordinary copies.
- Staging runs from the timestamp after signaling until the end of preparation. It overlaps service work and can stop early. Overrun measures only time from the service response marker to the end of staging when positive. Finish spans client update completion to the final trace marker. The application timer still determines deadline misses.
- paired.csv records the median of signed differences for the same edit across policies. Same class groups only pairs with equal client endpoint efficiency classes. Endpoints cannot prove placement during an entire request. All rows remain in the full results.

On the regular release directory, recheck the [fixed-host pairs](b32pair.md), extended schedule and matching binaries across warm and parked runs. Write passes.csv with each tree and pass separate. Position is the planned execution order within a pair. For volumes.csv, sum client bytes across trees. Logical writes equal staged plus remaining, or equivalently output plus replaced. The tiny control has zero staged bytes. These values exclude the page cache, metadata, padding, reallocation and hardware effects.

The optional pause_ms argument forwards the requested intermediate pause to [the trace join](b32trace.md). The original warm and 250 ms captures retain their existing checks.
