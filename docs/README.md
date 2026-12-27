# Documentation

- [Architecture decision](decisions/0001-lab.md)
- [Research sequence](planning/roadmap.md)
- [Processor selection](tools/lab/host.md)
- [B0 reference runs](tools/lab/baseline.md)
- [Native build](tools/lab/build.md)
- [Kernel contracts](tools/lab/src/kernels.md)
- [Driver and differential tests](tools/lab/src/main.md)
- [Scalar control](tools/lab/native/scalar.md)
- [ISPC](tools/lab/native/bytes.md)
- [Highway](tools/lab/native/highway.md)
- [Measurement launcher](tools/lab/measure.md)
- [Disassembly export](tools/lab/assembly.md)
- [Statistics](tools/lab/summary.md)
- [Reproduction guide](tools/lab/README.md)
- [Run manifest](research/i7-14650hx/manifest.md)
- [B0 and B1 results](research/i7-14650hx/README.md)

## B2

- [Search decision](decisions/0002-search.md)
- [Pair classifier](crates/scan/src/lib.md) and [mask tests](crates/scan/tests/masks.md)
- [Native build](crates/scan/build.md), [ISPC](crates/scan/native/lanes.md) and [Highway](crates/scan/native/pairs.md)
- [Query plans](crates/engine/src/plan.md), [line search](crates/engine/src/lib.md) and [parity tests](crates/engine/tests/parity.md)
- [Command](crates/cli/src/main.md) and [process tests](crates/cli/tests/process.md)
- [Resident driver](crates/engine/examples/measure.md), [launcher](tools/lab/b2.md) and [analysis](tools/lab/compare.md)
- [B2 results and raw samples](research/b2/README.md)

## B3

- [Input and parallelism decision](decisions/0003-input.md)
- [Windows file and directory input](crates/cli/src/input.md)
- [B2 process attribution](tools/lab/phases.md)
- [Pinned source fixtures](tools/lab/trees.md)
- [Process suite](tools/lab/b3.md) and [statistics](tools/lab/results.md)
- [B3 results, controls and samples](research/b3/README.md)

## B4

- [Adaptive search decision](decisions/0004-adaptive.md) and [SIMD implementation](crates/scan/src/probe.md)
- [Candidate and resident measurements](crates/engine/examples/probes.md)
- [Windows input controls](crates/cli/examples/io.md), [entry timestamps](crates/cli/examples/entry.md) and [small control](crates/cli/examples/tiny.md)
- [Windows launcher](tools/lab/windows.md), [process comparisons](tools/lab/b4.md) and [analysis](tools/lab/b4stats.md)
- [B4 results, samples and controls](research/b4/README.md)

## B5

- [Directory scheduling decision](decisions/0005-directory.md) and [implementation](crates/cli/src/input.md)
- [ETW controller](tools/lab/capture.md), [launcher](tools/lab/trace_run.md), [clock alignment](tools/lab/native/clock.md) and [analysis](tools/lab/etw.md)
- [Four-worker suite](tools/lab/b5.md) and [statistics](tools/lab/b5stats.md)
- [B5 results, timing controls and ETW aggregates](research/b5/README.md)

## B6

- [Session decision](decisions/0006-sessions.md), [protocol](crates/cli/src/session.md) and [integration tests](crates/cli/tests/session.md)
- [Rust launcher](tools/bench/src/main.md), [search suite](tools/bench/src/search.md) and [entry markers](crates/cli/examples/entry.md)
- [Fixtures and launcher control](tools/lab/b6.md) and [analysis](tools/lab/b6stats.md)
- [B6 results, crossover and startup controls](research/b6/README.md)

## B7

- [Tree session decision](decisions/0007-trees.md), [workers](crates/cli/src/tree.md), [protocol](crates/cli/src/session.md) and [tests](crates/cli/tests/session.md)
- [Mapping phases](crates/cli/examples/touch.md), [launcher tail controls](tools/bench/src/tail.md), [ETW capture and analysis](tools/lab/tail.md)
- [Fixture checks](tools/lab/b7.md), [tree launcher](tools/bench/src/tree.md), [statistics](tools/lab/b7stats.md) and [results](research/b7/README.md)

## B8

- [Refresh and service decision](decisions/0008-refresh.md), [worker scheduling and counts](crates/cli/src/tree.md), [session commands](crates/cli/src/session.md) and [local IPC](crates/ipc/src/lib.md)
- [CLI](crates/cli/src/main.md), [session tests](crates/cli/tests/session.md) and [independent clients](crates/cli/tests/service.md)
- [Edit fixtures](tools/lab/b8.md), [Rust benchmark](tools/bench/src/edit.md), [statistics](tools/lab/b8stats.md) and [results](research/b8/README.md)

## B9

- [Watch and cache decision](decisions/0009-watch.md), [notifications](crates/cli/src/watch.md), [result reuse](crates/cli/src/results.md) and [tree updates](crates/cli/src/tree.md)
- [CLI](crates/cli/src/main.md), [session](crates/cli/src/session.md), [pipe client](crates/ipc/src/lib.md) and [service tests](crates/cli/tests/service.md)
- [Fixtures](tools/lab/b9.md), [native launcher](tools/bench/src/watch.md), [statistics](tools/lab/b9stats.md) and [measurements](research/b9/README.md)

## B10

- [Shared output decision](decisions/0010-delivery.md), [transport](crates/ipc/src/lib.md), [mapped replies](crates/ipc/src/shared.md) and [dirty ranges](crates/cli/src/results.md)
- [Batch updates](crates/cli/src/tree.md), [client commands](crates/cli/src/main.md), [sessions](crates/cli/src/session.md) and [service tests](crates/cli/tests/service.md)
- [Edit fixtures](tools/lab/b10.md), [delivery benchmark](tools/bench/src/delivery.md), [statistics](tools/lab/b10stats.md) and [measurements](research/b10/README.md)

## B11

- [Automatic workers and filtering](decisions/0011-parallelism.md), [input](crates/cli/src/input.md), [ranges](crates/cli/src/tree.md) and [results](crates/cli/src/results.md)
- [SIMD probes](crates/scan/src/trigram.md), [signatures](crates/engine/src/index.md), [plans](crates/engine/src/plan.md) and [parity](crates/engine/tests/parity.md)
- [Fresh commands](tools/lab/b11.md), [service launcher](tools/bench/src/delivery.md), [resize audit](tools/lab/b11cuts.md), [analysis](tools/lab/b11stats.md) and [measurements](research/b11/README.md)

## B12

- [Decision](decisions/0012-phases.md), [service phases](crates/cli/src/phase.md), [watch](crates/cli/src/watch.md) and [tree](crates/cli/src/tree.md)
- [Numbered input](crates/cli/src/input.md), [queries](crates/engine/src/lib.md), [process tests](crates/cli/tests/process.md) and [parity](crates/engine/tests/parity.md)
- [CLI comparison](tools/lab/b12.md), [service runs](tools/lab/b12service.md), [delivery](tools/bench/src/delivery.md), [statistics](tools/lab/b12stats.md) and [results](research/b12/README.md)

- [Local Rust caller](crates/cli/examples/local.md), [replay](tools/lab/b12local.md) and [literal replication](tools/lab/b12literal.md)

## B13

- [Decision](decisions/0013-mailbox.md), [library](crates/cli/src/lib.md), [API tests](crates/cli/tests/library.md), [command](crates/cli/src/command.md), [query cache](crates/cli/src/session.md) and [embedded replay](crates/cli/examples/local.md)
- [IPC](crates/ipc/src/lib.md), [mailbox](crates/ipc/src/mailbox.md), [mappings](crates/ipc/src/shared.md), [service tests](crates/cli/tests/service.md) and [launcher](tools/bench/src/delivery.md)

- [Tree storage](crates/cli/src/tree.md), [experiment](tools/lab/b13.md), [reproduction](tools/lab/README.md#b13) and [measurements](research/b13/README.md)

## B14

- [Decision](decisions/0014-parking.md), [command](crates/cli/src/command.md), [watch](crates/cli/src/watch.md), [tree](crates/cli/src/tree.md) and [service tests](crates/cli/tests/service.md)
- [Events](crates/ipc/src/event.md), [mailbox](crates/ipc/src/mailbox.md), [channels](crates/ipc/src/lib.md) and [launcher](tools/bench/src/delivery.md)
- [Experiments](tools/lab/b14.md), [CPU sampling](tools/lab/b14cpu.md), [analysis](tools/lab/b12stats.md) and [results](research/b14/README.md)
- [Adaptive event comparison](research/b14/adaptive/README.md) and [raw measurements](research/b14/adaptive/edits.csv)

## B15

- [Decision](decisions/0015-editor.md), [Rust API](crates/cli/src/lib.md), [editor](crates/cli/src/editor.md), [tree](crates/cli/src/tree.md), [blocks](crates/cli/src/blocks.md) and [results](crates/cli/src/results.md)
- [Service command](crates/cli/src/command.md), [IPC](crates/ipc/src/lib.md), [wire format](crates/ipc/src/edit.md), [editor tests](crates/cli/tests/editor.md) and [process tests](crates/cli/tests/service.md)
- [Launcher](tools/bench/src/delivery.md), [runner](tools/lab/b14.md), [matrix](tools/lab/b15.md), [reproduction](tools/lab/README.md#b15) and [measurements](research/b15/README.md)

## B16

- [Decision](decisions/0016-segments.md), [command](crates/cli/src/command.md), [library](crates/cli/src/lib.md), [editor](crates/cli/src/editor.md), [session](crates/cli/src/session.md) and [tests](crates/cli/tests/service.md)
- [Notification handling](crates/cli/src/watch.md), [retained reads](crates/cli/src/tree.md), [block comparisons](crates/cli/src/blocks.md) and [result gaps](crates/cli/src/results.md)
- [IPC](crates/ipc/src/lib.md), [wait sets](crates/ipc/src/event.md), [mailbox](crates/ipc/src/mailbox.md) and [shared layouts](crates/ipc/src/shared.md)
- [Launcher](tools/bench/src/delivery.md), [analysis](tools/lab/b15.md), [experiment](tools/lab/b16.md), [reproduction](tools/lab/README.md#b16) and [results](research/b16/README.md)

## B17

- [Decision](decisions/0017-queue.md), [directory reads](crates/cli/src/watch.md), [tree](crates/cli/src/tree.md), [prefetch](crates/cli/src/blocks.md), [library](crates/cli/src/lib.md) and [copy path](crates/ipc/src/lib.md)
- [Launcher](tools/bench/src/delivery.md), [campaign](tools/lab/b14.md), [validator](tools/lab/b12stats.md), [matrix](tools/lab/b17.md), [reproduction](tools/lab/README.md#b17) and [measurements](research/b17/README.md)
- [Retained search API tests](crates/cli/tests/library.md) and [eager service compatibility](crates/cli/src/command.md)

## B18

- [Decision](decisions/0018-lines.md), [session](crates/cli/src/session.md), [tree](crates/cli/src/tree.md), [cache](crates/cli/src/results.md) and [service tests](crates/cli/tests/service.md)
- [IPC](crates/ipc/src/lib.md), [owned line buffers](crates/ipc/src/lines.md) and [shared region](crates/ipc/src/shared.md)
- [Launcher](tools/bench/src/delivery.md), [validation](tools/lab/b12stats.md), [legacy campaign](tools/lab/b14.md), [matrix](tools/lab/b18.md), [reproduction](tools/lab/README.md#b18) and [results](research/b18/README.md)

## B19

- [Decision](decisions/0019-burst.md), [command](crates/cli/src/command.md), [session](crates/cli/src/session.md), [tree](crates/cli/src/tree.md), [watch](crates/cli/src/watch.md) and [tests](crates/cli/tests/service.md)
- [Channel](crates/ipc/src/lib.md), [events](crates/ipc/src/event.md), [mailbox](crates/ipc/src/mailbox.md) and [copy preparation](crates/ipc/src/lines.md)
- [Placement](tools/bench/src/main.md), [timers](tools/bench/src/delivery.md), [matrix](tools/lab/b19.md), [chart](tools/lab/b19plot.md), [reproduction](tools/lab/README.md#b19) and [results](research/b19/README.md)

## B20

- [Decision](decisions/0020-wake.md), [command](crates/cli/src/command.md), [session](crates/cli/src/session.md), [tree](crates/cli/src/tree.md) and [tests](crates/cli/tests/service.md)
- [Listener](crates/ipc/src/lib.md), [mailbox](crates/ipc/src/mailbox.md), [shared runner](tools/lab/b19.md) and [matched campaign](tools/lab/b20.md)
- [ETW capture](tools/lab/b20capture.md), [trace join](tools/lab/b20trace.md), [plot](tools/lab/b20plot.md), [reproduction](tools/lab/README.md#b20) and [measurements](research/b20/README.md)

## B21

- [Decision](decisions/0021-stage.md), [tree](crates/cli/src/tree.md), [staged copies](crates/ipc/src/lines.md), [IPC](crates/ipc/src/lib.md) and [service tests](crates/cli/tests/service.md)
- [Capture](tools/lab/b21capture.md), [sampled stacks](tools/lab/b21stacks.md), [launcher](tools/bench/src/delivery.md), [shared runner](tools/lab/b19.md) and [campaign](tools/lab/b21.md)
- [Chart](tools/lab/b21plot.md), [reproduction](tools/lab/README.md#b21) and [results](research/b21/README.md)

## B22

- [Decision](decisions/0022-embed.md), [ABI](crates/native/include/spitegrep.md), [adapter](crates/native/src/lib.md), [Rust host](crates/native/examples/host.md) and [native usage](../crates/native/README.md)
- [PowerShell](tools/pwsh/SpiteGrep.md), [binding](tools/pwsh/Session.md), [package](tools/pwsh/build.md), [smoke test](tools/pwsh/test.md) and [examples](../tools/pwsh/README.md)
- [Build](tools/lab/b22build.md), [three host drivers](tools/lab/b22.md), [process controls](tools/lab/b22check.md), [archive](tools/archive/src/main.md), [reproduction](tools/lab/README.md#b22) and [results](research/b22/README.md)


## B23

- [Decision](decisions/0023-selection.md), [command](crates/cli/src/command.md), [options](crates/cli/src/flags.md), [filters](crates/cli/src/paths.md), [dispatch](crates/cli/src/input.md), [native output](crates/cli/src/plain.md) and [rich output](crates/cli/src/output.md)
- [Rust API](crates/cli/src/lib.md), [integration checks](crates/cli/tests/everyday.md), [process controls](crates/cli/tests/process.md), [differential testing](tools/lab/b23diff.md), [timing](tools/lab/b23.md), [commands](tools/lab/README.md#b23) and [report](research/b23/README.md)

## B24

- [Decision](decisions/0024-walk.md), [directory dispatch](crates/cli/src/input.md#b24--directory-dispatch), [selection](crates/cli/src/paths.md), [tests](crates/cli/tests/everyday.md), [runner](tools/lab/b24.md), [commands](tools/lab/README.md#b24) and [results](research/b24/README.md)

## B25

- [Decision](decisions/0025-count.md), [counter](crates/scan/src/brief.md), [probe plan](crates/scan/src/fold.md), [Unicode guard](crates/engine/src/case.md), [engine](crates/engine/src/lib.md#b25), [tests](crates/engine/tests/fold.md), [driver](crates/engine/examples/fold.md), [commands](tools/lab/README.md#b25) and [results](research/b25/README.md)

- [B25 summary calculations](tools/lab/b25.md)

## B26

- [Decision](decisions/0026-disk.md), [Rust disk API](crates/cli/src/disk.md), [C ABI](crates/native/include/spitegrep.md#b26), [implementation](crates/native/src/lib.md#b26), [binding](tools/pwsh/Session.md#b26), [module](tools/pwsh/SpiteGrep.md#b26) and [module checks](tools/pwsh/test.md#b26)
- [Rust example](crates/native/examples/path.md), [C, PowerShell and Python drivers](tools/lab/b26.md), [build](tools/lab/b26build.md), [commands](tools/lab/README.md#b26) and [report](research/b26/README.md)

## B27

- [Decision](decisions/0027-cmdlet.md), [compiled command](tools/pwsh/Session.md#b27), [module](tools/pwsh/SpiteGrep.md#b27), [drivers](tools/lab/b27.md), [commands](tools/lab/README.md#b27) and [results](research/b27/README.md)

## B28

- [Decision](decisions/0028-profile.md), [build](tools/lab/b28build.md), [training](tools/lab/b28train.md), [validation](tools/lab/b28.md), [host checks](tools/lab/b28host.md), [commands](tools/lab/README.md#b28) and [measurements](research/b28/README.md)

## B29

- [Decision](decisions/0029-catalog.md), [required literals](crates/engine/src/index.md#b29), [archive](tools/catalog/src/lib.md), [commands](tools/catalog/src/main.md), [tests](tools/catalog/tests/answers.md), [measurements](tools/catalog/examples/measure.md), [summaries](tools/lab/b29.md), [reproduction](tools/lab/README.md#b29) and [results](research/b29/README.md)

## B30

- [Decision](decisions/0030-words.md), [exact literals](crates/engine/src/index.md#b30), [identifier index](tools/catalog/src/words.md), [tests](tools/catalog/tests/answers.md), [trials](tools/catalog/examples/terms.md), [analysis](tools/lab/b30.md), [commands](tools/lab/README.md#b30) and [results](research/b30/README.md)

## B31

- [Decision](decisions/0031-pairs.md), [planner](crates/engine/src/plan.md#b31), [matcher](crates/engine/src/lib.md#b31), [parity](crates/engine/tests/parity.md#b31), [protocol](tools/catalog/src/main.md#b31), [host tests](tools/catalog/tests/answers.md#b31), [driver](tools/lab/b31.md), [commands](tools/lab/README.md#b31) and [results](research/b31/README.md)

- [Packaging](tools/lab/b31sdk.md), [fresh comparison](tools/lab/b31fresh.md), [paired runner](tools/lab/b28.md#b31), [retained comparison](tools/lab/b28host.md#b31), [host paths](tools/lab/b22.md#b31) and [process accounting](tools/lab/b22check.md#b31)

## B32

- [Decision](decisions/0032-postings.md), [commands](../tools/catalog/README.md#save-the-occurrence-index), [shared watcher](crates/watch/src/lib.md), [mailbox](crates/ipc/src/mailbox.md#b32), [format](tools/catalog/src/postings.md), [lookup](tools/catalog/src/words.md#b32), [live view](tools/catalog/src/live.md), [changed lines](tools/catalog/src/patch.md), [tracked results](tools/catalog/src/tracked.md) and [tests](tools/catalog/tests/answers.md#b32)
- [Reopen comparison](tools/catalog/examples/reopen.md), [edit replay](tools/catalog/examples/edits.md), [analysis](tools/lab/b32.md), [interactive results](tools/lab/b32view.md), [commands to reproduce](tools/lab/README.md#b32) and [results](research/b32/README.md)

### B32 independent service timing

- [Shared clock](tools/catalog/src/timeline.md), [host](tools/catalog/src/live.md), [caller](tools/catalog/examples/edits.md) and [trace analysis](tools/lab/b32trace.md)

- [Dispatch results](research/b32/dispatch/README.md), [polling decision](decisions/0032-postings.md#watcher-polling), [mailbox](crates/ipc/src/mailbox.md#polling-the-watcher), [catalog changes](tools/catalog/src/live.md#preparing-a-read) and [reproduction](tools/lab/README.md#b32-dispatch)

### B32 parked watcher experiments

- [Results and discarded alternatives](research/b32/wake/README.md), [CPU grouping](tools/lab/b32cores.md), [interactive timelines](tools/lab/b32wake.md), [commands](tools/lab/README.md#b32-parked-watchers) and [fixed-size edit checks](tools/catalog/tests/answers.md#b32)

### B32 changed lines

- [Archmage common prefix](crates/scan/src/prefix.md), [line boundaries](tools/catalog/src/patch.md) and [decision](decisions/0032-postings.md#finding-changed-lines)
- [Replay](tools/catalog/examples/ranges.md), [analysis](tools/lab/b32ranges.md), [phase sensitivity](tools/lab/b32cores.md#phase-sensitivity), [reproduction](tools/lab/README.md#b32-changed-lines) and [results](research/b32/lines/README.md)

### B32 cached reads

- [Read preparation trials](research/b32/prepare/README.md), [collector](tools/lab/b32prepare.md), [viewer](tools/lab/b32wake.md) and [commands](tools/lab/README.md#b32-preparing-a-read)

### B32 owned copies

- [Client API](crates/ipc/src/lines.md#owned-replies-with-a-movable-start), [decision](decisions/0032-postings.md#choosing-where-a-private-answer-begins), [driver](tools/lab/b32window.md), [commands](tools/lab/README.md#b32-owned-results) and [timings](research/b32/window/README.md)

### B32 early reads

- [Guarded early reads](research/b32/early/README.md), [analyzer](tools/lab/b32early.md), [trace validation](tools/lab/b32trace.md) and [commands](tools/lab/README.md#b32-early-file-reads)

### B32 read signals

- [Windows read signals](crates/watch/src/signal.md), [catalog option](tools/catalog/src/live.md#optional-read-signals), [decision](decisions/0032-postings.md#optional-read-signals), [measurements](research/b32/notify/README.md), [collector](tools/lab/b32notify.md) and [commands](tools/lab/README.md#b32-read-signals)
- [Reader positions](tools/catalog/src/live.md#reader-positions), [matched client trials](research/b32/rank/README.md), [collector](tools/lab/b32pair.md) and [commands](tools/lab/README.md#b32-paired-hosts)
- [Preparing the archive on wake](research/b32/gate/README.md), [paired runner](tools/lab/b32gate.md) and [commands](tools/lab/README.md#b32-parked-preparation)
- [Request handoff](research/b32/handoff/README.md), [IPC clocks](crates/ipc/src/timing.md), [analysis](tools/lab/b32handoff.md) and [commands](tools/lab/README.md#b32-request-timing)
- [Processor counters](tools/lab/b32cpu.md), [DPC analysis](tools/lab/b32dpc.md), [two independent hosts](tools/lab/b32duet.md) and [race commands](tools/lab/README.md#b32-independent-hosts)
- [Recent output buffers](research/b32/recency/README.md), [pause and query transitions](tools/lab/b32recency.md) and [commands](tools/lab/README.md#b32-recent-output-buffers)
- [Speculative and final stores](research/b32/stores/README.md), [copy policy rotation](tools/lab/b32stores.md) and [commands](tools/lab/README.md#b32-speculative-and-final-stores)
- [Page order on wake](research/b32/wakerev/README.md), [deadline analysis](tools/lab/b32deadline.md) and [commands](tools/lab/README.md#b32-page-order-on-wake)
- [Source and scratch prefetch](research/b32/buffers/README.md), [rotation schedule](tools/lab/b32buffers.md) and [commands](tools/lab/README.md#b32-source-and-scratch-prefetch)
- [Write prefetch experiment](research/b32/intent/README.md), [paired measurements](tools/lab/b32intent.md) and [commands](tools/lab/README.md#b32-write-prefetch)
- [Thread cycles and client observation](research/b32/cycles/README.md), [analysis](tools/lab/b32cycles.md) and [commands](tools/lab/README.md#b32-client-observation-and-thread-cycles)
- [Repeated watcher names](research/b32/duplicate/README.md), [path comparison](crates/watch/src/lib.md#repeated-writes) and [commands](tools/lab/README.md#b32-duplicate-notifications)
- [Client request storage](research/b32/frame/README.md), [phase runner](tools/lab/b32frame.md) and [commands](tools/lab/README.md#b32-requests-before-submission)
- [Independent reader and archive preparation](research/b32/reader/README.md), [analysis](tools/lab/b32reader.md) and [commands](tools/lab/README.md#b32-file-read-experiments)
- [Release measurements from both sides of the save](research/b32/clocks/README.md), [report generator](tools/lab/b32view.md) and [reproduction](tools/lab/README.md#b32-release-clocks)
