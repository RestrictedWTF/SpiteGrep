# Comparing read and write prefetch hints

[Analyzer](../../../tools/lab/b32intent.py) · [Research](../../research/b32/intent/README.md) · [Reproduce](README.md#b32-write-prefetch)

Use the [paired host collector](b32frame.md#comparing-hosts) with both hosts compiled with phases. The new host must report exclusive_bytes. The old host lacks that field. Check matching program identities across warm and parked runs and matching edit dimensions and result payloads within each pair. Validate the [client clock splits and cycle counters](b32cycles.md) before accepting samples. The normal host-pair stage report retains the earlier aggregate apply interval.

Buffers.csv reports all samples and separate strata by edited file and Windows efficiency class at handler entry. The file key is a single bit from the edit schedule. Prep spans the collection marker to return from preparation, or zero for a missing marker. Reached counts requests with at least one byte range visited by the write prefetch loop. Median bytes is conditional on reaching it. It records the lengths of traversed slices, including a possible partial final cache line. It cannot measure residency or the number of bytes later served from cache.

Paired.csv matches tree, workload, seed and round. The signed change is candidate minus control in µs. Same class limits this comparison to matching class samples at entry. Same class reached further requires a nonzero candidate counter. Both subsets are descriptive and selected after the run. Use the unrestricted data for pass counts and missed deadlines.
