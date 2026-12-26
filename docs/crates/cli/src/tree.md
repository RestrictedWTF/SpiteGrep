# In-memory directory search

[Source](../../../../crates/cli/src/tree.rs) · [Protocol](session.md) · [Decision](../../../decisions/0007-trees.md)

Enumerate regular files through the [existing traversal](input.md), sort paths and divide them into contiguous groups. Start up to N persistent worker threads. Each builds its own documents, stores display prefixes once and signals readiness. An empty tree requires no workers. An open error drops the pool and joins all started workers.

The default stores an owned byte vector per file and closes the file. With `--mmap`, each document retains the same guarded view as a single-file session. Both keep file membership fixed until release or reload. The directory can change during construction, so provide a stable tree for a consistent snapshot.

Send a shared immutable compiled query, a count flag and the prior output allocation to each worker. Workers clear the vector, scan independently, and return the total and bytes. Count writes positive per-file counts. Lines preserves input order within each file. Receive replies in group order, including draining outstanding requests on failure. On drop, close the sender and join the thread to release all files before acknowledging a release.

The retained memory includes file contents or mappings, path prefixes and peak output capacity per worker. Request framing bounds each transport chunk. The worker still collects its entire group before returning it.
