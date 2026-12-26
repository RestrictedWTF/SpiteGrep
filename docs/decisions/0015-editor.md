# 0015 · Post-idle full answers

[Measurement](../research/b15/README.md) · [Protocol](../crates/ipc/src/edit.md) · [Library](../crates/cli/src/editor.md)

Keep the B14 end point. Stop the timer only after copying every byte to caller-owned memory. Include work from file close to request submission, sleep recovery, refresh or edit application, search, result publication, reply signaling and client copy. Record the write-inclusive distribution separately. Evaluate each of the nine combinations independently.

The existing watched snapshot remains the default. It discovers changes and reads the files. Cache full-line output in line-aligned parts so that small edits can retain existing output in other parts of a file. Disk refresh compares complete slices before reuse. This still pays for reading and comparing the source. The upper limit of 64 parts bounds dirty storage to one mask per changed document per answer. Large suffixes, output relocation and a cold query can still cost a full scan or copy.

Offer a separate editor snapshot for hosts that already own all edits. Bind the file table at open. Validate the expected session revision, query, path and byte ranges before committing an edit. Apply the batch and search in one request. This reduces disk work and eliminates a second wakeup. External changes cannot be inferred safely. Never mix this protocol with automatic filesystem refresh. A writer that loses its revision history must rebuild the view.

The same mode works as a Rust library or through an explicit editor service. Keep process affinity in the lab and let applications choose scheduling. Preserve B14 event waits and require no system integration or polling core. Report ready deltas, timed delta construction and an unrestricted-client comparison separately.
