# Windows file and tree input

[Source](../../../../crates/cli/src/input.rs)

The serial path opens a file and streams complete records with a reusable scratch vector. The optional mapping experiment opens a stable file with read-only sharing, keeps the guard alive while reading the map and handles zero-length files before mapping. File-backed maps require the caller to prevent concurrent modification, including through existing mappings.

For multiple workers, keep a read-sharing guard open. Move nominal cuts forward to the byte after LF. Discard cuts inside an earlier partition. A very long line can therefore reduce parallelism. Workers open independent handles, seek to their starting offsets and read at most the assigned length. Keep the file and path stable for the run. Merge results in partition order and sum counts.

One-shot walks select regular files with [ignore rules and globs](paths.md). Explicit files bypass these filters. Static mode sorts and partitions paths into contiguous groups. The dynamic queue runs N minus one consumers during enumeration and joins the caller after enumeration. Workers reuse input buffers and sort retained results by path before output. Rich output uses an independent searcher per worker. The [binary policy](plain.md) applies before native matching. Parallel output is buffered and may be large for dense results. Watched tree inventory still uses the original byte-oriented collector.

Parallel workers buffer their entire output before merging. Peak memory can grow with output size, path count and the longest records. Use one worker for bounded streaming output. The main thread writes the merged output in path order.

The [tree session](tree.md) reuses the same traversal function. Both paths apply the same filename and reparse-point exclusions before sorting.

B8 passes the metadata already obtained during enumeration to the traversal callback. Tree refresh can compare stamps without opening unchanged files individually. The one-shot callbacks retain their previous behavior.

## Automatic workers

For a directory use the available logical CPU count capped at 24. For a single streamed file budget one worker per full 4 MiB, clamped to one through eight and limited by CPU availability. Thus the second worker starts at 8 MiB. Serial file input requests Windows sequential scan. If a writer prevents the automatic read guard, fall back to ordinary streaming. Explicit parallel or mapped requests keep strict sharing. Single-file mappings and stdin never gain automatic workers.

## Numbered output

A numbered search counts LF bytes between successive borrowed matches using memchr, including the separator after a previous match. Carry the last count across complete chunks and reset to one at each file boundary. Prefix a tree record with the path and then the number. A numbered single file stays serial to avoid a second pass for partition offsets. Directory workers still process different files concurrently. Counting takes priority over numbering.

## B24 · Directory dispatch

[Schedule selection](../../../decisions/0024-walk.md) happens after parsing options and resolving worker limits. Walk gives each parallel visitor private scratch storage. Feed uses one listing worker and a path queue. Queue uses the serial iterator to produce paths. Static collects a sorted list and splits it into equal file counts. Selected rows carry their path, hit status and output bytes separately so matching without printing can still set the exit status. The caller joins workers and delivers completed files in path order.

## B26

Share query compilation between the [path API](disk.md) and CLI. Rich modes keep the same engine and printer. Convert compile failures to invalid-input errors. The caller supplies output and path selection independently.
