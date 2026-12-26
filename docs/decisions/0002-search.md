# 0002 · Keep candidate generation separate from verification

Accepted for B2.

Use Archmage as the default x86-64-v3 classifier. Rust owns the tile size, scalar tail, query plan, record boundaries, matching semantics and output. Compile ISPC and Highway into the same executable under the native feature. This moves the external build dependency into an optional part of scan. The B1 lab stays an explicit workspace member.

A probe may reject a record only if a match requires those bytes. Keep regex::bytes as a reference, a fallback and an independent verification option behind the same filter. A full-record result permits skipping all later candidates on that record. The engine can therefore avoid tracking overlapping match spans. It cannot yet implement capture output or match counting.

Use sparse line recovery as the starting point. Compare generating LF masks alongside candidate masks with recovering boundaries only at candidate locations. Include a minimal file and stdin command in B2 to let external CLIs perform the same output work. Keep parallelism, traversal and I/O policy experiments for B3.
