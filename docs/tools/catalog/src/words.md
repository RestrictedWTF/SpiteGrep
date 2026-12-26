# In-memory identifier index

[Source](../../../../tools/catalog/src/words.rs) · [Design](../../../decisions/0030-words.md)

Call `catalog.words()?` once on a validated mapping. Keep the mapping alive and reuse the mutable index with a snapshot or reconciled view. Pass a query into `count` for a total or `lines_into` for relative-name records in a caller-owned vector. Each line contributes once even when it contains several occurrences or alternatives. A line without an LF still gets a trailing LF on output. Preserve CR, NUL and non-UTF-8 input bytes.

Split on bytes outside ASCII letters, digits and underscore. A supported literal cannot cross this boundary. For each distinct run of at least three bytes, store the sorted line numbers on which it occurs and one key for each suffix of at least three bytes. Keys hold up to five leading bytes and a 24-bit run ID. Deduplicate them. Refuse a build above 2²⁴ distinct runs. The 1 GiB archive bound keeps source offsets and line ordinals within 32 bits.

Probe up to three windows of a literal, use the narrowest sorted key range, then check the whole literal within each candidate run. Repeated keys, repeated terms and intersecting alternatives require deduplication. Read a single list directly, sort small unions and accumulate larger unions in a bitmap. A second bitmap identifies nonempty 64-line words. Count with population counts on unchanged snapshots. Enumerate in ascending order for output and for rank translation. Clear touched words on each pass.

When emitting, prefetch the line descriptor 56 hits ahead and the mapped source 20 ahead. Both prefetch intrinsics receive pointers to live, bounds-checked memory. A second source address must still be inside the document. No result depends on prefetch completion. Only emit archived lines if their current rank is valid. Merge any changed or added files by rank via direct search. An unrelated mapping, unsupported literal or general expression delegates to the view's verified search.

In B30 and B31, allocation bytes summed the retained vector capacities including the nested line lists. They exclude archive pages, allocator metadata, temporary construction data, the caller's output buffer and growth in later scratch space.

## B32

Replace the nested per-term lists with a single posting array and checked descriptors. Owned construction and [mapped lookup](postings.md) use the same search code. A term refers to a span in its first source file. All returned records are verified by either an exact occurrence proof or a direct search. Mapped arrays are excluded from heap capacity accounting. Reconcile [changed ranges](patch.md) before emitting or counting archived hits.
