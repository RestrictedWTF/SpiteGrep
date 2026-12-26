# In-memory directory search

[Source](../../../../crates/cli/src/tree.rs) · [Protocol](session.md) · [Refresh decision](../../../decisions/0008-refresh.md)

Enumerate files with the [CLI traversal](input.md), capture length, creation and last-write times, and sort by path. Parallel loaders build the initial immutable documents. A mapped document holds a read-sharing guard and an optional view. An owned document reads the file under a temporary read-sharing handle and verifies the length and timestamps again. Its handle closes after loading. Provide stable input during loading for a consistent snapshot.

## Refresh

The coordinator holds an Arc to the sorted entries. Each entry shares its document independently. A metadata refresh merges a new sorted inventory with the old one. Reuse unchanged documents, load changed and added files and omit deleted paths. Grow the worker pool if needed before publishing the new entries and ranges. An error leaves the previous snapshot searchable. Unchanged files can remain unopened, including files held with an exclusive handle.

A known-file update checks the root-relative path, requires an exact tracked entry, rejects reparse points along that path and rereads the file even if all metadata matches. Recalculate partitions when its length changes. This operation does not inspect other files. Use metadata refresh for changes to membership. Filesystems and tools can preserve timestamps. Use a known-file update or full reload when the metadata cannot identify an edit. Keep the root and directory structure trusted and stable during reads.

## Scheduling and output

The default `--schedule=bytes` computes cumulative lengths in sorted order and places each cut near its target fraction of the total, keeping at least one file per remaining range. Files stay whole. A large individual file can dominate a worker. For all-empty trees and `--schedule=files`, use contiguous equal-file chunks as in B7. Empty snapshots can grow from zero workers. Idle workers are retained until release, reload or shutdown.

Each worker receives the shared entries, a range, the shared query, the count flag and its previous output allocation. Drop the snapshot reference before signaling completion. Receive in group order and drain all outstanding replies on errors. Workers buffer their entire group's output. Limit peak memory by sizing the tree and number of workers appropriately.

## Optional count cache

With `--cache-counts`, each document keeps up to eight counts keyed by weak references to compiled queries. A weak reference keeps the allocation identity distinct even after eviction. Prune expired entries on misses. A newly loaded document starts empty. Moving unchanged documents across workers preserves their counts. Rebuild path-prefixed count output each time. New patterns and all `lines` requests search the file bytes. The default keeps only compiled queries.
