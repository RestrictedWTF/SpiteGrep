# Directory notifications

[Source](../../../../crates/cli/src/watch.rs) · [Tree](tree.md) · [Decision](../../../decisions/0009-watch.md)

Open a directory with list access, read/write sharing, backup semantics and overlapped I/O. Its handle prevents moving the watched root during the session. Submit a recursive ReadDirectoryChangesW request before inventory. The filter includes file and directory names, attributes, creation time, size and last write.

A manual-reset event signals completion. A boxed OVERLAPPED and an aligned 64 KiB buffer stay at stable addresses while Windows owns the operation. Only read the bytes after GetOverlappedResult completes. Reset the event before resubmission. Drop cancels any outstanding request and waits for completion before releasing memory and handles.

At each automatic request drain signaled completions without a sleep. Decode checked, even-length UTF-16 names and aligned record offsets. Ignore dot components, deduplicate paths and record which names had structural events. A zero-size completion, invalid record, enumeration loss or a full 64-drain cycle requests a complete reread. Other completion errors disable watching and require a full reread before metadata polling resumes.

The replacement test observes a real temporary file renamed over a tracked file. The [tree tests](tree.md) also inject the loss condition with identical timestamps.
