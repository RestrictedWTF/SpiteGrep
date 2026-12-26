# 0004 · Select necessary byte positions on local data

Accepted for B4 on x86-64-v3.

Keep the existing literal verifier and record boundary rules. For two short literal branches, compare the candidate density expected from their first bytes with the estimated density of two mandatory positions. Estimate on each existing chunk to adapt to changes in source distribution. Stay on the first-byte path for tiny inputs and low estimated benefit. Keep the original strategy accessible with `--strategy=first`.

This design adds no persistent corpus state, separate indexing pass or file-specific patterns. Correlated bytes can defeat the simple product estimate. Fewer callbacks may still cost more when a second vector load and sampling outweigh the saved verification work. Keep the Windows access policy, runtime, output handling and partitioner unchanged while measuring this decision.
