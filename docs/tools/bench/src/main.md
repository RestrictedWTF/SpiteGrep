# Windows benchmark launcher

[Source](../../../../tools/bench/src/main.rs)

Build `cargo build -p bench --release --locked`. The `launch` executable takes a logical CPU index in the current group, positive measured round count and a shuffle seed, then a subcommand. Start with five negative warmup rounds. Pin the parent before reading QPC, spawn the child, restore parent affinity immediately and verify the inherited child mask. Time to completion includes pipe capture and waiting. The launcher expects trusted tools that terminate. Discard partial CSV output on failure.

`startup LEFT RIGHT MODULE` checks that two separate paths contain identical bytes, randomizes the order of each pair, and runs the [entry example](../../../crates/cli/examples/entry.md) with `--version`. Verify a consistent version string. Collect QPC ticks and the module state on stderr. Split wall time at Rust main and command completion. Report the observed state without changing system settings. Use the [analysis](../../lab/b6stats.md) to check the expected assignments.

`search B5 B6 BGREP RG` runs the [one-shot and persistent suite](search.md).

`series B6` times six alternating counts from process launch in each [session mode](search.md). Use an even number of measured rounds to balance the starting patterns.

B7 accepts comma-separated CPU indices for a shared child mask. [`tree EXE NAME`](tree.md) uses one worker per selected CPU. [`tail ENTRY [LOG]`](tail.md) compares wait and parent-affinity choices with the B6 entry marker. Run tail with a single CPU.

B8 adds [`edit B7 B8` and `burst B8`](edit.md) for shuffled post-edit controls and isolated service timing. Both write only to the prepared private fixture copy in target/b8.

B9 adds [`watch EXE TREE ARM`](watch.md) to time the first automatic reply and repeat after a save. Each run starts one foreground service.

B10 adds [`delivery EXE TREE ARM CASE`](delivery.md) for automatic full-line searches after single-file and paired edits. Use the [B10 lab guide](../../lab/README.md#b10) to prepare the independent answers.

## B19 unrestricted placement

`launch free ROUNDS SEED delivery EXE TREE ARM CASE` uses a zero sentinel internally and skips both affinity writes in `Lab::spawn`. It requires equal current and system masks and the Windows normal process priority class for parent and child. Their masks must match. This option is restricted to the normal-priority line-update arms. The service uses one search worker independently of the number of eligible logical processors.
