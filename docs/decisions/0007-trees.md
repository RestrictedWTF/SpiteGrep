# 0007 · Explicit tree sessions with persistent workers

Accepted for B7. [Measurements](../research/b7/README.md)

Keep one-shot traversal and the B6 single-file protocol. Require `--session --tree` before loading an entire directory into memory. Default to owned byte buffers. With CPython, four workers and warmed queries, the snapshot kept 79 process handles. File mappings kept 1,529. Owned bytes also leave source files available for editing. Users of immutable trees can opt into `--mmap`.

Cache bytes and compiled queries independently. Every search scans the loaded corpus. Refresh with `reload` and release everything file-related with `release`. Keep the same per-file output as the ordinary directory command, including path prefixes, while the terminal status gives the overall line count. Require binary frame readers for both count and lines.

Use persistent workers and contiguous groups of sorted paths. The file count per worker is simple and deterministic, though uneven file sizes can leave some workers idle. Each worker retains a result buffer. Large trees and dense matches can consume substantial memory. Future changes should measure output limits and byte-balanced grouping.

Retain the launcher's general two-pipe collector. Waiting before draining is safe only for bounded output, and neither that test nor pinning the parent consistently reduced the tail. Keep startup, response, and teardown as separate measurements.
