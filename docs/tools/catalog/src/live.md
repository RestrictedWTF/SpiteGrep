# Watching a mapped generation

[Source](../../../../tools/catalog/src/live.rs) · [Shared watcher](../../../crates/watch/src/lib.md) · [Patches](patch.md) · [Tracked queries](tracked.md)

Pass a root to Words::watch. Queue five recursive directory requests before enumerating the tree. Compare current paths and bytes against the archive, retaining borrowed bytes for exact matches and owned contents otherwise. Reconcile queued changes after the initial walk. Startup reads all current files. This catches additions, deletions, missed edits while offline and replacements with restored timestamps.

Count, lines_into and tracked drain pending notifications automatically. Coalesce equal paths. Read known changed files relative to the watched root and maintain rank translation, the set of unindexed documents and changed ranges. Reverting to the archived bytes restores a borrow. An atomic replacement drops retained handles and reopens the target. A temporary name that disappeared before the drain can be ignored when no saved document or descendant uses it. Ignore an accompanying parent modification only for an ordinary directory. Additions, removals, moves that change membership, queue loss and recovery after a read error use a conservative rewalk. Invalidate all tracked answers on resync. Call resync explicitly after events the filesystem may not report. No filesystem walk is an atomic multi-file snapshot.

Readers keep two reusable buffers on up to eight recently encountered ranks. Compute patches against the immutable bytes first. When the patch intervals and file length agree with the previous state, compare the changed slices to the previous bytes to reject duplicate events. Gaps already equal the archive in both states. An empty patch set restores a saved document without a separate equality scan.

A batch borrows the session and provides one refresh boundary for multiple lookups. Drop the batch before requesting the next revision. Normal mode excludes writers during the read and closes the handle per file. Opting into retained handles uses shared opens, checks stamps before and after the read and drops retained handles before structural reconciliation. These handles can interfere with applications that demand exclusive access and can block replacement via Python os.replace. The default reopening policy passed that workload. Resync drops the shared handles. Concurrent writes can still race checks. Queries observe processed notifications at their refresh boundary. This is an in-process pull API. It does not spin or create a worker that polls while idle.

## Querying a live view from Rust

```rust
let source = catalog::Mapping::open(&archive)?;
let tables = catalog::Mapping::open(&postings)?;
let catalog = source.validate()?;
let mut live = tables.postings(&catalog)?.watch(&root)?;
let id = live.track("TODO|FIXME")?;
let mut answer = Vec::new();
let hits = live.tracked(id, Some(&mut answer))?;
```

Keep both mappings alive for the lifetime of the session. Call `live.tracked(id, None)` for just the count. Dropping all registrations with `clear_tracked` invalidates the IDs. A later registration can reuse the same number. Each registration retains the entire initial answer and file offsets. Memory use scales with the number of registrations as well as the output volume. The Rust caller manages the limit.

With the optional phases feature the refresh report accumulates directory drain, file load, read-loop and tracked copy times in nanoseconds. The read-loop time is part of the file load. Only collect these diagnostics in separate runs.

## Shared memory host

Watched::serve consumes the session and binds the local [IPC listener](../../../crates/ipc/src/lib.md). It supports resync and the existing automatic blocks-v1 requests. Use a trusted endpoint and account. Each new pattern implicitly creates a tracked result. At the 65th distinct expression discard the 64 retained queries and their versions before registering the next one. The serial number stays monotonic. A mismatched or invalidated version always requires a complete answer.

For an event-enabled channel, collect queued names and rearm the watcher when Windows wakes the listener. Postpone reading the files until a request. If more than 4,096 paths accumulate at a drain boundary discard the pending set and force a rewalk. Merge queued changes with newly arrived notifications before the lookup. The burst client uses bounded polling around activity and waits on events at idle. The parked client uses event waits without the burst window. The overlap client adds a 600 µs adaptive wait for the next request after a reply.

Send [versioned file records](tracked.md) directly through the existing sink. Interrupted publication does not acknowledge a new client base. The client materializes the [complete vector](../../../crates/ipc/src/lines.md) and may stage a prefix while it waits. A new connection, lost reply or query change cannot rely on an unrelated base.

## Measuring the independent service

A phases build can collect [shared clock samples](timeline.md) in the server process. Each successful reply records host entry, post-refresh, post-update and post-emission times. Notification collection is separate and can precede dispatch. No clock reads from this feature remain in a normal release.

## Preparing a read

During an overlap client's active wait, poll the queued watcher directly. Refill the request slots after collecting changes. When a single ordinary known path becomes pending, find its archived source and an existing scratch buffer. Issue x86 prefetch hints for cache lines within the first 256 KiB of each initialized slice. Check for interruption between 4 KiB pages. Skip structural changes and notification loss.

Preparation opens no handles and accepts no file data. The query still collects any new events, rereads the file and checks its actual bytes. Receiving a second save between the first notification and the query must therefore return the latest observed contents. The ordinary CLI listener does not opt in. See the [paired trials](../../../research/b32/dispatch/README.md).

## Optional read signals

Call Watched::serve_signaled for an independent service with retained readers and [early file notifications](../../../crates/watch/src/signal.md). This consumes the watched session. The local fixed NTFS check runs before the service announces readiness. Use the overlap client so that the listener collects directory changes while polling after a reply.

After a successful request, defer rearming until at least 480 µs of the existing 600 µs polling budget have elapsed since the host emitted its answer. The listener needs an idle callback, a clean pending set and time before the next request. It checks for interruption between slots. A busy server may skip arming entirely. No timer or periodic wakeup was added. A system call can take longer than the remaining budget.

An early event adds a path to the pending set and may prefetch the existing archive and scratch buffer. At dispatch collect outstanding signals, drain the original queue, read changed files in full, check retained-file metadata and compare against the mapped generation. File signals provide no cached contents. Clear the auxiliary handles on reader eviction, structural events or reconciliation. Reopening each file remains the default. Signal and retain modes both require writers compatible with retained readers.

## Reader positions

Each of the eight reusable readers now holds its exact relative name and the document positions in the current view and original source archive. The original position may be absent for a file added since the archive was built. The listener checks names by exact string equality. On a hit both notification prefetch and the post-request refresh can avoid binary searches over mapped names. A new reader resolves both positions from sorted tables. File data still comes from the normal read on every refresh. The cache also applies when files are reopened.

Structural changes discard all readers before use. Reconciliation clears every cached position before replacing the current view. The name and positions leave together on eviction. An early cache miss may prefetch bytes from the archive before the current name is resolved. The later refresh still checks current membership and handles additions and removals.

## Preparation after a parked wake

Watched::serve_primed takes the original Mapping and enables the same retained readers and ReadSignals as serve_signaled. Keep the mapping open for the service lifetime. The extra operation queries the source archive's metadata. No returned data or stamp participates in a live lookup. A query failure simply loses the potential preparation benefit.

Require a Dispatch::Wake callback, one ordinary successful file signal completion and an empty pending path set at entry. Collect the directory queue and skip preparation if there is notification loss, a structural event, more than one path, no known original position, empty original or scratch bytes, or a pending client interruption. Ordinary polling and client dispatch never issue this query. A long pause within a burst can still allow a real wake. The stamp operation is synchronous and can finish after the client submits a request.

Continue with the same page-bounded cache hints. The eventual refresh drains the queue and performs the full live read with the ordinary stamp checks. See [the measurements](../../../research/b32/gate/README.md).

In a phases build, save the current mailbox receipt at handler entry. The reader also times each file stamp lookup separately while preserving the enclosing file timer and the original pre-read and post-read checks.

The watcher can [recognize an already pending modification](../../../crates/watch/src/lib.md#repeated-writes). The phases build copies the batch count into Refresh after draining the directory. A shortcut in parsing still leaves the path in the set for the usual live read. Structural events still clear readers.

In diagnostic builds the service samples its [thread counters](timeline.md#thread-cycles) inside the handler timestamps, starting at command entry and ending after result emission. The inner samples bracket each Reader load, including both stamp checks in retained mode. A batch sums the deltas of its loads. No system calls for these counters run in ordinary release builds.
