# Independent host timing

[Source](../../../tools/lab/b32trace.py) · [Clock](../catalog/src/timeline.md) · [Edit replay](../catalog/examples/edits.md)

Run the Python tool on a directory containing one or more trial folders ending in trace. Each holds python, cpython and blood client and host CSV pairs. Join by request serial, allowing for the three initial queries and the three reset checks per block. Recheck the [B21 edit order](../../research/b21/burst/edits.csv). Reject missing or misordered rows, mismatched answer counts, a rewalk or a failure to observe exactly one changed document. Keep negative rounds in the raw data and omit them from summaries.

The client records the beginning and end of each save. Dispatch runs from close to host handler entry. Drain, file loading and the remaining refresh work partition the interval up to completed refresh. Transfer is the read loop within file loading. Update covers finding the registration and applying the query to the overlay. Publish measures emitting the delta to the server sink. Apply runs to the return from stage_copy, including mailbox publication, waiting and applying affected records. Finish covers the remainder of the private copy. Staging during the server's work overlaps those earlier components. The independent full timer remains the original Instant measurement. Transaction spans the beginning of the save to the final QPC read and includes timer overhead.

To compare release binaries, pass two ordinary edits executables after the output directory. Keep each in its own release/examples folder beside its respective release/catalog.exe. The driver runs all six permutations of tree order, alternating binary order by pass and tree position. Summaries pool raw calls per case and include individual query rows. The output path must be new for each replay.

For [early-read diagnostics](b32early.md) the caller may opt into guarded trace validation. A zero transfer in the post-dispatch file step is permitted only with candidate code 3, at least one recorded preparation attempt, a callback and a positive post-dispatch validation time. Ordinary analyses still require a positive transfer for every measured edit.

The optional modes argument restricts summaries to named idle trials. The [reader experiments](b32reader.md) use it to keep a CPython-only pilot out of the three-tree comparison. Existing callers retain the full folder scan.

For an explicit positive pause_ms, allow the same 1 ms timer tolerance as in the 250 ms trials. Mixed mode takes the requested duration from the client row and checks the elapsed pause. The [recency analysis](b32recency.md) also checks the schedule independently. With no argument, use the original warm and parked checks.
