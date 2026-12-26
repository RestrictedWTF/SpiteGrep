# Incremental output

[Source](../../../../crates/cli/src/results.rs) · [Tree](tree.md)

A cache key combines the identity of a live compiled query with the output mode. Weak references prevent accidental reuse of an expired identity. Counts and lines are independent. A result holds a single ordered byte vector, the match total, dirty document indices and one part per positive file. Each part records the document index, match count and exclusive end offset. A clean absent part represents zero matches.

On a miss, workers record local offsets while scanning their contiguous ranges. Concatenate in range order and adjust offsets. Publish a result only after a successful search. On a hit, search dirty files, locate each prior segment by binary search and replace its bytes. Adjust the suffix offsets when its length changes. Insert or remove positive parts and update the total. Equal match counts still replace text. The caller receives the complete reply every time.

Both modes share a least-recently-used budget, by default 16 MiB. Charge allocated byte and part vector capacities, compact under pressure and evict oldest sets. When an answer cannot fit, use ordinary workers to deliver it in full. The budget excludes compiled queries, dirty sets, tree storage, in-flight work, allocator overhead and reusable buffers. It is not a process memory ceiling. Moving a long suffix and transferring the output can still cost time proportional to reply size.

## Publishing edits

Assign each answer a distinct process-local ID. Coalesce changes across sorted dirty files into a byte interval. A same-length edit changes just its segment. A size change also shifts the suffix, so extend the range through the new end. Clamp to the final length after shrinkage. Emit the range once alongside the complete cached answer. A clean hit carries an empty range. A fresh result after eviction has a new ID. The [shared channel](../../ipc/src/shared.md) uses IDs and intervals to avoid recopying unchanged bytes.

B11 updates a surviving equal-size part in place. Compare that slice before copying. If its contents are identical, leave the pending patch unchanged. A changed matching-line count still updates the total.

## Block invalidation

B15 tracks an ordered map of document numbers to dirty block masks per answer. Repeated edits OR their masks, even if the query was inactive during an edit. For full-line results the ordered part key is document index × 64 + slot. Counts retain one part per file and always scan the document on invalidation. When only counts are cached, skip block comparison. Cache accounting for parts includes every populated slot. Dirty metadata and source buffers are separate from the output budget.

## B16 movable gap

Keep part offsets logical. Store the output in one vector with an unused interval at a part boundary. To replace an equal-sized part, translate its start by the gap width if it lies to the right. To resize a part, move the intervening bytes with overlap-safe copies, consume the old part into the gap, then write the replacement. Grow by the missing space plus 512 bytes when needed. Compact gaps over 64 KiB. The allocation counts against the cache budget.

The published patch covers changed physical bytes, including the interval crossed by a moving gap. Compaction replaces the entire range. Publication also carries the current gap bounds. A warm edit at the same boundary can change length without rewriting the rest of the file results. Edits far apart can still move substantial data.

## B18 update subscriptions

Use an independent cache entry for the [block protocol](../../ipc/src/lines.md). A compiled pattern can have a count, a full answer and an update subscription at the same time. Match the weak query identity and both mode flags. Every new subscription gets a fresh process-local result ID. Its payload stays in the client. The service retains the dirty map and the revision while the compiled query lives. Existing block comparisons, mark operations and structural cache resets apply to subscriptions too.
