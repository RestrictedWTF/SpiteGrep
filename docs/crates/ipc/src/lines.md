# Owned line results

[Source](../../../../crates/ipc/src/lines.rs) · [Service](../../../crates/cli/src/tree.md) · [Measurements](../../../research/b18/README.md)

Keep one `Lines` object per live result in a resident client. A buffer remains readable after another query, a mapping update or disconnection. Use `Lines::contiguous()` to get one logical byte slice. The default uses a sorted map of pages with up to sixteen documents per key. `slices()` iterates in search order. `copy_into` copies all logical output into a separate caller vector. `as_bytes` returns a single slice for contiguous results, empty results and one-page results. `transferred` reports the last block payload size including its headers.

```rust
let mut channel = ipc::Channel::segmented("workspace")?;
let mut hits = ipc::Lines::contiguous();
let count = channel.update_lines("TODO|FIXME", &mut hits)?;
let text = hits.as_bytes().unwrap();
assert_eq!(count, hits.matches());
assert_eq!(text.len(), hits.len());
```

Use a service with `--cache-lines`. A successful request supplies a new server revision. The caller sends its previous revision only when both channel identities refer to the same allocation. Dropping a channel while retaining its results keeps that identity alive. A new channel starts from zero. The server checks the revision against the compiled query and sends a reset if it cannot extend that result.

## Block format

The command is `auto<TAB>blocks-v1<TAB>base<TAB>pattern`. It carries neither an edit nor a source path. Integers in the binary payload are little-endian unsigned 64-bit words.

| Field | Meaning |
|---|---|
| Revision | Nonzero ticket to present on the next update |
| Reset | One replaces every block. Zero extends the requested revision. |
| Key | Document ordinal times 64 plus the line block ordinal |
| Length | Number of following data bytes, excluding the count word |
| Count | Number of matched lines in this replacement |
| Data | Complete path-prefixed lines with LF terminators |

The last four fields repeat to the end of the payload in strictly ascending key order. An empty replacement deletes that block. The transport match field counts the lines in transmitted blocks. The API maintains the full total by subtracting old counts and adding replacements.

Check the revision, reset mode, complete record boundaries, ordering, count bounds and transmitted count sum before editing any page. Validation does not authenticate the local service or re-run a search. Read the records again to apply replacements. Same-length replacements overwrite in place. Size changes move the shorter side when the leading space permits and adjust subsequent logical end offsets. The flat buffer starts with 4 KiB of leading space, capped at 8 KiB when shifting the prefix. Only logical bytes are visible. An empty page is removed.

The unit tests exercise hundreds of varying replacement sizes against an ordered reference, including insertion and deletion. Invalid packets must leave the previous result intact. [Integration coverage](../../cli/tests/service.md) also checks reconnects, replacements, eviction and stale revisions.

## B19 preparing a second result

```rust
let mut client = ipc::Channel::burst(name)?;
let mut lines = ipc::Lines::default();
let mut output = Vec::new();
let n = client.update_for_copy(pattern, &mut lines, &mut output)?;
lines.copy_into(&mut output);
```

Keep both allocations across calls, with a separate `Lines` value for each active pattern. `update_for_copy` returns the updated private pages and match count. Only `copy_into` writes the second answer. With a burst channel on x86-64, the client issues cache hints for up to 512 KiB of the previous answer and up to that much already allocated destination capacity. Hints use in-bounds addresses, including spare storage whose bytes are never read as Rust values. The client checks for reply publication between groups of at most 8 KiB. A cache miss or a larger result simply leaves more work for the copy.

Use `update_lines` when the caller only needs the private answer. Other transports skip these hints. A rejected request leaves both the prior lines and output vector intact.

## B21 · Overlap the independent copy with the service

```rust
let mut client = ipc::Channel::burst(name)?;
let mut lines = ipc::Lines::default();
let mut buffer = Vec::with_capacity(512 * 1024);
for pattern in patterns {
    let pending = client.stage_copy(pattern, &mut lines, buffer)?;
    let count = pending.matches();
    let result = pending.finish();
    consume(count, &result.bytes);
    buffer = result.bytes;
}
```

Give each recurring pattern its own `Lines` for delta reuse. The example shows one scratch vector. Giving a different pattern the same `Lines` is valid and can force a full update. The vector is passed by value. On error the old pages remain available and the scratch allocation is dropped. Use `update_for_copy` plus `copy_into` when preserving the old vector on error matters.

`stage_copy` clears the vector and publishes a normal automatic line request. While waiting on a burst channel it copies at most 512 KiB of the previous answer into the existing capacity. Answers below 4 KiB skip this step. Between chunks of at most 8 KiB it checks whether the reply arrived. No staging starts before the request. A zero-capacity vector, a non-burst transport or an immediately ready reply leaves the entire copy for completion.

The reply passes the existing validation before any result mutation. A byte-changing replacement clears the page's recorded starting offset. A byte-identical replacement can update the count without writing the block again. A reset or a newly created page has no eligible position. The returned `PendingCopy` borrows the current private pages and owns the scratch vector, so the caller cannot mutate either between validation and final assembly.

`finish` visits pages in key order. A staged byte survives only if its page was reached on this request, still has the same position, contains identical bytes and lies inside the copied prefix. A moved page is rewritten even if the page contents survived. A partial final page keeps just its valid prefix. Earlier offsets from a failed or interrupted request are ineligible past the current key bound. Truncation handles shrinkage and empty answers. Once finished, the returned vector and pages are independently usable.

`CompletedCopy.staged` counts bytes written before applying the reply and `retained` counts the subset used directly. `bytes.len() - retained` is the number of bytes explicitly written to the vector during completion. Total explicit vector writes are `staged + bytes.len() - retained`. The counters exclude allocator moves, page updates, processor cache fills and memory-controller traffic.

## Adaptive staging

Use `ipc::Lines::adaptive()` in place of `ipc::Lines::default()` to adjust the staging budget independently for each result set. `staging_limit()` returns the ceiling for the next request. Start at 512 KiB. If more than 8 KiB of staged data was discarded, cap the next attempt at retained bytes plus 8 KiB. If an entire budget was staged and retained, grow by 8 KiB up to the initial limit. Interrupted clean staging leaves the limit alone. `finish` performs this accounting before returning ownership. Dropping a pending copy does not train the policy.

The budget controls speculation only. Completion always produces the full result, even if no bytes were staged. The ordinary and contiguous constructors keep their fixed ceiling.

## Owned replies with a movable start

```rust
let mut channel = ipc::Channel::overlap(name)?;
let mut lines = ipc::Lines::default();
let mut spare = Vec::with_capacity(512 * 1024 + 1024);
for _ in 0..rounds {
    let pending = channel.stage_window(pattern, &mut lines, spare)?;
    let matches = pending.matches();
    let reply = pending.finish();
    consume(matches, reply.bytes());
    spare = reply.recycle();
}
```

The returned CompletedWindow owns its vector. Its bytes method borrows a single contiguous slice of that vector. It remains valid after dropping the query state and closing the service. To retain a result, retain the object and use another scratch buffer. Recycling consumes the result, clears the length and returns the original allocation. Use stage_copy when a vector starting at zero is required.

For an old answer of at least 32 KiB and at least 1 KiB of capacity, staging can reserve 1,024 initialized bytes at the front. The staging budget applies to answer bytes only. If the new answer length changes by up to 1,024 bytes, score two possible offsets, one preserving the prefix and one preserving the suffix. A page contributes at most the bytes actually staged this request. Both positions are relative to the same allocation. The suffix start must fit in the initialized length. Keep the original start on a tie or when the shift is too large.

At completion, recheck the current key bound and exact byte position for each surviving page. Replaced bytes lose their staged position. The output fills every remaining gap directly from the post-update page state. The same assembly loop also handles the fixed start, zero available staging, interrupted copies, partial pages and resets. The individual retained and staged counters exclude leading padding. See [timings](../../../research/b32/window/README.md).

## Request storage

Each Lines value can reuse the allocation for one blocks-v1 request. Rebuild the message from the current pattern and version every time. Clear the string after the exchange even on error. Discard allocations above 4,096 bytes to keep long patterns from permanently increasing the retained storage. Clearing resets the length and does not erase previously used storage.

When the connection already owns this state, avoid incrementing and decrementing its shared identity's reference count. On a new channel the version sent must be zero. Install a new identity only after the reply passes validation. The regression uses two connections, a maximum-width version, a rejected newline, reuse with a shorter pattern, an 8 KiB pipe request and a subsequent short request.

The [paired experiment](../../../research/b32/frame/README.md) separates pre-submission timing from complete replies.

## Recent output buffers

Without `experimental-staging`, the client keeps using streaming stores for eligible appends and stores no history. With the feature enabled, when the mailbox allows preparation, stage_window records the cleared output address and a monotonic timestamp on the channel. A repeated address with a gap strictly below 600 µs selects cached stores during speculative staging. This can happen across different query objects on the same channel. The first request, a new address, a longer gap or a clock regression selects the original streaming policy. A failed update discards the history. Enabling `timing` alongside `experimental-staging` exposes the choice through window_cached.

The stored integer is only a hint. It is never dereferenced. Even a newly allocated buffer at the same address still starts empty, and the previous reply cannot supply unverified bytes. The 512 KiB staging cap, interruption check, page offsets and final copy are unchanged. Fixed-start stage_copy retains streaming writes. The [comparison](../../../research/b32/recency/README.md) separates timing after idle from warm bursts.

Tests compare both kernels byte for byte across all 64 destination alignments near the vector threshold and 8 KiB boundary. The history test covers exact expiry, address changes and backwards time. The existing movable-output tests exercise the cached branch, including offsets, multiple changes and resets.
