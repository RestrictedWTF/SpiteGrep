# B32 · Measuring owned copies

[Source](../../../tools/lab/b32window.py) · [Client](../../crates/ipc/src/lines.md#owned-replies-with-a-movable-start) · [Results](../../research/b32/window/README.md) · [Commands](README.md#b32-owned-results)

With a fresh destination, release directory and warm or idle mode, record both program hashes and run the independent hosts sequentially. Warm uses six passes through all tree permutations and alternates first position by pass and tree. Idle runs one pair per tree with 250 ms before each save. Each release invocation uses the standard 120 measured rounds per seed after warmup.

With only a folder argument, process existing raw observations. For ordinary release data, validate the full edit schedule with the [B32 analyzer](b32.md). For the two instrumented prototype trials, [join](b32trace.md) the clients and hosts by serial. In either format check the complete multiset of tree, workload, seed, round, query, edit state, input bytes, hit count, result length and transferred payload across policies. Byte equality is checked in the executable before a run can succeed.

The copy table has pooled, per-tree, per-workload and per-pattern rows. Remaining bytes equal output minus reusable staging. This counts bytes required in the final assembly pass. The 1 KiB optional prefix, allocator moves, cache traffic and separate private page updates are outside this measure. Instrumented finish times include bookkeeping after page updates. They exclude the speculative part of the copy and therefore need the adjacent full times.

The paired process runner accepts an optional pair of arm names. The original fixed and movable clients remain its defaults. The [read notification comparison](b32notify.md) passes window and signal to the same runner and has its own summary logic.
