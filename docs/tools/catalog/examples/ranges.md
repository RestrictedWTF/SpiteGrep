# Changed range replay

[Source](../../../../tools/catalog/examples/ranges.rs) · [Collector](../../lab/b32ranges.md) · [Results](../../../research/b32/lines/README.md)

The standalone example includes the catalog's patch module so the hot loop calls the same replacement function as a watched refresh. It loads the four edited paths from each CPython and Blood fixture. The smaller CPython subset uses the same edits as the full tree and is omitted from this isolated test.

For each path, compare the archive with a same-size edit, a distinct equal copy, the resized edit, a mutation every 7,901 bytes, and an equal-size fill with x. Before timing, verify that all untouched intervals are equal, every interior boundary follows LF in both files and no patch overlaps another. Record the exact bytes covered in the new file. Each timed iteration computes the patch list afresh in recycled storage. This excludes file I/O, parsing notifications, rendering results and the independent client.
