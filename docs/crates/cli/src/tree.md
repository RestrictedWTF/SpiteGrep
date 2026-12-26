# In-memory directory search

[Source](../../../../crates/cli/src/tree.rs) · [Protocol](session.md) · [Refresh decision](../../../decisions/0008-refresh.md)

Enumerate files with the [CLI traversal](input.md), capture length, creation and last-write times, and sort by path. Parallel loaders build the initial immutable documents. A mapped document holds a read-sharing guard and an optional view. An owned document reads the file under a temporary read-sharing handle and verifies the length and timestamps again. Its handle closes after loading. Provide stable input during loading for a consistent snapshot.

## Refresh

The coordinator holds an Arc to the sorted entries. Each entry shares its document independently. A metadata refresh merges a new sorted inventory with the old one. Reuse unchanged documents, load changed and added files and omit deleted paths. Grow the worker pool if needed before publishing the new entries and ranges. An error leaves the previous snapshot searchable. Unchanged files can remain unopened, including files held with an exclusive handle.

A known-file update checks the root-relative path, requires an exact tracked entry, rejects reparse points along that path and rereads the file even if all metadata matches. Recalculate partitions when its length changes. This operation does not inspect other files. Use metadata refresh for changes to membership. Filesystems and tools can preserve timestamps. Use a known-file update or full reload when the metadata cannot identify an edit. Keep the root and directory structure trusted and stable during reads.

## Scheduling and output

The default `--schedule=bytes` computes cumulative lengths in sorted order and places each cut near its target fraction of the total, keeping at least one file per remaining range. Files stay whole. A large individual file can dominate a worker. All-empty byte schedules split by file count with one group per available worker up to the file count. `--schedule=files` retains B7 groups. Empty snapshots can grow from zero workers. Idle workers are retained until release, reload or shutdown.

Each worker receives the shared entries, a range, the shared query, the count flag and its previous output allocation. Drop the snapshot reference before signaling completion. Receive in group order and drain all outstanding replies on errors. Workers buffer their entire group's output. Limit peak memory by sizing the tree and number of workers appropriately.

## Automatic refresh and incremental results

Open a [watch](watch.md) before inventory when configured. Drain pending events on automatic queries and retain the batch if publication fails. One or more tracked edits can use direct updates, including replacements accompanied by vanished temporary files and parent metadata. Stage all new documents before changing the snapshot. A sharing violation retains the old batch. Track byte totals per worker. After a resize, compare each cut with its feasible neighbors and rebuild only if a cut could move. Membership changes still rebuild ranges. See [decision 0011](../../../decisions/0011-parallelism.md). Keep up to four spare document buffers of at most 1 MiB each. Watched updates use a root-relative open with reparse traversal disabled. Without a watch, check ancestor components with GetFileAttributesW and a metadata fallback for long paths, then open the final file with FILE_FLAG_OPEN_REPARSE_POINT. Both paths verify the file type, length and timestamps on a guarded handle. Other batches reconcile the inventory. A lost batch forces every document to reload. The equal-stamp loss test exercises this fallback even when ordinary metadata comparison finds no differences.

Workers can report matching document indices, totals and byte offsets alongside output. The coordinator stores [complete results](results.md) when requested. Mark every affected index dirty in each stored answer after a successful update. Recompute these segments on demand. Clear indexed answers when the membership changes or notifications are lost. This replaces the B8 per-file count mutexes. New queries still use the parallel worker ranges.

With `--trigram-index`, build [signatures](../../engine/src/index.md) alongside initial document loading. Each immutable document owns its own lazy cell. Replacement invalidates it automatically. A cached result refresh scans only dirty files and defers new signature construction until a worker needs that document on a full query.

B13 tags each spare with its previous document index. Prefer an exact match. At four spares repurpose the oldest on a miss. Drop the spares after lost notifications or a membership change. These entries supply storage only. Always resize to the current length and reread the entire document before committing a new version.

B14 requests FileNetworkOpenInformation on synchronous handles opened through the watcher. It supplies size, creation and write timestamps together with file attributes. Validate the returned structure length, size and attributes, falling back to ordinary file metadata when necessary. Check the stamp on the same guarded handle both before and after the full read. Initial inventory still uses the regular metadata path.

## Incremental line results

Cached line searches preserve document order and collect a part per nonempty [block](blocks.md). A hit visits only dirty slots, including previously populated slots beyond a new EOF. Uncached output and counts use whole documents. On a successful disk refresh, compare each staged document against the previous snapshot before recycling old storage. Structural changes still discard answers.

For [editor](editor.md) snapshots, build a fixed relative path table at open. Validate the entire batch and reserve growth before touching bytes. Compute dirty regions in old coordinates, apply edits from back to front, discard stale trigram signatures and recalculate range weights on length changes. Exclusive access requires the worker references to have been released. Only the editor uses these mutation methods.

## Retained reads

The default watcher keeps its deny-write opens. In retained mode, remember up to eight recently opened read handles with exact relative names and document indices, evicting the oldest on insertion. Clear them before applying structural events, explicit refreshes and reconciliation, including lost notifications. Unrecognized paths follow the normal lookup and inventory rules.

A hit still reads the entire changed file from offset zero, loops on partial reads and checks its metadata before and after. Shared handles allow writers and deletion. They can conflict with programs demanding exclusive access. Query after close. Concurrent writes can be observed in progress and timestamps cannot guarantee a consistent snapshot. Prefer default opens when writers require exclusion.

An idle callback can drain into the pending changes and prefetch up to 512 KiB of the previous bytes for each known pending file. This callback never changes the snapshot. Automatic requests drain again and perform the normal checked refresh, comparison and search.

## B17 retained watcher

The retained library and `--retain` service use five pending directory reads. Eager and ordinary watchers keep one. `rearm` submits any free slots without inspecting paths or loading documents. The eager idle handler drains and refills before waiting again. A normal query always drains, regardless of prior maintenance. Missing or failed notification streams retain the existing reconciliation path.

In the queued configuration, before rereading through a retained handle, prefetch up to 512 KiB of the old document for the subsequent exact comparison. Both stamp queries, the full read, block comparison, structural invalidation and snapshot replacement stay in the automatic path. The ordinary open-per-query policy remains the default.

The eager regression test waits on the listener's duplicate event for eight successive resizes. It checks the pending path, the reset event and the refreshed document after every save.

## B18 private line updates

The [block protocol](../../ipc/src/lines.md) reads the current snapshot after the usual automatic drain. It takes the subscription for the compiled pattern. If its ID matches the caller's base, rescan every dirty block in sorted document order, even when the replacement contains no matches. An empty block removes prior lines. Otherwise, scan the entire current tree on the service thread and transmit all nonempty blocks. The cold path can use the optional trigram filter. A failed scan or write leaves no subscription for that revision, forcing a reset on retry.

Keep one new revision after successful emission. Reuse the temporary serialization vector only if its capacity fits the configured line-cache limit. This limit does not bound the size of a cold result under construction or the client's retained bytes. Large responses can use ordinary pipe framing.

The eager handler also hints up to 512 KiB of the existing spare read buffer for each pending retained path. This can shift work into the save interval. Reading the file and verifying both stamps remain mandatory.

## B19 eager queue

Retained modes now both use five [directory reads](watch.md). The eager listener waits on every slot. A directory completion triggers a collection pass and prefetch of old bytes and the spare buffer for each pending retained path. Consumed slots stay signaled. The next maintenance callback sees `needs_refill`, resubmits those slots, and reports zero activity. On the [burst transport](../../ipc/src/mailbox.md) this allows a request to run during the short interval between collection and refill.

The eager automatic path collects all pending completions before committing changes. A completely consumed queue must refill and drain again. Overflow and errors still fall back to reconciliation. The saved file goes through the full read, two stamp checks and exact byte comparison. No speculative read is accepted. The regression test waits for any of the five events after each save and checks both collection and refill.

## B20 · Keeping pending changes

The eager idle path finishes directory collection before testing for an arriving request. It checks between 16 KiB groups of cache hints, up to 512 KiB each for the previous document and the spare buffer. It can end preparation early with the same pending paths. The normal query path collects any additional changes and still checks the file stamp before and after a complete read.

The tree test interrupts the second group for a 512 KiB document and checks the pending path and every refreshed byte. Directory refill stays separate.

## B21 · Avoid repeated warming

After collecting a directory notification, compare the number of distinct pending paths with the previous count. A repeat that adds no path skips cache hints. Structural changes and lost notifications also skip hints because the retained handles may no longer apply. The pending set only grows until a refresh consumes it. A collection that adds another path can still warm the earlier entries. The change never skips the actual read, pre-read and post-read stamp checks, exact block comparison or recovery scan.

## B32

Use the shared [Stamp and Watch](../../watch/src/lib.md) implementation. Preserve rooted read checks and existing queue and scheduling options.
