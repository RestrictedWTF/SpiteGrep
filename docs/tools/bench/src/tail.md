# Exit and collection controls

[Source](../../../../tools/bench/src/tail.rs)

Use the archived B6 entry marker with `--version`. The child runs on the requested CPU with two pipes. Exclude any optional module probe. Cross two factors, randomizing all four arms in each round.

| Arm | Parent after spawn | Collection |
|---|---|---|
| normal | Original affinity | wait_with_output |
| pinned | Child CPU | wait_with_output |
| wait | Original affinity | Wait on process, then collect |
| both | Child CPU | Wait on process, then collect |

Wait-first requires known small output on both pipes. Stop on a five-second timeout. Never apply that path to searches with unbounded output. Parent affinity restoration after a pinned observation falls outside its timer. The command verifies version, status and monotonic QPC deltas. The final phase includes marker formatting, child shutdown and parent collection. The drain column measures time after the explicit wait returns and is zero in other arms.

An optional fresh log path records child PID, counter frequency, start, command completion and parent completion for [ETW alignment](../../lab/tail.md). Keep this file local.
