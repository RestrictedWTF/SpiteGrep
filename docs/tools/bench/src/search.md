# Search suite

[Source](../../../../tools/bench/src/search.rs)

Read the independent L and R line oracles from `target/b6`. Derive count text by counting LF bytes. Shuffle 20 single-process cases and two sessions together per round. One-shots use the B0 flags and patterns. Only the map arm adds `--mmap`. Require exact output bytes and empty stderr after timing.

Each session begins with a count on an untouched input, alternating L and R first by round. Count the other pattern immediately afterward. Both patterns are then compiled. Shuffle repeated counts and lines, including requests preceded by `reload` on the mapped session only. A remap sample includes the reload round trip. A warm sample uses the current view. Each successful remap request has already scanned that view before the next request.

Time from spawn through receipt of `ready` and each request from write through receipt of `ok`. Include frame parsing and pipe transfer. Verify payloads and counts after timing and require clean EOF and exit. Sessions can reuse a response buffer. The one-shot collector allocates for each child. Compare modes within the same timing boundary.

The separate `series` command randomizes the order of two fresh sessions per round. Each session alternates L and R for six counts, reversing the first pattern every round. Read QPC on each completed reply relative to the same spawn timestamp. This includes setup, the first scan and intervening client work. Check each count immediately and emit samples only after a clean shutdown.

The [tree launcher](tree.md) shares the same response header reader and treats EOF before a complete response as a protocol failure.
