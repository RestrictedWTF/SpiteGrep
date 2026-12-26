# 0009 · Use Windows notifications and cache complete tree replies

Accepted for B9. [Results](../research/b9/README.md) · [Previous refresh design](0008-refresh.md)

## Decision

Keep the B8 named pipe and request grammar. Arm one recursive [directory watch](../crates/cli/src/watch.md) before loading a service. Drain changes at the next automatic request. An idle service does no search work. The client sends the query without a file hint. This keeps the coordinator in charge of publishing the snapshot and makes a separate background mutation thread unnecessary.

Services watch by default. For unsupported filesystems or a metadata control start with `--no-watch`. Standard-input tree sessions opt in with `--watch` and issue `auto` commands. Mapped snapshots require stable files. Plain requests, `--cached` and explicit file hints keep their B8 meaning.

One known file can be reread directly even after a temporary-file replacement. Ignore parent metadata changes only when the parents belong to that path and the path passes the normal component checks. Require transient names to be absent and unrelated to existing entries. Inventory other batches. Force named documents and descendants of structurally changed directories to reload. Lost events force a full reread. Retry failed updates on the next automatic request and keep the old snapshot available for explicit snapshot reads.

Make [output reuse](../crates/cli/src/results.md) optional with `--cache-lines` and `--cache-counts`. Track dirty documents independently for each mode and compiled pattern. On a membership change discard indexed results because an insertion or deletion can change every following document index. Reuse unaffected documents in the new snapshot.

## Limits

This is a local, trusted, stable-root search service. Notifications may arrive late. A write concurrent with the drain or a filesystem that omits notifications can leave a query on older data. Hard links and alternate spellings can also hide changes at another name. There is no transaction across files. When the writer knows which file must be current, use `--changed` with its tracked spelling. Rebuild the snapshot for uncertain state. A metadata poll alone cannot detect every timestamp-preserving rewrite.

The fast path assumes repeated patterns with replies that fit. A first query, eviction, membership change or overflow may require a broad scan. Output is always sent in full. Report warm latency separately from startup, writes, cold searches and terminal rendering.
