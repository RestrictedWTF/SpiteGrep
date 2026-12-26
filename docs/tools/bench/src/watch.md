# First automatic reply

[Source](../../../../tools/bench/src/watch.rs) · [Run matrix](../../lab/b9stats.md)

Run `launch 8,10,12,14 ROUNDS SEED watch EXE TREE ARM`. TREE selects `python`, `cpython` or `blood`. Use a multiple of 12 measured rounds. Start one pinned four-worker service per invocation and use the ordinary [pipe client](../../../crates/ipc/src/lib.md) in the resident launcher. Allocate a reusable receive vector and validate all six initial answers before warmups.

Shuffle the six query and output combinations in each block. Write version 1 then version 0 for each combination. Time the file operation separately. Start the first timer directly after the write closes or the rename succeeds. Send `auto` without a hint, consume the full framed reply into memory and stop after the terminal total. Compare bytes and total after the timer. There is no intentional settling delay, refresh retry or alternate query before the first request. A busy pipe can wait in the client.

Then time an identical automatic request, and validate the opposite output mode for the same pattern. Any mismatch fails the run. The launcher restores the original generated file on ordinary return, including request errors. It uses a new sibling temporary file in the `replace` arm. Keep the fixture private and idle. Forced termination can require rebuilding the generated copy.
