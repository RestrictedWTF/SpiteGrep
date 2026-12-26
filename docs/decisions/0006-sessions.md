# 0006 · Reuse one stable file across requests

Accepted for B6.

Keep streaming as the default one-shot path. A mapping has a substantial first-touch cost on the B6 machine. Opt in to a persistent single-worker session for repeated searches. Bind the file, backend and strategy at launch. Reuse compiled patterns and a read-only view. Keep an explicit release and reopen operation for changes. A live streaming control handles files that must remain writable between queries.

Use standard pipes so the caller owns the child lifetime. Length-prefix the output to preserve arbitrary line bytes. Send a terminal status even for zero hits and make a failed reload visible. Retain at most eight queries and no previous results. Leave concurrent clients, tree snapshots, indexing and automatic file change tracking outside this protocol.

Use a separate Rust benchmark executable. Keep spawning, pipe collection and search timing native. Record initial readiness, first query, warm requests and explicit remapping separately. Retain Python for independent fixtures, historical comparison and statistical analysis.
