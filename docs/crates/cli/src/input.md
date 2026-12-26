# Windows file and tree input

[Source](../../../../crates/cli/src/input.rs)

The serial path opens a file and streams complete records with a reusable scratch vector. The optional mapping experiment opens a stable file with read-only sharing, keeps the guard alive while reading the map and handles zero-length files before mapping. File-backed maps require the caller to prevent concurrent modification, including through existing mappings.

For multiple workers, keep a read-sharing guard open. Move nominal cuts forward to the byte after LF. Discard cuts inside an earlier partition. A very long line can therefore reduce parallelism. Workers open independent handles, seek to their starting offsets and read at most the assigned length. Keep the file and path stable for the run. Merge results in partition order and sum counts.

Directory mode walks regular files, skipping dot-prefixed entries and Windows reparse points inside the root. There is no ignore-file processing or binary detection. The supplied root is explicit. In static mode, sort paths, divide the list into contiguous groups and reuse one scratch vector per group. With more than one worker the default queue starts N minus one consumers while the caller walks the tree. Once enumeration finishes the caller also consumes pending paths. Each consumer uses its own reusable buffer, releases the receiver lock before opening the file and retains only positive results. Sort the retained file results by path before merging. Count mode defers path formatting until output. Prefix each selected line or positive count with the file path and a colon. Names use display formatting. Errors propagate.

Parallel workers buffer their entire output before merging. Peak memory can grow with output size, path count and the longest records. Use one worker for bounded streaming output. The main thread writes the merged output in path order.

The [tree session](tree.md) reuses the same traversal function. Both paths apply the same filename and reparse-point exclusions before sorting.

B8 passes the metadata already obtained during enumeration to the traversal callback. Tree refresh can compare stamps without opening unchanged files individually. The one-shot callbacks retain their previous behavior.

## Automatic workers

For a directory use the available logical CPU count capped at 24. For a single streamed file budget one worker per full 4 MiB, clamped to one through eight and limited by CPU availability. Thus the second worker starts at 8 MiB. Serial file input requests Windows sequential scan. If a writer prevents the automatic read guard, fall back to ordinary streaming. Explicit parallel or mapped requests keep strict sharing. Single-file mappings and stdin never gain automatic workers.

## Numbered output

A numbered search counts LF bytes between successive borrowed matches using memchr, including the separator after a previous match. Carry the last count across complete chunks and reset to one at each file boundary. Prefix a tree record with the path and then the number. A numbered single file stays serial to avoid a second pass for partition offsets. Directory workers still process different files concurrently. Counting takes priority over numbering.
