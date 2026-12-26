# Tracked answers

[Source](../../../../tools/catalog/src/tracked.rs)

An opt-in tracked query owns a compiled pattern and the rendered output of its first search. A cumulative table records each file's ending byte and hit offsets. Mark changed ranks independently per tracked expression. A later request pays only for the pending changes of its own expression.

On first use of an edited rank, recover the matching line positions and output offsets in the immutable generation. Merge those original spans with exact matches in the current [patches](patch.md). This handles edits that accumulate while another query is active. Use the original contiguous output wherever the result agrees and replace the other file segments on copy. Clear the destination and write every output byte even if the caller recycled capacity.

These calls intentionally retain per-query answers. Use the ordinary Watched::count or lines_into methods for a fresh query without that cache. Calling clear_tracked releases all slots. A full resync invalidates the stored results and the next call rebuilds them against the reconciled view.

The opt-in `stream_copies(true)` policy uses [append_slices](../../../../crates/ipc/src/lib.rs) for the initial and replacement segments. It reserves the full result first. Large eligible segments use AVX2 streaming stores with a fence. Smaller spans and normal sessions use ordinary slice extension.

## Publishing records

Capture the sorted dirty file ranks before updating the requested slot. For an exact version match publish each dirty rank's replacement count and bytes, including zero-length deletions. For a reset enumerate every nonempty file from the original table and overrides, keeping ranks sorted. The listener assigns a distinct serial even if no file changed. Each reply reports the number of matches contained in its payload. The client applies the replacements to compute the current total.

Use key `rank << 6`, leaving room between files and placing 16 ranks per IPC page. A touched file whose previous and current replies both match its initial answer needs no replacement. When either state differs from the original, resend its current bytes or an explicit removal. This conservative choice avoids keeping another copy of the previous block.
