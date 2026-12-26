# B6 · Persistent search and Windows startup

26 December 2026 · Core i7-14650HX · Windows 10 Pro 19045 · High performance · CPU 8

**Reusing the mapping paid off at query three** on the 50 MB fixture. Counting six alternating patterns took 55.00 ms from launch with one mapping and 72.18 ms in a streaming session. For a single search, streaming still wins. A separate controlled experiment measured **1.54 ms before Rust main** attributable to allowing a local desktop customization DLL to load.

[Reproduction](../../tools/lab/README.md#b6) · [Protocol](../../crates/cli/src/session.md) · [Decision](../../decisions/0006-sessions.md) · [Binary hashes](programs.csv) · [Statistical method](../../tools/lab/b6stats.md)

## When to reuse a mapping

Each pair starts two fresh B6 sessions in random order. Each session runs six alternating counts on the same file, with the starting pattern reversed every round. Elapsed time begins before process creation and stops when the parent receives the indicated response. It includes the handshake, first access to the file, pattern compilation and prior requests. Process shutdown comes later.

| Counts completed | Stream ms | Reuse ms | Paired savings ms (95% interval) |
|---:|---:|---:|---:|
| 1 | 16.96 | 26.32 | −9.38 (−9.97 to −8.80) |
| 2 | 27.47 | 31.67 | −4.01 (−4.35 to −3.75) |
| 3 | 39.31 | 38.83 | 1.44 (0.91 to 1.77) |
| 4 | 50.02 | 43.29 | 6.65 (6.46 to 7.05) |
| 5 | 61.56 | 50.54 | 12.17 (11.65 to 12.50) |
| 6 | 72.18 | 55.00 | 17.32 (16.86 to 17.65) |

[80 paired rounds](series.csv) after five warmups · [Results by starting query](crossover.csv). Columns show medians. Calculate savings within each round before taking the median, so the difference between columns can differ from paired savings. At three counts, the paired gain was 1.99 ms starting with L and 0.48 ms starting with R. The crossover depends on the workload and machine.

## Search timings

Use the [B0 fixture](../../tools/lab/baseline.md), 500,000 LF records totaling 50,347,177 bytes. L is `ERROR|WARN` with 50,029 matches and 5,069,895 bytes of output. R is `svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}` with 28,166 matches and 2,835,982 bytes. Independent field predicates and Python regexes agree. The Rust launcher verifies exact result bytes, counts, CPU affinity, exit and stderr. No tracing was active. All search runs used the original desktop settings and a warm filesystem cache.

Each cell gives median milliseconds in [run 601](search601.csv) / [run 602](search602.csv). Each run has five warmups and 40 measured rounds. [All phases and p95](summary.csv).

### Fresh processes

Time from immediately before spawn through output collection and exit. All use one worker and the same pipe destinations.

| Program | L count | L lines | R count | R lines |
|---|---:|---:|---:|---:|
| B5 streaming | 16.21 / 14.98 | 21.44 / 19.03 | 20.23 / 18.83 | 22.80 / 21.88 |
| B6 streaming | 16.25 / 15.23 | 21.27 / 19.41 | 19.98 / 19.00 | 23.07 / 21.28 |
| B6 fresh mapping | 27.57 / 26.19 | 32.19 / 30.55 | 34.10 / 31.61 | 36.80 / 33.90 |
| bgrep 0.1.9 | 17.91 / 16.15 | 22.04 / 20.79 | 71.29 / 67.44 | 72.22 / 69.02 |
| ripgrep 16 | 33.60 / 31.77 | 39.02 / 36.65 | 60.52 / 57.55 | 62.26 / 59.98 |

The B5 and B6 streaming times are close. The main improvement in B6 comes from keeping the process and file view alive between requests.

### Requests inside an open session

Both queries have already run. Measure the request through receipt of the final status, including payload transfer. Each request scans the file again. The cache stores compiled patterns only.

| Session path | L count | L lines | R count | R lines |
|---|---:|---:|---:|---:|
| Reopen and stream | 10.16 / 9.43 | 15.88 / 15.17 | 13.65 / 12.74 | 17.14 / 16.04 |
| Reload and map | 21.87 / 20.60 | 28.03 / 25.04 | 27.35 / 25.62 | 29.89 / 27.55 |
| Reuse mapping | 4.08 / 3.71 | 7.74 / 6.83 | 8.37 / 7.80 | 10.96 / 9.55 |

At launch the mapped session reported ready in 4.68 / 4.35 ms. The very first L count then took 18.90 / 17.99 ms, including compilation and touching the view. A reload drops the previous mapping and guard, reopens the file and waits for another ready response before searching. The extra time includes that entire sequence. These timings alone cannot divide the cost between Windows mapping, first touch and teardown.

## Startup with a per-process exclusion

[B5 ETW](../b5/README.md) found a desktop customization DLL on startup stacks. This time two byte-identical copies of the [instrumented command](../../crates/cli/examples/entry.md) ran `--version` on the same logical CPU. Randomize order per pair. Check the module in the child after its command-body timestamp. Run [both enabled](before.csv), [left excluded](left.csv), [right excluded](right.csv), then [both enabled again](after.csv). The original exclusion list was restored. All 840 launches, including warmups, matched the intended module state.

| Phase | Present ms | Excluded ms | Paired cost ms (95% interval) |
|---|---:|---:|---:|
| Spawn to Rust main | 4.326 | 2.829 | 1.541 (1.472 to 1.612) |
| Command body | 0.032 | 0.031 | 0.001 (0.001 to 0.002) |
| Body end to parent completion | 0.886 | 1.003 | −0.127 (−0.160 to −0.103) |
| Whole launch | 5.272 | 3.892 | 1.433 (1.346 to 1.507) |

[Phase estimates](startup.csv) pool 100 measured pairs in each exclusion direction. The whole-launch paired effects were 1.447 and 1.379 ms. In the two same-state controls, left minus right was 0.089 and 0.049 ms with both intervals spanning zero. The post-body phase includes the module check, marker output, exit and parent collection. Its opposite sign explains part of the difference between pre-main and total cost.

This measures the incremental effect of the per-app exclusion for this instrumented executable and configuration. The customization service stayed active. A session pays process startup once. Avoid applying this number to every query or subtracting it from other programs' results.

## Rust versus Python launchers

[12 randomized blocks](control.csv) · [Results](launcher.csv). Both parents used two pipes, QPC, the instrumented version command and the usual desktop configuration. Each recorded 240 measured launches. This control ran separately from the exclusion experiment.

| Parent | Median wall ms | p95 wall ms | Median after body ms |
|---|---:|---:|---:|
| Python | 4.596 | 6.042 | 0.768 |
| Rust | 4.532 | 8.425 | 0.800 |

The median paired block difference for Python minus Rust was 0.146 ms (95% interval −0.193 to 0.165). The control shows no clear median improvement, and the Rust p95 was higher. The native parent provides one timing implementation for process launches and interactive requests. The long waits seen in B5 remain a separate investigation.

## Scope

The benchmark uses one stable local file and one P-core. The measured sessions are serial and keep at most eight compiled queries. Results do not establish a crossover for directories, other patterns, active writers, cold storage or another system. The [analysis](../../tools/lab/b6stats.md) uses paired bootstrap intervals. Each experiment ran on a single host, and each exclusion direction used one contiguous block.
