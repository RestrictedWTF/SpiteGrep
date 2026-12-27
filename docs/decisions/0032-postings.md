# 0032 · Persist occurrence tables beside the source archive

## Decision

Keep the B29 source archive readable on its own. Store suffix keys, terms, line coordinates and posting lists in a second immutable mapping. Bind it to the archive payload digest. Open both with read-only sharing and check their structure before borrowing the tables. Retain temporary hit lists and bitmaps on the heap. See the [layout](../tools/catalog/src/postings.md).

A reader can choose a stable [snapshot](../tools/catalog/src/main.md) or [watch a directory](../tools/catalog/src/live.md). Live startup queues directory change requests before the initial reconciliation. Exact bytes catch even same-size replacements with unchanged timestamps. Factor the Windows request and relative-open code into [spitegrep-watch](../crates/watch/src/lib.md) so both the CLI and catalog use it.

## Tradeoffs

Persisting the tables uses more disk space and requires a one-time build. Reopening still pays for mapping, validation, scratch storage and the first access to source bytes. Read-only mappings and checksums assume a trusted local writer. Verifying every posting against every source line would recreate much of the construction work.

Allow saved occurrences to contribute only outside changed line ranges. Compare bytes against the saved generation so the overlay still works after skipped intermediate revisions. A broad rewrite can require a whole-file search. Reconcile the tree on membership changes and notification loss. Keep writes and deletions out of the immutable pair. Rebuild offline when the overlay grows too large.

Allow callers to register a bounded working set explicitly in the pipe host. Each registration trades memory for reuse and holds the rendered answer. Unregistered queries still search the current view. Measure copied bytes, notification processing, first open and end-to-end pipe timings separately. Keep shared file handles optional because Windows sharing rules affect other programs. See the [results](../research/b32/README.md).

## Independent delivery

Reuse the existing versioned IPC line protocol. Keep the initial query result private to each process, send replacements relative to a confirmed version and have the client finish a separate vector on every call. Space file keys by 64 so a page holds at most 16 ranks. Make overlap an explicit [negotiated option](../crates/ipc/src/mailbox.md#b32) to preserve the original adaptive and burst behaviors. The bounded adaptive wait trades CPU time during bursts for fewer scheduler transitions. It ends when there is no further work.

## Watcher polling

A wait on the shared request word alone leaves directory completions queued throughout a busy interval. Polling event handles separately helped medians but added a Windows wait to every check. Instead, give interested listeners an opt-in callback to poll their queued requests in the existing overlap window. The ordinary search listener keeps the old behavior.

Use an early notification only to collect names and warm memory. A writer may still be changing the file. Preserve the read and validation boundary at request time. Never extend the 600 µs polling interval to wait for a future save. Keep traces and release comparisons separate. [Paired measurements](../research/b32/dispatch/README.md) show why the tail remains an open issue.

## Notification ownership

Keep one listener responsible for receiving directory completions and rearming the queue. In the [parked watcher study](../research/b32/wake/README.md) a preliminary design that moved this work freely between two waiters could return stale bytes at the right length and count. The follow-up designs preserved the observed answers but added work and missed the tail target. Retain the direct polling path and keep the experimental changes outside the compiled crates.

Require an exact byte comparison immediately after each save. A retry can help diagnose a failure but cannot replace the failed sample. Separate placement at handler entry from uninterrupted residency when interpreting the traces.

## Finding changed lines

Use the [common prefix scanner](../crates/scan/src/prefix.md) to find an exact mismatch before expanding to shared line boundaries. A small edit can otherwise cause a full page of unrelated matches to be searched again. Keep both input slices in bounds and stop looking for a short patch after eight unsuccessful newline candidates. Cover the remainder on the sixteenth probe to bound work on fragmented edits. Preserve full byte validation and merged spans even when the lengths differ. The [measurements](../research/b32/lines/README.md) separate patch construction from full service replies and include a whole-file rewrite where the old comparison was cheaper.

## Choosing where a private answer begins

A line can grow near the front while the rest of the results keep their byte order. Starting a new answer at a fixed address forces the client to rewrite every displaced page even if it already copied those pages while waiting for the server. The optional [window API](../crates/ipc/src/lines.md#owned-replies-with-a-movable-start) adds a bounded prefix to the client's scratch buffer. With the response in hand, score the original and suffix-preserving offsets by usable bytes, then assemble the complete answer at the better offset. This decision uses the reply, without advance knowledge of the edit or changes to the server protocol.

The tradeoff is an extra walk through the relevant page entries for small length changes and up to 1 KiB of explicit padding writes. The returned object exposes a slice and can surrender its allocation for reuse. The existing fixed-start Vec API remains available. Both return fully independent data. See [measurements](../research/b32/window/README.md).

## Optional read signals

Keep the queued directory watcher for all clients. Offer local fixed NTFS users a separate service mode that requests read notifications on up to eight retained files. A break can let the parked host collect a path before the save is complete. Reuse the existing wait and bounded polling loop. Avoid scheduling a second polling thread. The [synchronous preparation trials](../research/b32/early/README.md) increased writer and response latency, so early callbacks continue to limit themselves to notification processing and memory hints. No speculative file contents survive into the query.

Registration uses an additional shared handle per slot. A writer can conflict with these readers and a notification can arrive late. Keep reopening as the default and the retained directory-only mode available. Register only after a quiet interval within the existing polling budget to avoid repeated requests during bursts. Test the [tradeoffs](../research/b32/notify/README.md) on the same workload and binaries.

## Speculative work during the save

Keep the separate reader and the alternative archive preparations in [reproducible research patches](../research/b32/reader/README.md). The worker delivered too few usable candidates. The extra copy adds traffic. The [longer release comparison](../research/b32/reader/README.md#regular-release) found that the archive stamp query reduced idle misses but regressed during warm bursts. In all three cases preserve the ordinary post-request read, both live file checks and the complete first response as the correctness boundary.

## Document positions in recent readers

Keep an exact name, live rank and optional original rank with each of the eight reader slots. Invalidate the slots on structural changes and reconciliation. This eliminates searches over sorted names for common paths. It adds storage for up to eight names. The [paired release trials](../research/b32/rank/README.md) do not establish a general speedup. The cached positions confer no authority to skip a live read.

## Archive metadata on wake

Expose `prime` as an explicit experiment for compatible in-place writers. Keep ordinary reopen as the default. Distinguish an actual event wake from an active poll in the mailbox and distinguish a successful read break from a failed completion. Only allow an archive metadata query when a wake supplies one clean break, the pending batch gains a single eligible path, both buffers exist and no request is already waiting. Failures of the optional probe have no bearing on source validity. This deliberately avoids scheduling an archive query on every edit during active polling.

The cost can overlap the write or extend beyond it. Report both client clocks and a separate instrumented coverage check in the [parked comparison](../research/b32/gate/README.md). No extension to the spin budget or scheduler controls is required.

## Distinguishing listener delay from preparation

Retain the existing disconnect timeout. In [the timed IPC study](../research/b32/handoff/README.md), every liveness check completed before the write returned. Keep request and receipt timestamps thread-local behind the timing feature with no shared format changes. Continue with a single host. Two independently maintained overlays cost more even when only the first reply is timed. Processor-level associations warrant a concurrent trace and no scheduler overrides.

## Reusing client request storage

Keep a bounded allocation with the incremental line state and reuse connection ownership on successful same-channel updates. The ordinary wire format, live refresh and result copy remain unchanged. The [fixed-host trials](../research/b32/frame/README.md) show a shorter pre-submission interval across all three trees. The observed end-to-end p99 moved in both directions, so this change is justified by avoiding repeated work in the client. It cannot establish the service deadline.

## Repeated directory writes

A modification already represented by the sole pending path needs no new allocation. Use exact UTF-16 equality before constructing another Windows string. Preserve the pending entry, all changes of structure and the parser's validation of the rest of the chain. Keep the comparison bounded to one candidate. The ordinary set still handles multiple filenames and path normalization.

The [paired host trial](../research/b32/duplicate/README.md) separates final drain time from the count of duplicate records across the entire batch. Only diagnostic builds count the records. Neither mode skips the post-close read or changes the index, result protocol or wait budget.

## Separating reply observation from result updates

The original application timer includes the tail of speculative staging, observation of the mailbox transition and applying its data. Keep that aggregate for comparison. Add two client timestamps and record entry into the event wait path. Preserve the protocol, ownership rules, polling budgets and normal release clocks.

Add current-thread cycle deltas behind the phases feature. Compare with elapsed time within each clock on the same machine. Keep the complete first-answer timer as the acceptance test. The [study](../research/b32/cycles/README.md) reports associations with endpoint processors. Assigning a delay to an interrupt or driver requires simultaneous evidence.

## Scratch buffer cache hints

Retain the existing read prefetch on both inputs. The [write prefetch experiment](../research/b32/intent/README.md) showed no median paired transfer gain in the 104–133 kB group and a loss in the largest group. Keep the guarded assembly and counter in the research patch. A lower pooled p99 by itself is insufficient when the intended phase shows no reliable improvement.

## Preserve both prefetch inputs and forward order

The [input rotation](../research/b32/buffers/README.md) found different benefits from each range. Visiting the read destination reduced time in the file transfer and visiting the archived input reduced time in comparison. Keep both and preserve the current interrupt check between page pairs. The reverse-order candidate had fewer parked misses, but the [release run](../research/b32/buffers/README.md#release-check) showed worse warm tails and higher parked p99 on each resize workload. The three alternatives remain research patches.

## Page order after a read break

Retain forward page order on both paths. In the [wake-only trial](../research/b32/wakerev/README.md) both versions passed all nine warm workloads and four parked ones. Restricting reversal to the archive probe branch still increased parked resize p99 on each tree. Preserve the patch and instrumentation for reproduction. Continue measuring concurrent service preparation and client staging separately before assigning a missed deadline to the file read.

## Stores during client staging

The [four-policy comparison](../research/b32/stores/README.md) supports preserving streaming writes during final assembly. Cached writes during speculative staging helped warm replies. The longer release trial found increased p95 on the largest pattern on every tree after idle and fewer passing parked workloads. Keep the current client. Archive both experimental patches and treat the two timing regimes separately. The client must still own a fresh, contiguous answer on every request.

## Recent output buffers

Keep the saved index and the watcher integration. Leave streaming writes as the default for movable replies. The opt-in `experimental-staging` feature selects cached speculative writes on a recently reused output address. It changes no file reads, validation rules, transport fields or scheduler settings. The 600 µs cutoff matches the existing burst window. The [gap study](../research/b32/recency/README.md) does not establish an optimal cutoff.

The adaptive client reduced the largest warm query's median across all 18 matched tree passes. It also wrote more speculative data that could not be retained. The [rebuilt run](../research/b32/recency/README.md#rebuilt-confirmation) passed eight warm workloads and three after 250 ms idle. The requirement of sub-100 µs p99 in every workload remains unmet.
