# 0029 · Isolate persistent snapshots and verify live bytes

Experiment. Keep archival search opt-in in [tools/catalog](../../tools/catalog) with its own lockfile. The main Rust library, DLL, PowerShell module and CLI do not load persisted data automatically. B22 identified the need to distinguish a saved generation from current sources. Store the original bytes and the transposed filter in one archive. This costs more disk space than a signature file but allows exact reconciliation even when timestamps and file lengths agree.

Use checked rkyv access and a full-payload checksum for archives from a trusted local writer. Do not store them in the source tree or make them public. Use a new filename to publish a new generation. Sequential validation remains an opening cost. For live reconciliation, every unverified or changed document is searched directly. The current implementation reads all present files before merging. Avoid promising instant startup or live freshness from a mapped file alone.

Keep 16 bits as the experimental default. The [comparison](../research/b29/README.md) found little extra selectivity on the main symbols at 18 bits and much higher open costs. Queries with no provably required literals retain the full scan.
