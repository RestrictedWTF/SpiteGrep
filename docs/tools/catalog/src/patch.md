# Reconciling line offsets

[Source](../../../../tools/catalog/src/patch.rs)

Compare a file with the immutable generation in 4 KiB blocks. Expand a difference to whole lines shared at both boundaries. Coalesce adjacent spans. After 16 separate differences include the remainder. When offsets shift, extend coverage through all affected bytes. The final interval can end beyond the shorter of the two inputs. Clamp that end when slicing current data.

During lookup merge patches with saved line IDs in file and line order. Suppress every stale line whose start falls inside a patch. Run the exact matcher on the live bytes of that patch. A change is always relative to the original generation, even when many writes occurred between searches. General expressions without a safe literal route through the ordinary per-document search.

The property test checks that gaps are identical and all interior cut points in both documents follow LF. It covers empty files, long lines, insertions, truncations, 4 KiB boundaries, NUL and high bytes.
