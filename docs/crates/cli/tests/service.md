# Independent service clients

[Source](../../../../crates/cli/tests/service.rs)

Launch the server in a temporary tree and wait for readiness. Invoke distinct CLI processes to confirm stale reads only on explicit snapshot reuse, forced refresh of a same-size edit, automatic membership changes, cache eviction, status codes and handling of invalid requests. Check a large binary payload across frames and six simultaneous clients. Verify a second listener cannot take the name. Stop the service, wait for exit and require subsequent clients to fail. Reject incompatible flag combinations.

B9 also exercises the Rust client directly after writes. Preserve timestamps on an equal-length edit, replace a file by rename, change multiple files, add nested directories and remove all entries. A sharing violation must fail the automatic request, leave the last answer available and allow a retry after unlock. Compare repeated output below and above a 1 MiB cache budget byte for byte.

B10 compares persistent framed and mapped channels with binary lines, no hits, malformed requests, multiple reconnects, exact arena capacity and overflow spanning multiple workers. Check that a locked second file leaves both prior answers intact and both updates appear after unlocking. Test query eviction, a mapped CLI request and a persistent client that queries after size changes, quits and releases the pipe.

B13 runs the mapped boundary cases over the mailbox too. Exercise idle wakeup, a failed regex followed by success, a reserved handshake, request sizes around the 4 KiB limit and above the pipe buffer, alternating UTF-8 hit and miss requests, reconnects and conflicting CLI flags.

B14 extends boundary, error and reconnect coverage to the blocking event transport. Kill a disposable session client after its handshake. Confirm the server releases the wait, accepts another client, advertises sleep, answers a query and then permits an ordinary pipe-controlled client.

For adaptive delivery, mix bursts and explicitly observed sleeps, rotate through edits and interleave invalid queries, count requests and full-line responses. Repeat the arena overflow and large request cases over this transport too.

The editor test opens an independent event-based connection. It checks that invalid operations, unknown paths, bad patterns, a late invalid range and a repeated revision preserve the expected state. A compound request inserts a second line, returns both complete lines, advances once and leaves the on-disk file untouched.

B16 exercises replacement by rename, truncation, deletion and recreation with retained handles and eager notification draining. It checks the expected Windows sharing violation when a retained reader conflicts with an exclusive open. A separate editor test replays 150 multi-position changes, switches between segmented and flat connections and compares complete output with independent line construction. Copy tests cover alignments 0 through 64 and lengths around the streaming threshold.

A reply that grows past the 4 MiB mapping must return the complete byte stream over framed IPC. The test then issues a no-match query on the same connection. Invalid combinations of eager processing, priority, editor mode and disabled watching are rejected.

B18 exercises contiguous and paged [client results](../../ipc/src/lines.md) against independently constructed output. The test alternates sizes, invalid UTF-8 content, no-match results, renames, stale revisions, query eviction, deletion and reconnect. An unchanged query returns only the 16-byte header. The old answer stays readable after disconnect.

An additional test crosses the 4 MiB mapping limit with a reset, checks the full framed response, shrinks the file to a single matching line and interleaves updates with mapped queries. A failed pattern must leave the client's previous answer readable.

## B19 burst regression tests

A real child service processes 120 alternating saves and replacements, including empty results, fast consecutive requests, pauses, invalid regexes and reconnection after deletion. The destination starts with a sentinel. Warming it must leave its length and bytes unchanged. Each subsequent full copy is compared against independently constructed output.

A second case runs without an eager event set. It crosses the mapped payload limit, recovers from a 5,000-byte invalid pipe request and checks an unchanged subscription. The handshake string is rejected as a user request. A normal count must still work on the same channel.

## B20 · Immediate reads during a save burst

The burst regression moves a single matching line through a 480,000-byte file over 96 saves. Two thirds of queries follow immediately and the remainder allow a short park. The test compares the current full line including its path and revision, then checks a count request on the same connection. Reusing the previous result would return the right count and the wrong bytes.

## B21 · Staged vector integrity

The service test reconnects three times and reuses a private answer with growing, shrinking, repeated and empty files. It deliberately submits invalid patterns. After a successful call it checks the complete vector and count, overwrites the vector and verifies a separate materialization from the private pages. The [IPC tests](../../ipc/src/lines.md) also vary page positions, prefix cutoffs, partial copies, full resets and scratch capacity.
