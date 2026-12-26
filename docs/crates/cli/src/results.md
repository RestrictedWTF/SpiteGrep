# Incremental output

[Source](../../../../crates/cli/src/results.rs) · [Tree](tree.md)

A cache key combines the identity of a live compiled query with the output mode. Weak references prevent accidental reuse of an expired identity. Counts and lines are independent. A result holds a single ordered byte vector, the match total, dirty document indices and one part per positive file. Each part records the document index, match count and exclusive end offset. A clean absent part represents zero matches.

On a miss, workers record local offsets while scanning their contiguous ranges. Concatenate in range order and adjust offsets. Publish a result only after a successful search. On a hit, search dirty files, locate each prior segment by binary search and replace its bytes. Adjust the suffix offsets when its length changes. Insert or remove positive parts and update the total. Equal match counts still replace text. The caller receives the complete reply every time.

Both modes share a least-recently-used budget, by default 16 MiB. Charge allocated byte and part vector capacities, compact under pressure and evict oldest sets. When an answer cannot fit, use ordinary workers to deliver it in full. The budget excludes compiled queries, dirty sets, tree storage, in-flight work, allocator overhead and reusable buffers. It is not a process memory ceiling. Moving a long suffix and transferring the output can still cost time proportional to reply size.
