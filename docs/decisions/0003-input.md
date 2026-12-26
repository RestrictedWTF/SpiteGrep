# 0003 · Keep streaming and make parallel input explicit

Accepted for B3 on Windows x64.

Start with 256 KiB reads. A larger read buffer showed little improvement and a read-only mapping was more expensive on this host. Keep both options available for controlled comparisons. Preserve a one-worker default for comparable timings and bounded output memory.

Use a direct Archmage first-byte scan for short alternative literals. Compare complete literals before recovering boundaries. Count needs only the end of a matching record. Preserve the paired-byte path for longer alternatives and the other backends. A required literal from a top-level concatenation can also reject records before the general regex runs.

For multiple workers split a single file at LF boundaries, open independent handles and emit in file order. Split directories by sorted file groups. This version trades temporary output memory for deterministic ordering. Uneven file sizes, long records and dense output are reasons to revisit partitioning and bounded queues.
