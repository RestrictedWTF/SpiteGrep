# Read notifications on retained files

[Source](../../../../crates/watch/src/signal.rs) · [Directory queue](lib.md) · [Service](../../../tools/catalog/src/live.md#optional-read-signals) · [Decision](../../../decisions/0032-postings.md#optional-read-signals)

ReadSignals adds eight asynchronous requests to a local fixed-drive NTFS watcher. The constructor checks the directory handle's final DOS path, drive type and filesystem name and duplicates the root handle. Unsupported roots return an error. The ordinary watcher never creates this resource. The service duplicates each manual-reset event into its existing wait list.

Each slot owns one file and stable heap storage for the request, result and OVERLAPPED. Open the path relative to the watched directory, rejecting traversal, alternate streams and reparses. Use asynchronous access and share read, write and delete. The request uses only OPLOCK_LEVEL_CACHE_READ. Microsoft's [request documentation](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ni-winioctl-fsctl_request_oplock) describes how ERROR_IO_PENDING indicates a grant and the event subsequently reports a break. The underlying operations are local only. See [write break conditions](https://learn.microsoft.com/en-us/windows-hardware/drivers/ifs/irp-mj-write2).

The service owns all requests on its listener thread. Treat the boxed kernel buffers as unavailable while the operation is pending. Poll completion without waiting, retain incomplete requests and reset the event only after completion. On an error or an unexpected acknowledgment requirement the slot closes. Failed setup for an individual path leaves it to the ordinary directory watcher. A completed slot contributes a candidate name even when an error was reported. The caller must still read that file or reconcile the tree. A signal says nothing about the bytes currently stored.

A pending slot can be reused unchanged for the same path. A different target, explicit clear or shutdown first cancels and waits for the original operation before dropping its handle or freeing the slot. An interrupted arm pass can leave some existing slots untouched. Users of the low-level API must clear them on structural changes. The catalog also clears them on full reconciliation and reader eviction.

The local NTFS test exercises a denied open, missing paths, invalid paths, interrupted setup, repeated grants and breaks, cancellation, clear and drop. Exclusive opens after clear and drop check that no retained signal handle survives.

ReadSignals::collect_breaks returns a pair of counts for completed requests and ordinary successful breaks. Errors and completions requiring an acknowledgment add the path for a normal refresh and close the slot. They contribute only to the first count. Incomplete operations contribute to neither. The existing collect method returns the first count. A test checks both counts for repeated write notifications and empty polls.
