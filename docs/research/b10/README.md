# B10 · Full-line searches below 100 µs

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · four workers on logical CPUs 8, 10, 12 and 14

**A resident client could read the complete result in 79.75 µs at the median after editing one hot file. Rotating between four files took 92.55 µs.** The 100 µs target holds at the median for both workloads. Their p95s reached 181.0 and 189.9 µs. Copying the shared bytes into a reusable client vector brought the respective medians to 87.4 and 100.6 µs.

[Raw observations](samples.csv) · [Distributions](summary.csv) · [Fixture receipts](fixtures.csv) · [Program identities](programs.csv) · [Reproduction](../../tools/lab/README.md#b10) · [Architecture](../../decisions/0010-delivery.md)

## What the timer covers

Start immediately after the last file close. Send an automatic full-line query with no path hint, preliminary refresh, settling delay or retry on a wrong result. The timer includes draining filesystem events, refreshing documents, updating results and making all bytes available to the client. For a shared reply, stop after checking the mapped range and published generation. Then time through copying the entire slice into a client vector. The pipe arms already have a client-owned buffer at receipt.

The launcher compares the complete bytes and match total to an independent Python oracle outside the timed interval. It verifies the mapped copy too. Every edit is followed by an identical validated repeat. An application retaining a result across another query must copy it. Printing through the CLI and rendering in an editor are outside these timings.

## Main results

Shared responses across three trees, two orders and 12 excluded warmups per invocation. Times in µs. The last column adds actual writes to the ready interval within each sample.

| Workload | n | Ready median | p95 | p99 | Below 100 | Copied median | Repeat median | Write through ready median |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| One file, three patterns | 2,160 | 79.75 | 181.0 | 283.4 | 74.0% | 87.4 | 11.6 | 178.4 |
| Four files, one edit at a time | 2,160 | 92.55 | 189.9 | 301.7 | 60.1% | 100.6 | 11.7 | 193.9 |
| Same rotation with size changes | 2,160 | 102.70 | 214.9 | 321.9 | 46.1% | 110.05 | 12.1 | 205.0 |
| Two edits before each query | 576 | 153.25 | 277.0 | 398.2 | 1.2% | 160.65 | 12.8 | 336.75 |
| Twelve patterns, eight slots | 576 | 1,823.20 | 7,560.9 | 10,111.9 | 0% | 1,838.45 | 21.9 | 1,992.35 |
| Twelve patterns, sixteen slots | 576 | 107.05 | 261.7 | 452.8 | 41.3% | 113.1 | 12.1 | 212.85 |

Every hot-file edit changed the requested answer. For the four-file rotation, half of the 2,160 edits changed the selected pattern's output. Those 1,080 requests alone took **97.5 µs** at the median, 195.0 µs at p95 and 109.8 µs through copying. Only 587 of them finished below 100 µs. The two seeds gave hot medians of 82.85 and 76.75 µs and mixed medians of 92.80 and 92.25 µs. The slowest shared hot and mixed samples were 584.5 and 828.7 µs.

## Where the gain came from

Median first response in µs, using the same Rust launcher and matched edit and query order. Each cell pools separate service runs. The B9 arm uses its preserved executable. The persistent framed arm holds the pipe open like the shared arm.

| Workload | B9 fresh pipe | B10 fresh pipe | Persistent framed | Shared view | Shared plus copy |
|---|---:|---:|---:|---:|---:|
| One file | 131.75 | 123.00 | 111.80 | 79.75 | 87.40 |
| Rotating files | 133.70 | 131.75 | 120.80 | 92.55 | 100.60 |
| Two-file batch | 11,290.30 | 185.55 | — | 153.25 | 160.65 |

The [tree coordinator](../../crates/cli/src/tree.md) stages multiple known edits together. This avoids a whole-tree inventory on each pair of writes. B9 took 24.86 ms for the Blood batch. B10 with shared delivery took 163.35 µs. Most of the batch improvement is already visible with the fresh pipe.

The persistent pipe took 57.05 µs to negotiate at the median. Shared setup took 128.5 µs. These are one-time costs after server readiness. Each live channel occupies the only service connection. The [shared arena](../../crates/ipc/src/shared.md) holds complete answers. When a slot is still valid, the server publishes the changed interval and leaves unchanged bytes in place. The largest hot CPython query delivered about 508 KB in 82.05 µs at the median, or 98.0 µs through a copy.

## Trees and query pressure

Shared ready medians in µs. The original [B9 source selections](../b9/README.md) and their tree digests are unchanged. Directory prefix lengths differ by one byte in B10. Both CPython fixtures use the same four edit paths. Files range from 8,041 to 241,068 bytes on CPython and 8,626 to 225,977 on Blood.

| Tree | Files | Hot | Mixed | Resize | Batch | Twelve / 8 | Twelve / 16 |
|---|---:|---:|---:|---:|---:|---:|---:|
| CPython subset | 725 | 79.65 | 92.15 | 91.55 | 140.85 | 947.15 | 95.45 |
| CPython expanded | 3,196 | 76.00 | 91.15 | 104.35 | 159.30 | 1,823.20 | 106.05 |
| Blood sources | 6,228 | 85.10 | 95.70 | 111.90 | 163.35 | 6,865.70 | 119.20 |

The twelve-pattern loop deliberately exceeds the default eight-entry query LRU. The first request after each edit then misses, while the immediate repeat can hit. At sixteen entries the same patterns stay resident once warm. The twelve initial searches per wide invocation still cost 2.61 ms at the median across all trees. Only 96 of the 576 measured wide requests changed answer text. Their median was 121.55 µs. The other queries still have to check dirty documents. One Blood pattern returns zero hits.

At the original file versions, page-rounded slots for all twelve Blood answers required 4,202,496 bytes, 8,192 beyond the 4 MiB arena. Smaller slots with a growth allowance fit all sixteen source states in at most 4,180,736 bytes. Matched page and compact controls measured 140.2 and 119.2 µs on Blood. Expanded CPython went from 93.25 to 106.05 µs. The pooled medians were close at 107.70 and 107.05 µs. Keep compact packing for capacity. The runs do not establish a uniform timing gain.

## Validation and limits

All **22,896 measured edit sequences**, 1,080 warmups, their repeat requests and the end-of-run pattern checks passed. Restored input digests matched. The [driver](../../tools/bench/src/delivery.md) and [analysis](../../tools/lab/b10stats.md) verify schedules, version masks, payloads and timing order. The [fixtures](../../tools/lab/b10.md) cover four files and all sixteen edit states per tree. The resize case adds or removes one to four trailing LFs to trigger repartitioning without changing selected line content beyond the base edit.

These are warm, local source-tree searches with a single resident client. The tests exclude client startup, initial inventory, display and concurrent writers. New patterns, changing tree membership, heavy notification loss and result sets beyond cache capacity can require broad work. Above 4 MiB a reply falls back to framed transfer. Overflow and reconnects have correctness tests. They are outside the timing matrix.
