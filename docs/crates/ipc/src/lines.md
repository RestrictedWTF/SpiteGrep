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
