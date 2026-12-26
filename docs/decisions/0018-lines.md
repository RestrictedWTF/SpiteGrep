# 0018 · Keep complete line results in the client

Accepted for B18 as an opt-in Rust IPC interface.

B17 showed two distinct costs for an independent service. The server had to wake, drain notifications and compare each changed file. A client that needed ownership then copied up to half a megabyte from a mapped answer even after a one-line change.

## Client ownership

Offer a versioned update path alongside ordinary full replies. One `Lines` value owns the output for a query. The client can retain that value across later requests. The service remembers the revision and dirty source blocks for that compiled pattern. A hit transmits replacements for those blocks, including deletions. A reset sends all matching blocks. The client validates the record sequence before changing its previous answer. The [protocol](../crates/ipc/src/lines.md) uses fixed-width records and inline bytes.

This moves storage to clients that opt into the API. Each active answer needs its own buffer and block index. A client switching patterns in one buffer remains correct but can trigger frequent resets. Only one revision per compiled pattern is retained by the service. A second consumer presenting an older ticket gets a full reset. Structural changes that alter document ordering invalidate previous tickets. The initial snapshot requires a complete scan and can require a large temporary payload.

Both layouts provide complete private ownership. The contiguous layout exposes one slice and moves either a prefix or suffix on resize. The paged layout bounds most movement to a small group of documents. A consumer needing a second independent vector pays for a full copy. Keep that timer as a separate result, along with a full-reply service comparison.

## Notification and copy timing

Use the existing normal-priority eager listener. Prefetch the old document and the matching spare read destination on a filesystem event. For segmented replies with resident shared slots, prefetch at most 768 KiB from the last eight allocated slots. The update path uses an ordinary binary payload and does not retain those slots. The listener blocks on events between saves. No process gets a priority increase, a changed path from the editor, a client advance signal or a clock-based warmup.

Early work can delay the writer on a shared CPU. Publish save-inclusive latency and the actual pause. Measure all three patterns with the full 250 ms pause in the primary arm. Compare the largest query separately. [Matrix](../tools/lab/b18.md) · [Results](../research/b18/README.md)
