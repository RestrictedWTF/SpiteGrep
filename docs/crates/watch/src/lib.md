# Directory notifications

[Source](../../../../crates/watch/src/lib.rs) · [Tree](../../cli/src/tree.md) · [Decision](../../../decisions/0009-watch.md)

Open a directory with list access, read/write sharing, backup semantics and overlapped I/O. Its handle prevents moving the watched root during the session. Submit a recursive ReadDirectoryChangesW request before inventory. The filter includes file and directory names, attributes, creation time, size and last write.

A manual-reset event signals completion. A boxed OVERLAPPED and an aligned 64 KiB buffer stay at stable addresses while Windows owns the operation. Only read the bytes after GetOverlappedResult completes. Reset the event before resubmission. Drop cancels any outstanding request and waits for completion before releasing memory and handles.

At each automatic request drain signaled completions without a sleep. Decode checked, even-length UTF-16 names and aligned record offsets. Ignore dot components, deduplicate paths and record which names had structural events. A zero-size completion, invalid record, enumeration loss or a full 64-drain cycle requests a complete reread. Other completion errors disable watching and require a full reread before metadata polling resumes.

The replacement test observes a real temporary file renamed over a tracked file. The [tree tests](../../cli/src/tree.md) also inject the loss condition with identical timestamps.

## Watched file opens

For a known relative path, pass the open root handle to [NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile). Construct a counted UTF-16 name from normal path components, rejecting prefixes, parent traversal, NUL and stream names. Use [OBJ_DONT_REPARSE](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes), synchronous non-directory access and read sharing only. The backing name and root stay alive through the call. Only a successful open transfers ownership to File. Convert NT failures to Win32 errors for existing refresh and retry handling. Tests check nested Unicode names, write exclusion, rejected components and directory symlinks when available.

B14 calls GetOverlappedResult in nonblocking mode to combine the completion check with the byte count. ERROR_IO_INCOMPLETE leaves the request pending. Re-arm only completed operations, including notifications indicating lost information. The buffer remains 64 KiB.

## B16 readiness and sharing

The watcher can duplicate its overlapped event for the IPC wait set. Each new overlapped directory request resets its event on submission. The watch handle, cancellation path, 64 KiB data buffer and overflow handling stay with the tree.

Retained opens use the same directory-relative lookup, ordinary-file requirement and reparse restriction. They allow read, write and delete sharing. Writers must allow existing readers. File-name or directory changes cause the tree to discard its retained handles.

## B17 queued directory reads

`Watch::open` starts one request. `Watch::queued` allocates one manual-reset event, a boxed `OVERLAPPED` and a boxed, DWORD-aligned 64 KiB destination for each slot. The boxes keep operation and data addresses stable as ownership moves. Windows may write through their `UnsafeCell` pointers until completion. Poll through `GetOverlappedResult` before parsing, keep incomplete operations live, and never reissue a pending slot. A partially constructed watch and a fully running watch both cancel and wait for every outstanding operation before dropping buffers or closing the directory.

The library with retained readers and the `--retain` service start five reads against the same directory handle. Merge all available completions into the existing path sets. All slots are polled on every automatic query. The `--eager` service keeps one outstanding operation so its duplicated event represents the entire queue. With several slots an event on just one could delay early prefetch until the next search.

A complete sweep with no outstanding read refills and checks again. Overflow, malformed records or exhaustion of the 64-sweep limit request reconciliation. Spare capacity lets a query return with some slots consumed. The next drain fills them automatically. The optional `rearm` call does only that refill. A burst test writes twelve paths over eight rounds with alternating refill policies and checks deletions before teardown.

## B19 wait on every slot

`events` duplicates the five separate manual-reset handles for the [listener wait set](../../ipc/src/event.md). A completion on any slot can wake the listener. `collect` polls outstanding operations and leaves spare capacity for the next notification. A fully consumed queue is refilled immediately and swept again. `drain` remains the refill-first entry point for callers without an eager wait loop.

A completed slot with `pending == false` is still signaled until reissued. `needs_refill` distinguishes the follow-up maintenance pass from the initial collection. Keeping each event separate also preserves cancellation and buffer lifetimes on shutdown.


## B32

The CLI tree and [watched catalog](../../../tools/catalog/src/live.md) share this implementation. Stamp::query reads the length and creation and modification times from a regular file handle. For rooted opens it uses a single native query when possible and falls back to metadata. Stamps check stability during a retained read. They never justify accepting a previously saved file as current.

The [optional signal set](signal.md) shares the path validation and relative file open with retained readers. Only signal files select the asynchronous open flag. Ordinary reads continue to open synchronous handles and use the same sharing policy as before.

### Repeated writes

With one pending path, compare a modified record's UTF-16 units directly with the stored name. Equal sequences need no temporary name buffer, path conversion or set insertion. The existing pending path still triggers refresh. Every other action takes the ordinary route, including renames, removals and additions of that exact name. A second distinct path also disables the shortcut. Continue checking the next record offset even when the name matched.

The phases feature counts skipped records per Changes batch. Tests exercise valid pairs and unpaired surrogates, names with matching low bytes, prefixes, structural records and invalid chains. See the [paired measurements](../../../research/b32/duplicate/README.md).
