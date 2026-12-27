# Full replies following real saves

[Source](../../../../tools/catalog/examples/edits.rs) · [Reproduction](../../lab/README.md#b32)

Run against disposable copies of the [B10 fixtures](../../lab/b10.md). The program reads the B21 order for each tree, uses two seeds and drops twelve warmups per seed and case from the analysis. Hot edits alternate one file. Mixed and resize edits rotate four files. Resize also appends one to four LF bytes. The tool checks path components, the starting files, each state transition and every input length. It resets the original files between cases and on ordinary exit. Never supply a user checkout as the fixture.

Use three previously compiled queries. Direct runs a new lookup per request. Tracked registers the three results. Retained also keeps shared file handles. Pipe launches the sibling catalog executable once and sends the same patterns to a watched process with retained handles. No request supplies a changed path. The client uses a cleared output vector with recycled capacity.

After any requested sleep and a real write, start timing at return from the close. Embedded calls poll notifications, refresh and then materialize all output bytes. Record the refresh boundary, require an advanced revision and reject a rewalk. Pipe time includes the request write, header decoding, resize and last byte read. That protocol exposes neither internal phases nor the revision. For both paths compare the complete answer against the earlier byte fixtures after trimming their tree prefix and stably sorting by relative path. Reject stale counts and byte mismatches. The harness reports elapsed time per save. It does not measure how long a sleeping service alone takes to wake.

The optional stream arm uses the same tracked queries and handle policy as retained and selects the IPC streaming copy kernel. In a separate phases build the embedded replay records wall times for the save, directory drain, file load, actual read loop and tracked output copy. Sample CPU numbers just before the write and after the full answer. Those endpoints cannot reveal every migration. The timer includes the profiling calls. No timing or CPU sampling is added to the ordinary library build.

Shared launches a separate watched catalog server with retained handles and a burst mailbox. Keep one client result per pattern. When sleeping between saves, check the server's advertised wait state before writing. Time from close through stage_copy and finish, including all work required to complete the destination vector. The server receives the pattern and base version only. The byte oracle applies to all transfers, including zero-length replies.

Adaptive uses the existing 600 µs request wait without speculative copies. Overlap combines that request wait with burst staging. In all three shared modes log payload length including record headers, bytes staged during this request and staged bytes retained in the final answer. A reset performed after the last measurement cannot overwrite the measured reply dimensions.

The strict arm uses the same independent overlap channel as overlap but omits retain when launching the server. Both modes use the same comparison, input files and client-side staging.

Build both executables with phases to measure the independent host on a [shared clock](../src/timeline.md). The client increments its sequence on successful searches, including initial lookups and reset checks. Record the sequence and timing before running the final reset in a block. The joint analysis associates each timed lookup with the corresponding server version.

The window arm uses the same channel, save schedule and retained-file service as overlap. It recycles the last private result allocation at the beginning of the timed request and receives a [CompletedWindow](../../../crates/ipc/src/lines.md#owned-replies-with-a-movable-start). Every initial, measured, warmup and reset answer is compared through its complete byte slice. The independent timer includes selection of the start offset and all writes needed to obtain that slice. The driver reports the visible result length, excluding internal padding.

The signal arm pairs the same movable private copy and overlap mailbox as window with the host's explicit signal option. No path hints, edit bytes or extra client messages are sent. The driver verifies the parked state after idle and checks the complete first reply.

The release driver measures three consecutive instants before fs::write, immediately after its return and immediately after search finishes. The write_close_ns field covers the first interval. The original full_ns field covers the second interval through the complete owned answer. The transaction_ns field spans both using the same start and end. The optional sleep, preparation of the edit bytes, byte oracle, CSV output and resets are outside these clocks. The phases build keeps the historical cross-process format.

The prime arm is identical to signal on the client side. Only the host argument changes. The client records both clocks in regular release mode. Its phases build retains the common timeline and still validates every first reply.

The phases build takes a copy of the client submission timestamps before any reset queries. Submit and swapped bracket the atomic publish. Sleeping records the old mailbox state and sent follows the optional notification. No release CSV columns change.

The remote phases run adds stage_end, observed, client_waited, client_cycles and finish_cycles after sent. Stage end follows speculative copying. Observed follows validation of the mapped reply state. Client waited marks invocation of the event wait. Sample the thread counter just after close, just after the applied timestamp and after the final timestamp. The first and last samples bracket the client search, while the last two bracket final assembly. Take these snapshots before running the oracle or resetting files. The samples include counter overhead and the boundaries differ slightly from the wall timers.

The dispatch build appends client_switches after finish_cycles. This is the change in the current client thread's context switch count from immediately after the close marker until after the final timestamp. It excludes the pre-save sleep and the write. Each snapshot reads the switch count first and the cycle counter second.

## Mixed pause diagnostic

Enable `phases,experimental-staging` to observe adaptive decisions. With `phases` alone the client uses the standard policy and reports zero for cached. Pass `mixed` as the pause argument for the [recent buffer test](../../../research/b32/recency/README.md). Each twelve-round cycle uses pauses in milliseconds of 0, 2, 0, 8, 0, 32, 0, 64, 0, 250, 0 and 0. Verify the listener is parked before each save with a positive pause. Record requested_ms and the channel's cached staging choice in the client trace before restoring any fixtures. The client learns its policy from runtime history and receives no pause parameter from the driver. A numeric pause retains its ordinary behavior.
