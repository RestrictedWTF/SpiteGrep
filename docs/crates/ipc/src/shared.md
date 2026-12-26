# Shared result region

[Source](../../../../crates/ipc/src/shared.rs) · [Protocol](lib.md) · [Decision](../../../decisions/0010-delivery.md)

One server-side region belongs to one live shared connection. The server creates a pagefile-backed Local mapping under a fresh name with the pipe's user-specific access list. Creation fails on an existing name. The client checks the name format and opens a read-only view. Both sides map exactly 64 header bytes plus 4 MiB of result storage. Dropping a region unmaps its view and closes its handle.

The first aligned word holds a generation. A release store follows the server's final payload writes. The client checks the offset, length and next generation with an acquire load before constructing its slice. A successful mapped response advances the generation even if no output bytes changed. Errors and framed responses leave it unchanged. One outstanding request is allowed. The server waits for the next request before writing again. Rust's borrowed reply ties access to the mutable channel borrow. Use a trusted server and local account. The generation check cannot protect a client against an untrusted writer.

On a cache hit, associate a stable answer ID with a disjoint slot rounded to 256 bytes. Allow another 256 bytes of growth within arena capacity. Copy the complete answer on first use. Later hits copy only the dirty interval. Grow by allocating a fresh slot, clearing the table on arena wrap. Uncached worker output resets the table and fills from offset zero. If a reply crosses capacity, frame the already staged prefix, the crossing chunk and every subsequent chunk through the pipe. The full-order and overflow tests are in [service](../../cli/tests/service.md).

The internal `Mapping` owns the handle and view for both result and control regions. It rejects collisions and unmaps on drop. The control mapping is independently sized and writable on both sides. Only the result writer mutates the patch slots. See [mailbox](mailbox.md).

## B16 layouts

A segmented connection keeps the gap in its physical slot. A second aligned atomic word in the 64-byte header packs two 32-bit offsets relative to the slot. Publish the bounds before the normal generation and mailbox completion. Check ordering and range against the response length on receipt, then validate slot bounds and generation before exposing logical slices. A zero-width gap means a single slice.

Flat connections store logical bytes contiguously. Translate the changed physical interval into logical offsets, extending through the suffix when logical length changes. Keep the previous slot length for this check. New slots receive a full copy, and oversized replies fall back to ordinary logical framing.

## B18 idle prefetch

After a successful directory wake on a segmented connection, issue temporal hints at 64-byte intervals over up to eight most recently allocated result slots, bounded to 768 KiB total. Only occupied lengths are considered. Allocation order is independent of the pattern the client will send. A block update uses ordinary bytes and clears the region's slot table. The read hints neither publish a result nor change generation state.
