# Completeness and archive validation

[Source](../../../../tools/catalog/tests/answers.rs)

Compare candidate inclusion, counts and full-line bytes against a line-by-line reference over random and fixed byte inputs. Include empty sets, partial 64-file rows, short and absent literals, two-literal alternatives, ordered expressions, invalid UTF-8 and broad fallbacks. Reconcile insertions, deletions, changed keys and same-size replacements. Test duplicate names, bad versions, invalid dimensions, truncation, byte corruption, file sharing and refusal to overwrite. The CLI fixture restores an old write time after a same-size edit, removes a source and adds another. It compares live output with the saved generation.

## B30

Compare both line index operations with scalar reference regex searches. Exercise repeated hits, binary data, overlapping suffixes, single and multiple alternatives, short and Unicode fallbacks, 8,200 lines across two bitmap levels, a different mapping, and interleaved insertions and removals. Reuse scratch between answers to expose uncleared bits.

## B31

Pipe the same sequence through both session modes. Verify byte lengths, embedded NUL and invalid UTF-8, a CRLF request, error recovery, a general regex fallback, changing queries and a quit followed by ignored input.

## B32

Round-trip the saved tables, test foreign generations, truncation, invalid payloads with recomputed checksums, and exclusive file creation. Compare uncached and tracked calls with a fresh scalar reference after byte edits, file length changes, restored timestamps, changes in multiple documents, rename replacement, directory moves, addition and deletion. Repeat with retained handles disabled and enabled. Pipe clients check exact frames across mapped and watched searches.

Exercise shared memory with two client-side bases for one pattern, a pattern switch, clearing a matching file, atomic replacement, file removal, an earlier sorted addition, a forced resync and reconnection. Verify the full client vector and a header-only unchanged update, an edit that leaves the answer unchanged, the overlap handshake and a reset after exceeding 64 distinct patterns.

Wait for the overlap listener to park, write two different revisions before the next query and check that the final copy has the later bytes. A phases build must produce ordered timing records on normal shutdown. An ordinary build ignores the timeline environment variable.

The [wake study](../../../research/b32/wake/README.md) exposed a stale reply with the right byte and line counts in a discarded prototype. The overlap test now checks 48 consecutive full replies with a changing fixed-width number and a constant match count. It waits for a parked server every eight steps and issues twelve extra writes every seventh step to exceed the five notification slots. Each request must return the final text on its first attempt.

For the [line comparison](../../../research/b32/lines/README.md), edit 2, 15, 16 and 20 separated matching lines in one file. Check tracked and fresh results against scalar output with both file policies. The 16th difference exercises the fallback covering all remaining bytes.

The independent protocol test runs against both retain and signal. It verifies same-size rewrites, burst saves, version resets, connection changes and edits across ten additional paths, forcing reader eviction. It also replaces the last file by rename and checks the exact contiguous answer. In the phases configuration the signal run must record positive arm and completion counts while the retained control must record neither.

The reader-position regression creates twelve files, edits one, then adds a file that sorts before the originals. Repeated writes cover more than eight paths, including the new path with no saved rank. Restoration, eviction, movement of all live positions and eventual removal of the new path run with and without retained handles. Registered and unregistered line output and counts must agree with the scalar scan.

The prime service runs the same end-to-end checks as retain and signal. With phase tracing enabled the test checks receipt of read breaks, verifies every probe is bounded by a qualifying wake and dispatch, requires a successful sample for prime and rejects any probe for other modes.

The 33-field diagnostic host format must preserve ordering between event wait, optional timeout, event return, readiness and handler entry. Check that both file stamp durations and transfer combined fit inside reader elapsed time.

Also bracket every overlap submission in the repeated save loop. Its local publication timestamps must be ordered inside the call.

The current host trace extends the 33 timing fields with a count of repeated modified names. Check the original timestamp positions even when more counters follow. Parser tests in [watch](../../../crates/watch/src/lib.md#repeated-writes) exercise the counter directly.

The [cycle trace](../src/timeline.md#thread-cycles) adds two more columns after the repeat count. Check that read cycles fit within the enclosing handler count, and check that a timed transfer has a nonzero count.

Two [dispatch counters](../src/timeline.md#dispatch-counters) extend the current schema to 38 columns. Without a host preparation marker the first of these counters must be zero.
