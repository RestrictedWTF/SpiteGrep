# Research sequence

| Stage | Deliverable |
|---|---|
| [B0](../research/i7-14650hx/README.md) | Establish process times for reference programs on a hash-checked log. |
| [B1](../research/i7-14650hx/README.md) | Compare byte classification, mask output and generated instructions on one performance core. |
| [B2](../research/b2/README.md) | Verify literals and regexes, count each matching line once and compare sparse and fused line recovery. Measure a minimal one-file command alongside reference programs. |
| [B3](../research/b3/README.md) | Attribute process overhead, compare streaming and mapping, and test ordered parallel search on public code. |
| [B4](../research/b4/README.md) | Adapt literal probes to local byte frequency, repeat CPython comparisons and separate Windows costs. |
| [B5](../research/b5/README.md) | Trace Windows startup and file reads. Compare a work queue against static partitions on four P-cores. |
| [B6](../research/b6/README.md) | Launch benchmarks in Rust, reuse stable mappings and measure module startup costs. |
| [B7](../research/b7/README.md) | Measure first access, trace parent and child waits, and retain searchable source trees. |
| [B8](../research/b8/README.md) | Refresh snapshots incrementally, balance byte ranges and query a local service across CLI invocations. |
| [B9](../research/b9/README.md) | Watch Windows directories, update full-line replies and measure automatic queries on larger source trees. |
| [B10](../research/b10/README.md) | Publish shared results, stage mixed-file edits and measure changing query sets. |
| [B11](../research/b11/README.md) | Select workers automatically, prove cuts stable after edits, compare four Blood CLI cases and filter cold queries. |
| [B12](../research/b12/README.md) | Trace automatic edits by phase, add numbered output, compare Blood site workloads and measure literal tails. |
| [B13](../research/b13/README.md) | Expose the Rust library, compare mailbox and pipe control, and quantify idle wakeups and per-file buffer reuse. |
| [B14](../research/b14/README.md) | Measure event wakeup, post-idle full search, complete result copying and quiet CPU use separately. |
| [B15](../research/b15/README.md) | Compare watched and revisioned edits through full ownership after a pause in each of nine cases. |
| [B16](../research/b16/README.md) | Evaluate automatic post-close p95 and editor p99 with segmented copies, retained readers and event-driven prefetch. |
| [B17](../research/b17/README.md) | Measure the largest automatic replies at normal priority with queued notifications, isolated saves and pauses through 250 ms. |
| [B18](../research/b18/README.md) | Measure independent versioned line updates, full copies and eager read preparation after 250 ms at normal priority. |
| [B19](../research/b19/README.md) | Measure p99 after idle with unrestricted scheduling, event-driven bursts and a separate complete result copy. |
| [B20](../research/b20/README.md) | Correlate Windows scheduling, directory notifications and cached file reads with service requests. Test interruptible prefetch. |
| [B21](../research/b21/README.md) | Sample kernel stacks, overlap vector copies with automatic searches and account for discarded writes. |
| [B22](../research/b22/README.md) | Embed through Rust, static C, DLL and PowerShell. Compare setup, uncached scans, answer reuse and fresh CLI timings. Prototype persistent signatures. |
| [B23](../research/b23/README.md) | Add one-shot ignore rules, globs, case folding, binary handling and result formatting. Compare outputs and measure the cost. |
| [B24](../research/b24/README.md) | Compare parallel ignore-aware traversal strategies. |
| [B25](../research/b25/README.md) | Accelerate folded literals and matching-line counts. |
| [B26](../research/b26/README.md) | Expose live path search to embedded hosts. |
| [B27](../research/b27/README.md) | Compile the PowerShell cmdlet and check fresh reads after edits. |
| [B28](../research/b28/README.md) | Compare PGO with a conventional release and recheck the SDK. |
| [B29](../research/b29/README.md) | Validate a saved mapped snapshot and reconcile live sources by exact content. |
| [B30](../research/b30/README.md) | Build an in-memory line index and test changing queries. |
| [B31](../research/b31/README.md) | Compile plain alternatives directly and measure delivery through a snapshot session. |
| [B32](../research/b32/README.md) | Persist line occurrences, measure validated reopen and handle notified edits in a live overlay. |
| Next | Measure the remaining variance in post-idle file reads and client copies. Bound the cost of structural changes, validate a compacted generation and measure steady CPU cost alongside latency. |
| Later | Compare adaptive staging across all nine workloads and measure cache residency and placement across repeated runs. Test longer idle periods and exclusive-writer compatibility. Test dense literals on other machines and measure index break-even on interactive traces. |

B2 adds scan for byte primitives and CPU selection, engine for query planning and verification, and cli for the command. Keep the measurement lab opt-in. Test changes against both B0 patterns and additional inputs with common prefixes, low and high match rates, and varying line lengths before changing the default verifier. Track file and resident results separately. Evaluate syntax and persistent indexing as separate comparisons.

## B24 · Parallel rule discovery

Compare serial, queued and work-stealing walks on the same executable. Keep explicit controls and choose a default from worker budget and filter settings. See the [decision](../decisions/0024-walk.md) and [measurements](../research/b24/README.md).

## B25 · Case folding and short counts

Use two folded SIMD probes, conservative Unicode fallback and a line counter that carries one bit between blocks. Keep repeated and absent inputs in the [comparison](../research/b25/README.md).

## B26 · Search a path from a running application

Use the CLI's new traversal, binary and case handling from Rust, a C static library or DLL, and PowerShell without an open snapshot. Check startup removal with the filesystem work inside the timer. See [design](../decisions/0026-disk.md) and [results](../research/b26/README.md).

## B27 · Compile the fresh PowerShell command

Measure parameter binding, first-use costs and steady-state counts with equal-size edits across three input sizes. Keep the [raw evidence](../research/b27/README.md) separate from session benchmarks.

## B28 · Profile-guided compilation

Train an instrumented binary on an independent corpus, confirm full output behavior and compare both builds with the same third-party packages across four passes. Recheck the retained SDK separately. See the [decision](../decisions/0028-profile.md) and [evidence](../research/b28/README.md).

## B29 · Persistent archives

Validate a mapped generation, benchmark transposed trigram rows and compare exact source reconciliation with snapshot queries. Keep archive creation opt-in. See the [report](../research/b29/README.md).

## B30 · Changing patterns

Index the lines containing each ASCII identifier. Verify substring semantics and ordered full output against a separate byte search. Measure both fixed expressions and 1,024 distinct new patterns per tree. See the [report](../research/b30/README.md).

## B31 · Query construction and session delivery

Measure the cost of compiling two literal alternatives, rerun the same distinct queries and compare ordinary Windows pipes with direct calls. Check fresh CLI launches against the B28 control. See the [report](../research/b31/README.md).

## B32 · Saved occurrence tables and watched edits

**Wrapped up with the latency target open.** The catalog can reopen persisted postings and refresh its live overlay from filesystem events. The [adaptive copy experiment](../research/b32/recency/README.md#rebuilt-confirmation) remains opt-in. The rebuilt service passed 8/9 warm and 3/9 parked workloads. Keep streaming writes as the default. The study notes below record the sequence of experiments.

Open validated arrays directly, reconcile edits made offline and consume filesystem events on demand. Measure reconstruction, uncached lookup and explicitly tracked results separately. See the [decision](../decisions/0032-postings.md) and [report](../research/b32/README.md).

The [B32 dispatch comparison](../research/b32/dispatch/README.md) follows notifications through the caller's complete private copy using one Windows clock. Keep the post-close timer alongside the time from the start of the save.

Use the [parked watcher experiments](../research/b32/wake/README.md) to separate notification timing from the cost of loading the changed file. Match counts and lengths alone cannot establish freshness on same-size edits.

The [changed-line study](../research/b32/lines/README.md) compares SIMD mismatch detection and read notifications. Continue testing the complete private reply after real saves, both during bursts and after parking.

The [read preparation trials](../research/b32/prepare/README.md) show the cost of introducing another synchronous operation in the watcher. Compare the [optional movable copy](../research/b32/window/README.md) against ordinary vectors using both clocks. Keep testing the parked service at normal priority without processor selection. A warm aggregate does not establish the post-idle objective.

The [early read experiment](../research/b32/early/README.md) rejected blocking file work in the wake callback. Preserve the early notification benefit while avoiding synchronous I/O before the request. Check both clocks and keep the automatic directory watcher as a fallback.

The [read signal comparison](../research/b32/notify/README.md#profiling-the-save-and-reply-together) reduced post-close dispatch time. Keep the option explicit for compatible writers. Evaluate read and comparison together, preserve both file checks, and keep the service interruptible during prefetch. Record both clocks in future release comparisons. Require full answer bytes, same-size edits and all nine per-workload distributions.

The [release driver now measures both clocks](../research/b32/clocks/README.md). Keep these paired measurements for future changes and distinguish any work moved into the save. The parked service target starts at file close and includes the client's entire owned result. A separate save-through-reply claim requires evidence about the writer as well.

The [separate worker](../research/b32/reader/README.md) rarely completed its shadow read in time. Keep the normal live read on the request thread. Evaluate the cheaper archive metadata preparation against a matched control using release timings, with particular attention to Blood and the warm path.

The [matched-client comparison](../research/b32/rank/README.md) removed repeated name searches but left most slow replies in place. The [regular release archive test](../research/b32/reader/README.md#regular-release) reduced post-idle misses and regressed in bursts. Test preparation only after a real signal break with the position cache in place. Check all three trees and both clocks. The two separate comparisons do not establish the result of combining the changes.

The [parked probe comparison](../research/b32/gate/README.md) passed 1/9 post-idle p99s and 9/9 p95s. Keep it opt-in. Next, timestamp when the client publishes a request, when the listener observes it and when the handler begins. Separate late notifications from stalls on an already active listener. Measure the disconnect timer before changing its interval. Keep the complete private copy and both clocks in regular release comparisons.

The [handoff study](../research/b32/handoff/README.md) found no disconnect checks extending past close. Next, align per-request intervals with same-run scheduling and interrupt activity. Validate any client-side savings with a fixed host. Avoid duplicate watchers, which raised p99 even at first delivery. All processors must remain eligible.

The [request reuse study](../research/b32/frame/README.md) cut pre-submission time with a fixed host and left 38 misses in 2,160 parked edits with rebuilt programs. The parked p99 target remains open. Test against the longer rebuilt release baseline and retain the strict threshold, including equality as a miss.

[Recognizing duplicate writes](../research/b32/duplicate/README.md) reduced watcher drain time. The full parked release still missed on 28 of 2,160 requests across all three query sizes. Prioritize measuring time off the CPU during live reads and publication through client application. Keep the full answer, first-reply validation and both clocks in the next paired run.

[Thread cycle and switch counters](../research/b32/cycles/README.md) place the largest file group in 21 of 58 parked misses across two diagnostic passes. Keep the current client wait budget. Compare preparation of the destination and archived input for large reads with the current cache hints, then measure any surviving candidate with both clocks in a paired release test. Keep automatic notifications and full live verification. A simultaneous kernel trace would still be needed to attribute processor-specific interruptions.

The [write hint trial](../research/b32/intent/README.md) did not shorten large transfers. Separate the cost of preparing the two buffers from the kernel copy. Test the impact of skipping scratch prefetch and changing the order of source prefetch. Require a measurable improvement in the target phase before a longer paired release run.

The [buffer experiment](../research/b32/buffers/README.md) confirmed that prefetching both inputs helps large edits. Forward and reverse differ on the warm path. The [wake-only test](../research/b32/wakerev/README.md) retained all nine warm passes but missed five parked workloads and raised all three parked resize p99s. Keep forward order. Next, isolate speculative client writes from final assembly with one fixed host. Compare the current streaming stores with cached writes and measure how many staged bytes survive a shift. Retain a tiny reply control, a complete fresh copy on every call and both clocks.

The [client store trials](../research/b32/stores/README.md) found a consistent warm median gain for the largest answer, but cached staging increased its parked misses. The [recency study](../research/b32/recency/README.md) tested intermediate pauses, changing queries and output reuse against a fixed host, then repeated the measurement with both programs rebuilt.
