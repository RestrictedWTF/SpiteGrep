# B16 · Automatic watcher p95 and editor p99

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · High performance · Rust 1.100.1 · x86-64-v3

**All nine workload combinations passed both targets in both orders.** The automatic watcher reached **66.1–95.6 µs p95** across the combined runs. The editor service reached **52.4–78.5 µs p99**. Both include the entire copy into caller-owned memory after a short pause.

The watcher result requires the opt-in `--eager --boost` configuration with a compatible writer. The default watcher took 103.1–133.8 µs p95. For lowest total time including the save, `--retain` alone won every watcher comparison on this machine.

[Raw observations](edits.csv) · [Per-cell and per-pass results](cells.csv) · [By query](queries.csv) · [Program hashes](programs.csv) · [Method](../../tools/lab/b16.md) · [Decision](../../decisions/0016-segments.md) · [Reproduction](../../tools/lab/README.md#b16)

## First request after a pause

All numbers below are µs from file close through the full copy into the client's reusable vector. The first five columns are watcher p95. The last two are editor p99. Each cell includes 720 first requests, evenly divided between two run orders. B15 uses its original server binary, event connection and vector copy. B16 uses two logical slices and a streaming copy for large slices.

| Tree | Edit | B15 p95 | Strict | Retain | Eager | Boosted | B15 editor p99 | B16 editor p99 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| CPython 725 | Hot | 126.0 | 108.0 | 85.4 | 87.6 | 81.3 | 81.0 | 60.8 |
| CPython 725 | Mixed | 136.0 | 123.9 | 102.0 | 100.4 | 93.6 | 84.7 | 65.6 |
| CPython 725 | Resize | 134.3 | 126.9 | 103.6 | 104.1 | 95.6 | 93.3 | 73.4 |
| CPython 3,196 | Hot | 138.5 | 112.5 | 88.5 | 86.0 | 81.4 | 104.0 | 66.9 |
| CPython 3,196 | Mixed | 141.2 | 126.6 | 102.3 | 99.5 | 91.3 | 84.3 | 70.8 |
| CPython 3,196 | Resize | 137.8 | 133.8 | 108.7 | 105.2 | 91.8 | 100.1 | 78.5 |
| Blood 6,228 | Hot | 131.2 | 103.1 | 75.8 | 76.5 | 66.1 | 82.5 | 52.4 |
| Blood 6,228 | Mixed | 139.0 | 121.2 | 101.1 | 89.9 | 82.7 | 88.2 | 72.7 |
| Blood 6,228 | Resize | 137.2 | 123.0 | 102.3 | 95.8 | 85.8 | 90.0 | 77.6 |

The watcher receives only `auto<TAB>lines<TAB>pattern`. Windows supplies the change notifications. There is no path hint, content delta, explicit refresh or settling delay. Strict reopens affected files and excludes writers during each read. Retain keeps up to eight shared handles. Eager also starts draining notifications and prefetching old source bytes on directory events while parked. Boosted adds above-normal thread priority on that listener. All four paths still read and compare the entire notified file for the automatic query. The editor is a separate service where the host already knows the edits. Its timer includes encoding them, IPC, application, search, publication and ownership.

## Check each order and the largest replies

Forward and reverse refer to seeds 1601 and 1602. The first pair measures boosted watcher p95. The second pair measures editor p99. Changed restricts watcher p95 to rows whose requested answer differs from its pre-edit value. The last pair restricts both modes to the largest query, with 240 observations per cell and 359,620–508,312 output bytes.

| Tree | Edit | Watch forward | Watch reverse | Editor forward | Editor reverse | Changed | Large watch | Large editor |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| CPython 725 | Hot | 85.2 | 76.2 | 58.1 | 68.0 | 81.3 | 93.2 | 75.0 |
| CPython 725 | Mixed | 93.8 | 93.1 | 64.3 | 66.3 | 99.0 | 108.4 | 74.0 |
| CPython 725 | Resize | 94.5 | 96.0 | 70.8 | 73.6 | 102.7 | 105.5 | 87.5 |
| CPython 3,196 | Hot | 80.5 | 81.4 | 72.2 | 60.1 | 81.4 | 88.0 | 72.2 |
| CPython 3,196 | Mixed | 89.2 | 92.2 | 75.5 | 68.8 | 97.5 | 103.9 | 83.3 |
| CPython 3,196 | Resize | 94.0 | 90.9 | 87.6 | 72.6 | 98.6 | 103.0 | 97.0 |
| Blood 6,228 | Hot | 60.1 | 71.1 | 57.5 | 48.3 | 66.1 | 75.4 | 57.9 |
| Blood 6,228 | Mixed | 79.8 | 83.8 | 72.6 | 76.1 | 89.5 | 92.5 | 78.2 |
| Blood 6,228 | Resize | 79.7 | 88.6 | 77.6 | 79.7 | 93.6 | 96.7 | 81.2 |

All 18 individual watcher p95s and all 18 editor p99s passed. In the combined cells, 6,373 of 6,480 watcher calls and 6,476 of 6,480 editor calls finished below 100 µs. Their maxima were 171.0 and 456.0 µs respectively. Watcher p99 reached 115.5 µs.

**The query mix matters.** On the largest query alone, the watcher missed in four CPython cases, reaching 108.4 µs p95. The editor cleared all nine even on that query, topping out at 97.0 µs p99. Restricting the watcher to edits that changed the requested answer also exposes a miss on the CPython subset resize case at 102.7 µs. Each hot case edits one fixed file. Mixed rotates among four files, and resize adds or removes trailing LFs as well.

## What happened to the save

Both processes run on logical CPU 14 with one service worker. A directory notification can wake the listener before the writer returns. On a shared CPU that can extend the save. The first four columns measure write-only p95. The last four measure p95 from starting the write until ownership, computed from the sum on each individual row.

| Tree | Edit | B15 write | Retain | Eager | Boosted | B15 total | Retain | Eager | Boosted |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| CPython 725 | Hot | 210.4 | 176.0 | 190.4 | 201.0 | 325.6 | 247.8 | 255.3 | 261.6 |
| CPython 725 | Mixed | 205.3 | 183.6 | 190.4 | 218.4 | 331.0 | 278.0 | 279.2 | 288.0 |
| CPython 725 | Resize | 202.2 | 184.4 | 189.9 | 223.0 | 327.2 | 281.2 | 282.9 | 298.1 |
| CPython 3,196 | Hot | 223.5 | 166.7 | 184.6 | 201.7 | 353.2 | 248.3 | 249.7 | 270.0 |
| CPython 3,196 | Mixed | 210.5 | 179.2 | 203.5 | 228.7 | 340.5 | 273.8 | 278.1 | 303.0 |
| CPython 3,196 | Resize | 200.4 | 187.8 | 207.1 | 227.7 | 327.8 | 285.9 | 291.9 | 309.4 |
| Blood 6,228 | Hot | 205.0 | 174.1 | 195.9 | 205.7 | 319.8 | 241.9 | 250.1 | 257.1 |
| Blood 6,228 | Mixed | 209.6 | 192.8 | 223.3 | 238.2 | 328.5 | 280.1 | 293.4 | 306.1 |
| Blood 6,228 | Resize | 213.4 | 183.3 | 215.2 | 230.4 | 333.3 | 273.6 | 280.3 | 302.0 |

Retained reads alone reached 241.9–285.9 µs p95 including the save. The boosted watcher reached 257.1–309.4 µs. Both improved on the matched B15 watcher, which took 319.8–353.2 µs. Relative to retain alone, the boosted watcher traded slower writes for a better post-close tail. Its scheduling policy belongs in an explicit option.

## Cost and scope

[Complete transaction phase means](ownership.csv) · [Readiness and repeats](service.csv) · [Readiness phases](phases.csv)

For each separately instrumented arm take the 36 slowest full transactions per cell. Across those 324 selected watcher requests, the mean of the final copy was 24.8 µs. Reading took 19.5 µs, committing the snapshot and comparing blocks took 10.1 µs, and scanning took 5.9 µs. Mean total was 97.6 µs. The editor's corresponding copy averaged 25.7 µs and its total averaged 65.3 µs. Selection uses the slowest 5% in each cell. These are diagnostic means. The headline percentiles use uninstrumented executables.

Each run requested a 2 ms pause before a real save. The measured median was 2.7012 ms. Both processes use event waits with no continuous polling. The server advertised its wait state before all 58,320 measured writes. All first responses, full copies, repeats, 1,944 warmups and 486 final checks matched the [fixture oracle](../b10/fixtures.csv). The launcher checked both logical slices as well as the assembled vector. The restoring digest checks passed.

These are warm, single-client results after a short idle period. Exclude process launch, initial inventory, query warmup, validation and terminal rendering. No affinity or power-plan change is installed. Retained file handles can block an exclusive open and do not exclude concurrent writers. Query after closing the save. Keep the ordinary watcher if the application needs exclusive access. See the [watcher policies](../../crates/cli/src/command.md#b16-watcher-options) and [Rust client](../../crates/ipc/src/lib.md#segmented-replies).
