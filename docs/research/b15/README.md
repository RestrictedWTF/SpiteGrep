# B15 · First full answer after a pause

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · High performance · Rust 1.100.1 · x86-64-v3

**The editor service cleared 100 µs p95 in all nine cases in each run order.** The automatic filesystem watcher cleared zero. Both use independent client and server processes. The editor sends the path and actual edits along with the search, so the service can skip notifications and disk reads. Both processes share logical CPU 14 with a single server worker for the primary comparison.

[Methods](../../tools/lab/b15.md) · [Reproduce](../../tools/lab/README.md#b15) · [Decision](../../decisions/0015-editor.md) · [Program hashes](programs.csv) · [All observations](edits.csv) · [Each pass and combination](cells.csv) · [Query sizes](queries.csv)

## File close through full client copy

All entries are nearest-rank p95 in µs. Each cell uses 720 measured first requests, 360 per seed. Keep the edit schedule and connection mode fixed across columns. The B14 column reruns the final B14 executable with the same single-CPU placement and parked transport. Four uses the B15 editor protocol with an unrestricted client and four workers on logical CPUs 8, 10, 12 and 14.

| Source tree | Edit | B14 watched | B15 watched | Editor | Timed diff | Four |
|---|---|---:|---:|---:|---:|---:|
| CPython 725 | Hot | 142.8 | 130.7 | **66.1** | 80.2 | 164.6 |
| CPython 725 | Mixed | 160.9 | 154.2 | **81.4** | 97.5 | 178.6 |
| CPython 725 | Resize | 149.0 | 140.9 | **78.8** | 87.8 | 148.8 |
| CPython 3,196 | Hot | 130.1 | 121.8 | **67.9** | 75.6 | 153.1 |
| CPython 3,196 | Mixed | 162.3 | 150.6 | **75.7** | 88.9 | 173.8 |
| CPython 3,196 | Resize | 159.7 | 150.3 | **87.3** | 89.0 | 174.7 |
| Blood 6,228 | Hot | 137.6 | 128.0 | **72.0** | 79.6 | 152.4 |
| Blood 6,228 | Mixed | 162.7 | 144.1 | **82.4** | 94.1 | 141.2 |
| Blood 6,228 | Resize | 168.3 | 153.4 | **84.9** | 97.4 | 154.6 |

Hot edits toggle one file. Mixed rotates among four files, one per request. Resize also adds or removes one to four trailing LFs. Each workload cycles three warm queries. The [B10 fixtures](../b10/fixtures.csv) fix the expected bytes and matching-line counts for each file state.

Every mode sleeps for a requested 2 ms before writing the actual file. Recorded median pause was 2.6941 ms. The server advertised its wait state before all 45,360 measured writes. `park-v1` uses event waits with no spin interval. This is a short idle test. It does not establish performance after seconds of inactivity.

- **Watched** sends only a query. The service detects changes, reads the files, compares blocks, updates cached results and publishes a complete answer. B15 improves on B14 by 6.7–18.6 µs across the nine combined cells.
- **Editor** models a host that already holds the changes. The launcher prepares both directions of each file delta before the run. It times selecting and encoding the batch, IPC, revision checks, mutation, search, publication, reply and full copy. The service trusts the host to supply every edit. It never rereads those files.
- **Timed diff** moves change detection inside the timer. It compares old and new resident input buffers, then uses the same protocol. All nine combined cells cleared 100 µs. Two of 18 individual runs missed, Blood resize at 100.7 µs in pass one and CPython 725 mixed at 101.7 µs in pass two.
- **Four** missed in every cell. This comparison changes both placement and worker count. It cannot isolate the effect of either one. The product sets no affinity automatically.

## Editor checks

These µs values describe the same editor run. The first two columns show full-copy p95 in the two orders. The next two restrict the sample to changed result bytes and to the largest query respectively. The final two show the full-copy p99 and p95 with the file write included. The last column adds durations per request before taking the percentile.

| Tree | Edit | Forward | Reverse | Changed | Largest | p99 | With write |
|---|---|---:|---:|---:|---:|---:|---:|
| CPython 725 | Hot | 58.2 | 72.9 | 66.1 | 75.5 | 79.2 | 256.7 |
| CPython 725 | Mixed | 81.4 | 80.1 | 89.0 | 91.3 | 92.6 | 276.7 |
| CPython 725 | Resize | 76.1 | 80.8 | 84.7 | 89.7 | 92.9 | 266.2 |
| CPython 3,196 | Hot | 67.1 | 67.9 | 67.9 | 75.3 | 80.7 | 256.4 |
| CPython 3,196 | Mixed | 68.8 | 80.9 | 83.7 | 91.5 | 100.9 | 273.2 |
| CPython 3,196 | Resize | 90.6 | 83.0 | 92.6 | 96.6 | 102.3 | 287.7 |
| Blood 6,228 | Hot | 71.5 | 72.7 | 72.0 | 80.1 | 82.5 | 243.1 |
| Blood 6,228 | Mixed | 77.9 | 85.2 | 86.7 | 90.3 | 93.0 | 266.8 |
| Blood 6,228 | Resize | 87.1 | 81.6 | 91.7 | 95.3 | 101.2 | 264.7 |

In all, 6,443 of 6,480 editor requests finished below 100 µs. Of those 6,480 requests, 4,320 changed the requested output. Query zero returned 359,620–508,312 bytes and contributed 240 samples per cell. Three p99 values exceeded 100 µs. The worst request took 11.419 ms and returned only 800 bytes. The first 11.418 ms elapsed before the mapped result was ready. The samples cannot identify the precise cause of this outlier.

## Where the tail went

[Full-copy phase means](ownership.csv) · [Mapped readiness and repeats](service.csv) · [Readiness phases](phases.csv)

Use the separate instrumented builds. Select the slowest 36 full transactions in each cell and average the 324 selected requests per mode. The columns are means in µs from the same requests, rounded independently.

| Mode | Send | Watch | Resolve | Parent through verify | Commit | Lookup | Scan | Patch | Publish | Return and receive | Copy | Total |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Watched | 13.0 | 15.7 | 5.0 | 47.6 | 16.6 | 1.4 | 5.8 | 13.5 | 12.4 | 7.5 | 28.0 | 166.6 |
| Editor | 10.6 | 0 | 4.3 | 0 | 1.7 | 0.5 | 7.3 | 17.5 | 15.0 | 5.9 | 30.7 | 93.6 |

Sending includes encoding and scheduling through handler entry. Editor resolution includes parsing and query lookup. The watched commit includes comparing old and new blocks. On the watched tail the read alone averaged 22.4 µs, almost four times the scan. In the editor tail the largest remaining costs were copying, patching and publishing. The two slow subsets need not contain the same jobs.

## Validation and limits

Two reversed passes used seeds 1501 and 1502. The launcher checked the mapped slice, the complete copy into a reusable client vector and the repeat against independent expected bytes and counts. All 45,360 measured requests, 1,512 warmups, their repeats and 378 final checks passed. Tree digests matched before and after. Every profiled interval through receipt reconciled with the client timer. Reported primary latencies exclude the pause, write, setup, validation and display. There is no fresh CLI launch or cold query compilation in these numbers. For a disk-only caller use the watched column. For an editor that owns every change use the [library or service](../../crates/cli/src/editor.md).
