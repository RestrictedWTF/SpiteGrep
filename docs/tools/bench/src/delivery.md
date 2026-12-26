# Full-line delivery benchmark

[Source](../../../../tools/bench/src/delivery.rs) · [Fixture preparation](../../lab/b10.md) · [Analysis](../../lab/b10stats.md)

`launch 8,10,12,14 ROUNDS SEED delivery EXE TREE ARM CASE` starts one four-worker service. Choose `python`, `cpython` or `blood`. Select `b9` for the preserved server, `pipe` for the current server with a new connection per query, `stream` for one persistent framed channel or `shared` for the mapped channel. The `page` arm uses a preserved server with page-rounded slots. All arms run the same resident client code and use `--cache-lines`. Use multiples of twelve rounds.

Preload the original and edited files, query strings and every expected answer. Start the named service and wait for readiness. Time channel setup separately. Toggle one or two files in a disposable tree. The `hot` case uses the original B9 file, `mixed` rotates files and `resize` also adds 1–4 trailing LF bytes on edited versions. The `batch` case writes two files per query. Shuffle balanced twelve-request blocks. For `churn` and `wide` use a fixed shuffled cycle of twelve queries, rotating the file assignments by one position per block. Only `wide` increases the server's query limit to sixteen.

Start the response timer after the last close. Send `auto<TAB>lines<TAB>pattern` with no file hint or settling delay. The mapped endpoint requires a successful generation and bounds check. Then copy the entire slice into a reusable client vector and take a second timestamp. Framed replies already arrive in client-owned storage. The resident launcher compares every byte and total outside these intervals, requires the requested transport and repeats the query. Recheck every pattern at the final state. Drop the channel before service shutdown. Restore original bytes on ordinary return including query errors. Keep generated inputs private and idle.

B11 adds `cold` to rotate twelve distinct patterns against eight slots without writes. `indexed` enables document signatures and `trigram` requests the three-byte strategy. Both use shared delivery. Set `SPITE_REPORT_LOAD` to emit launch-to-ready nanoseconds on stderr separately from connection setup. See the [B11 runner](../../lab/b11stats.md).

With `SPITE_PHASES` set, append close-time QPC ticks and frequency to each observation. The reader retains the original B10 schema otherwise. The [service runner](../../lab/b12service.md) joins these fields to a separate instrumented server trace.

B13 adds `mailbox` and `idle`. Both use an independent service and a persistent mailbox connection. The idle variant sleeps for a requested 2 ms before each write so the server can park. The timer still begins after the file close. Check the mapped reply and a complete owned copy against the oracle, then repeat the request immediately.

B14 adds `park`, `idle-park` and `idle-shared`. Idle runs request a 2 ms pause before each edit. Set `SPITE_OBSERVE_PARK` to record the elapsed pause interval and the server's protocol sleep indication just before the write. The write and pause are excluded from both latency endpoints. No client delay, retry or manual refresh occurs after close.

`adaptive` and `idle-adaptive` select the same adaptive channel. The latter adds the pause before the write. Neither option changes the query, output ownership or validation.

## B15

`idle-editor` and `idle-diff` use the parked transport with a separate editor server. Both still sleep and write the fixture. The former prepares both directions of each edit in advance. The latter computes the batch inside the timer from the two resident source buffers. Compare 1 KiB chunks, retain the first-to-last differing span within each changed chunk and append a length adjustment at EOF. Both time serialization, expected revision, server update and search, delivery and copying. Cold queries and simultaneous multi-document writes are outside these modes.

Use the initial revision zero for the first warmup and advance once per compound request. Repeats query the same snapshot without edits. Compare both the mapped bytes and owned bytes against the precomputed reference after the timestamps. The unassisted modes continue to send the query alone.

## B16

Use `idle-split-disk` for ordinary disk refresh, `idle-split-retain` for shared handles, `idle-split-eager` to add early event processing and `idle-split` to run the eager service thread at above-normal priority. All four send only the automatic lines query. `idle-split-editor` uses the B15 edit batch and serialization timing. The baseline modes keep their original client vector copy.

The segmented modes record readiness once both slices are available and ownership after `Parts::copy_into`. Then compare the slices independently at their actual split point, the match count and the complete owned vector against the reference. Process placement, sleep, real writes, request ordering, repeat checks and restoration are unchanged.

## B17 repeated and isolated saves

`idle-local` constructs a retained Rust `Searcher` inside the launcher. It runs the same edit and query sequence as `idle-split-retain`. Both endpoints use one reusable vector, compare the entire output to the oracle after stopping the clock and check final state. The local readiness timestamp equals ownership because the API returns the completed vector. The service also checks both logical slices.

`SPITE_NO_REPEAT` suppresses the immediate second query and records zero for its absent timer. `SPITE_REARM` requires this option and a local searcher. It times a single refill after output verification and before sleeping, without consulting the next edit. `SPITE_IDLE_SWEEP` varies the delay before measured query zero by twelve-row block. The other queries, warmups and regular runs use the original 2 ms request. [Schedule and interpretation](../../lab/b17.md).

## B18 independent service

`idle-split-flat` and `idle-split-pages` start a separate normal-priority eager server. The launcher keeps one private `ipc::Lines` per requested pattern, selected by pattern text after file close. It times `Channel::update_lines` through the complete client-owned answer as `ready_ns`. `owned_ns` includes a second linear copy into an independent reusable vector. Record `payload_bytes` before any repeat. Verify the count, length, all slices, the single-slice accessor in flat mode and the final vector against the independent oracle after stopping the clocks.

`SPITE_LARGE_IDLE_MS` sets the measured query-zero pause. `SPITE_IDLE_ALL` extends it to all three measured queries. Keep twelve short warmups. B18 requests no repeats. A single-answer trace has one phase record per first response plus three final checks. [Analysis](../../lab/b18.md).

## B19 independent scheduling

The `free` placement accepts `idle-split-pages`, `idle-split-flat` and `idle-split-burst`. The new mode negotiates `Channel::burst` on a separate eager service. The paged benchmark calls `update_for_copy`, whose cache preparation runs only on burst connections. Both arms still call `copy_into` after recording readiness. The strict timer includes the entire copy. Both answers and counts are checked before recording each sample.

The unrestricted CSV adds the inherited process mask, the launcher's CPU just before the write and its CPU after verification. Different identifiers show at least one placement change during that wider interval. The samples cannot locate it within the transaction, identify the service CPU or prove that equal identifiers mean uninterrupted execution.

## B21 · Overlapping vector writes

`SPITE_OVERLAP=1` selects `stage_copy` on the burst arm. Pass an empty reusable vector by value to each request. Record readiness after applying the packet, sample the CPU, finish the independent vector, record ownership and sample the CPU again. CPU sampling before completion is charged to the full timer. These endpoints cannot reveal migrations within the overlap interval. The earlier ordered path remains selectable without the variable.

The additional columns are `staged`, `retained`, `cpu_ready` and `cpu_owned`. The two byte counters describe only work after this edit. The vector always gets every byte afresh. A byte that moves can be written twice. The two timers both start at the same close tick. Their difference measures remaining completion work. For the overlapped path it excludes vector writes made while waiting. Verify the count, length, every private slice and all vector bytes before accepting the row.

`SPITE_OVERLAP=adaptive` uses one `Lines::adaptive()` per pattern on the burst arm. A fixed-overlap control sets the variable to `overlap`. Leaving it unset runs the ordered client. See the [crossover schedule](../../lab/b21.md).
