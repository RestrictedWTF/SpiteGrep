# Reconciling line offsets

[Source](../../../../tools/catalog/src/patch.rs)

Find the first different byte with the [common prefix scanner](../../../crates/scan/src/prefix.md). Start at the beginning of that line. Check up to eight subsequent LF positions in the archived bytes for a corresponding LF in the live bytes. Continue past a shared boundary or cover the remainder if none was found. On the sixteenth difference include the rest of the file. Merge adjacent spans. When offsets shift, extend coverage through all affected bytes. The final interval can end beyond the shorter of the two inputs. Clamp that end when slicing current data.

During lookup merge patches with saved line IDs in file and line order. Suppress every stale line whose start falls inside a patch. Run the exact matcher on the live bytes of that patch. A change is always relative to the original generation, even when many writes occurred between searches. General expressions without a safe literal route through the ordinary per-document search.

The property test checks that gaps are identical and all interior cut points in both documents follow LF. It covers empty files, long lines, insertions, truncations, 4 KiB boundaries, NUL and high bytes. The sparse edit test checks three nonadjacent changes in a single short file, restoration and the removal of a line break.
