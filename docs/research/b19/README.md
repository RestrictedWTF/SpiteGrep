# B19 · Independent search with unrestricted scheduling

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · High performance · Windows x64 native release · x86-64-v3

**No workload reached 100 µs p99 after 250 ms idle.** Across nine cases, private answer p99 was **134.2–177.9 µs**. Including a separate full vector copy put p99 at **134.7–230.1 µs**. The copy step itself reached **28.3–67.5 µs p99**. Both processes ran with all 24 logical processors eligible, normal priority and no explicit thread boost.

[Decision](../../decisions/0019-burst.md) · [Rust API](../../crates/ipc/src/lines.md#b19-preparing-a-second-result) · [Method](../../tools/lab/b19.md) · [Reproduction](../../tools/lab/README.md#b19) · [Build hashes](burst/programs.csv)

## After 250 ms

This is an independent service with a warm tree, three compiled patterns and a persistent client. The client made real writes to the fixtures and requested automatic search immediately after file close. The service used `--eager --cache-lines -j1`. There was no preview request, editor-supplied path or repeat between saves. All 2,160 measured saves started with the server advertising its wait state. The shortest observed pause was 250.016 ms and the median was 250.652 ms.

The timer starts at file close. Pages measures the complete answer in private memory. Full extends that same timer through a copy to another reusable vector. Copy measures the step between those timestamps. Save + pages includes the synchronous write. The launcher checked both results byte for byte and checked the count against the independent oracle outside the timer. All numbers are in µs except the two miss counts, which count observations at or above 100 µs.

| Tree | Edit | Pages p50 | Pages p95 | Pages p99 | Full p95 | Full p99 | Copy p95 | Pages misses | Full misses | Save + pages p99 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| CPython 725 | Hot | 53.8 | 115.6 | 150.6 | 128.9 | 161.3 | 21.5 | 28 | 40 | 432.6 |
| CPython 725 | Mixed | 57.3 | 130.1 | 159.0 | 148.4 | 172.8 | 40.1 | 31 | 50 | 460.8 |
| CPython 725 | Resize | 57.7 | 145.3 | 177.9 | 155.3 | 230.1 | 40.9 | 35 | 50 | 509.4 |
| CPython 3,196 | Hot | 53.2 | 118.3 | 175.8 | 129.8 | 181.3 | 41.4 | 29 | 49 | 444.9 |
| CPython 3,196 | Mixed | 56.15 | 110.3 | 152.0 | 127.0 | 174.3 | 47.1 | 23 | 42 | 537.6 |
| CPython 3,196 | Resize | 56.65 | 126.2 | 165.1 | 135.7 | 192.9 | 48.5 | 20 | 42 | 444.1 |
| Blood 6,228 | Hot | 50.4 | 107.1 | 140.4 | 118.0 | 148.9 | 14.1 | 23 | 29 | 416.1 |
| Blood 6,228 | Mixed | 52.35 | 106.7 | 134.2 | 109.9 | 134.7 | 21.8 | 14 | 22 | 436.2 |
| Blood 6,228 | Resize | 55.2 | 112.3 | 148.4 | 114.4 | 153.3 | 13.4 | 22 | 29 | 453.3 |

Each row contains 240 first requests over two orders. The empirical p99 is the third slowest observation. Each query has 80 samples in that row, making its individual p99 the maximum. The largest replies alone reached 128.1–390.3 µs p99 for pages and 148.9–422.0 µs through the copy. [All seeds and queries](burst/cells.csv) · [Raw observations](burst/edits.csv)

Pooling all nine cases gives a median of 54.3 µs to pages and 63.4 µs through the copy. Of the 353 late full answers, 225 were already late at page readiness. The other 128 crossed the threshold during the copy. Three isolated copies took at least 100 µs. Removing the entire copy would still leave every case above target.

The launcher recorded a different CPU before the save and after verification in 216 of 2,160 observations. Of those 216, 26 missed the pages target and 54 missed the full target. In the other 1,944 observations, 199 missed the pages target and 299 missed the full target. These two observations cannot identify preemption, intervening migrations or the service's CPU.

## Comparison with B18

[Matched schedules](paired.csv) · [B18 samples](base/edits.csv) · [B18 summaries](base/cells.csv) · [B18 hashes](base/programs.csv)

Use the first 60 measured saves from each order of each version, giving 120 per case and 1,080 per version. The edit masks, file sizes, pattern order, result bytes, counts and packet sizes match. The same launcher connects to the B18 executable over its existing paged protocol and to B19 over the burst protocol. Both run without affinity. B18's earlier pinned result used different scheduling and a p95 target. The runs here are sequential, so variation in host activity can affect the comparison.

![Fraction completing below each time for the nine pooled cases](delivery.svg)

B19 improved both p99 endpoints in every case. Across all 1,080 matched observations, page misses fell from **412 to 125**. Full misses fell from **511 to 190**, a 62.8% reduction. In 99 B18 and 65 B19 observations, pages were ready under 100 µs and the extra copy crossed the deadline. The copy crossing count improved in six cases, tied in one and rose by one in two cases.

Pooled full p99 fell from 279.3 to 168.0 µs. The copy step alone fell from 73.9 to 26.1 µs at p95 and from 94.6 to 57.9 µs at p99. Save-inclusive full p99 fell from 574.2 to 476.7 µs. The launcher recorded different CPU numbers at the two observation points in 455 B18 samples and 106 B19 samples. The new transport uses bounded polling, so a lower miss count comes with additional active CPU work. No process or thread was pinned.

| Tree | Edit | B18 pages p99 | B19 pages p99 | B18 full p99 | B19 full p99 | B18 copy p95 | B19 copy p95 | B18 full misses | B19 full misses |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| CPython 725 | Hot | 225.9 | 150.6 | 247.3 | 167.0 | 80.0 | 22.1 | 59 | 20 |
| CPython 725 | Mixed | 221.9 | 162.4 | 289.1 | 168.0 | 82.3 | 39.3 | 62 | 27 |
| CPython 725 | Resize | 212.2 | 163.6 | 263.4 | 169.9 | 49.3 | 18.2 | 64 | 26 |
| CPython 3,196 | Hot | 238.7 | 157.0 | 329.9 | 175.5 | 80.3 | 21.5 | 63 | 25 |
| CPython 3,196 | Mixed | 270.6 | 152.0 | 295.1 | 180.9 | 94.5 | 31.7 | 65 | 22 |
| CPython 3,196 | Resize | 214.0 | 144.3 | 286.2 | 192.9 | 90.4 | 48.5 | 63 | 25 |
| Blood 6,228 | Hot | 208.1 | 140.4 | 242.2 | 148.9 | 61.2 | 13.4 | 48 | 15 |
| Blood 6,228 | Mixed | 191.6 | 121.2 | 204.1 | 129.7 | 62.3 | 13.8 | 44 | 12 |
| Blood 6,228 | Resize | 200.6 | 150.9 | 238.3 | 160.7 | 46.3 | 20.7 | 43 | 18 |

## Where the time went

Separate profiled builds ran the same two seeds on CPython 3,196 resize after the same 250 ms delay. Each row gives means in µs. The slow group contains the six slowest responses by page readiness for that version. The intervals sum to the private answer timer before rounding. Request includes everything between file close and entry to the service handler. Receive includes publication after handler exit, IPC and local application of updated blocks. The profile cannot separate CPU scheduling delay from work inside each interval.

| Version | Group | Request | Watch through open | Stat, read, verify | Commit | Lookup, scan, patch | Publish and return | Receive | Total |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| B18 | All 120 | 19.2 | 5.5 | 26.8 | 7.7 | 9.5 | 1.1 | 16.0 | 85.8 |
| B18 | Slowest six | 64.0 | 15.6 | 61.3 | 14.2 | 9.5 | 1.0 | 24.4 | 190.0 |
| B19 | All 120 | 11.5 | 4.8 | 30.6 | 8.4 | 8.9 | 1.2 | 3.6 | 69.1 |
| B19 | Slowest six | 62.65 | 9.4 | 68.1 | 24.05 | 8.8 | 1.1 | 12.9 | 187.0 |

The slow B19 group spent 62.65 µs reaching the handler and 68.1 µs on the two metadata checks and complete file read. Of that 68.1 µs, the read itself averaged 50.5 µs. The search and patch interval remained close to 9 µs. The next diagnostic is a scheduler and file I/O trace correlated with those requests.

[B18 phases](reftrace/phases.csv) · [B18 samples](reftrace/edits.csv) · [B19 phases](trace/phases.csv) · [B19 samples](trace/edits.csv)

## Short pause control

With a requested 2 ms pause and 600 observations per case, median page latency ranged from 37.9 to 47.7 µs. Page p95 passed three cases. Page p99 ranged from 123.4 to 180.6 µs and full p99 from 142.0 to 195.7 µs. Neither endpoint passed any case at p99. The median observed delay was 2.746 ms. All 5,400 saves began with the service advertising the wait state. A shorter pause alone did not remove the long tail.

[Short control samples](short/edits.csv) · [Summary](short/cells.csv) · [Build hashes](short/programs.csv)
