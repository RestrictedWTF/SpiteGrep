# B18 · Independent line results after 250 ms idle

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · High performance · Rust 1.100.1 · x86-64-v3

**The paged client met the 100 µs p95 target in all nine workloads at normal priority after 250 ms idle.** Its [all-query confirmation](#paged-confirmation) reached **49.8–66.3 µs p95** across the mix and **46.7–66.3 µs p95** for the largest replies. The client owns all bytes in ordered pages. Copying those pages into another vector missed the target in two mixes.

**The independent service delivered the complete contiguous answer in 49.3–71.7 µs p95.** It passed **9/9** tree and edit combinations across the three-query mix. Restricting the sample to the largest replies gave **53.4–111.4 µs p95** and **8/9** passes.

A client asking for a second, freshly copied vector reached **75.8–101.3 µs p95** across the mix and **87.6–137.1 µs** on the largest query. That stricter test passed **8/9** and **3/9** respectively.

[Raw samples](edits.csv) · [Per-cell distributions](cells.csv) · [Build hashes](programs.csv) · [Protocol and API](../../crates/ipc/src/lines.md) · [Decision](../../decisions/0018-lines.md) · [Method](../../tools/lab/b18.md) · [Reproduction](../../tools/lab/README.md#b18)

## One private answer per pattern

The client and service ran as separate processes on logical CPU 14. The server used one worker, normal priority and `--eager --cache-lines`. Both sides use event waits. The client slept for 250 ms **before every measured save** in the flat arm. Observed median pause was 250.610 ms. The first automatic query follows immediately after closing the file. No editor hints, changed paths, explicit refresh or post-close delay. No repeat request between edits.

At the first timestamp the matching lines already reside in one contiguous, caller-owned buffer. That buffer remains valid through later searches and disconnection. The service sends replacement blocks to update an existing answer. It sends all matching blocks on a miss or stale revision. The second timestamp follows a full copy of every byte to a separate reusable vector. Verification checks both representations against an independent oracle. All timings exclude terminal rendering and verification.

Each row below contains 96 first responses across two orders, with 32 per query. All times are µs. The final column ranks actual save plus private update per row. Eager work can extend a write because the listener runs on the same logical processor.

| Tree | Edit | Median | p95 | p99 | + full copy p95 | Save p95 | Save + private p95 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CPython 725 | Hot | 48.2 | 64.2 | 103.0 | 92.2 | 294.1 | 348.2 |
| CPython 725 | Mixed | 47.9 | 71.7 | 114.3 | 92.2 | 320.5 | 379.9 |
| CPython 725 | Resize | 50.1 | 69.2 | 106.6 | 95.7 | 313.8 | 375.9 |
| CPython 3,196 | Hot | 47.5 | 57.9 | 88.4 | 85.9 | 300.6 | 352.2 |
| CPython 3,196 | Mixed | 47.2 | 66.3 | 103.6 | 95.5 | 307.8 | 372.8 |
| CPython 3,196 | Resize | 47.5 | 68.7 | 113.3 | 101.3 | 303.3 | 371.8 |
| Blood 6,228 | Hot | 43.4 | 49.3 | 80.6 | 75.8 | 288.9 | 337.9 |
| Blood 6,228 | Mixed | 43.7 | 58.5 | 75.9 | 80.1 | 321.6 | 372.9 |
| Blood 6,228 | Resize | 45.2 | 61.3 | 68.7 | 86.6 | 321.1 | 381.4 |

Of 864 private answers, **858 finished under 100 µs**. Five misses occurred on the first measured save and one on the second. The additional copy brought the miss count to 21. Among edits that changed the requested answer, private p95 ranged from 49.3 to 84.2 µs.

## Largest replies

Query zero uses `PyErr_SetString|PyErr_Format` on CPython and `BirWire|BirBlock` on Blood. Responses contain 359,620 to 508,312 bytes. The flat update payload had a median of 310 bytes and p95 of 1,405 bytes. Its total was 150,298 bytes for 130,073,942 logical result bytes, or **0.116%**. This counts replacement data and record headers. It excludes control traffic. Every notified file still undergoes a full reread and exact block comparison.

Compare p95 in µs after 250 ms before each **large** query. B17 and B18 full use ordinary segmented IPC plus a fresh full copy. Both use normal-priority eager notification handling. B17 here differs from the retained-only arm of the [B17 idle sweep](../b17/README.md). Flat and pages both own the result. The last two columns include copying the complete update result again. B17, B18 full and pages use 2 ms for the intervening smaller queries. Flat uses 250 ms throughout.

| Tree | Edit | B17 full | B18 full | Flat | Pages | Flat + copy | Pages + copy |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CPython 725 | Hot | 110.8 | 103.1 | 86.4 | 82.0 | 121.3 | 121.0 |
| CPython 725 | Mixed | 153.7 | 131.6 | 91.3 | 79.2 | 113.9 | 120.9 |
| CPython 725 | Resize | 142.7 | 142.1 | 98.4 | 81.8 | 129.0 | 117.5 |
| CPython 3,196 | Hot | 106.1 | 108.2 | 78.9 | 84.5 | 113.1 | 122.7 |
| CPython 3,196 | Mixed | 150.7 | 141.2 | 95.8 | 92.0 | 127.6 | 140.1 |
| CPython 3,196 | Resize | 127.7 | 130.4 | 111.4 | 92.4 | 137.1 | 137.4 |
| Blood 6,228 | Hot | 79.2 | 96.2 | 53.4 | 53.0 | 87.6 | 83.0 |
| Blood 6,228 | Mixed | 116.6 | 93.7 | 68.0 | 60.8 | 93.5 | 87.9 |
| Blood 6,228 | Resize | 119.3 | 98.0 | 67.4 | 66.0 | 89.8 | 100.7 |

The isolated copy step took 27.6–55.5 µs p95 with B17 and 10.6–37.8 µs with B18. Corresponding save p95 ranges were 277.5–336.0 and 289.1–379.4 µs. The eager listener prefetches reusable read storage and, for segmented full replies, bounded shared result slots when Windows signals a change. The service still checks notifications on request. Include the save when evaluating this tradeoff.

## Order sensitivity

The 2 ms column is the short flat comparison. All other columns use flat with a 250 ms pause. Times are µs p95. Seeds 1801 and 1802 reverse the complete job order. The single-order large-query columns have sixteen observations each, so their p95 is the maximum. Combined large-query p95 is the second slowest among 32. No sample was removed.

| Tree | Edit | 2 ms mix | 250 ms forward | 250 ms reverse | Large forward | Large reverse | Large combined |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CPython 725 | Hot | 73.4 | 61.0 | 69.6 | 93.1 | 86.4 | 86.4 |
| CPython 725 | Mixed | 85.1 | 75.7 | 64.9 | 91.3 | 114.3 | 91.3 |
| CPython 725 | Resize | 76.0 | 66.9 | 69.2 | 106.6 | 98.4 | 98.4 |
| CPython 3,196 | Hot | 75.9 | 56.1 | 61.8 | 88.4 | 78.9 | 78.9 |
| CPython 3,196 | Mixed | 81.7 | 66.1 | 66.3 | 103.6 | 95.8 | 95.8 |
| CPython 3,196 | Resize | 96.4 | 68.7 | 64.5 | 111.4 | 113.3 | 111.4 |
| Blood 6,228 | Hot | 66.6 | 50.6 | 48.9 | 53.4 | 80.6 | 53.4 |
| Blood 6,228 | Mixed | 89.3 | 60.6 | 56.8 | 75.9 | 58.5 | 68.0 |
| Blood 6,228 | Resize | 75.9 | 67.1 | 61.1 | 68.7 | 61.3 | 67.4 |

| Private answer | Forward | Reverse | Combined | With fresh copy | Save + private p95 |
|---|---|---|---|---|---|
| 2 ms mix | 9/9, 66.6–89.3 | 9/9, 63.8–96.4 | 9/9, 66.6–96.4 | 3/9, 84.9–113.9 | 243.6–297.4 |
| 250 ms mix | 9/9, 50.6–75.7 | 9/9, 48.9–69.6 | 9/9, 49.3–71.7 | 8/9, 75.8–101.3 | 337.9–381.4 |
| 250 ms large | 6/9, 53.4–111.4 | 7/9, 58.5–114.3 | 8/9, 53.4–111.4 | 3/9, 87.6–137.1 | 327.9–397.5 |
| 250 ms large pages | 9/9, 56.3–92.4 | 6/9, 53.0–108.5 | 9/9, 53.0–92.4 | 2/9, 83.0–140.1 | 330.3–382.3 |

Counts give cells under 100 µs at p95 and ranges give minimum and maximum cell p95 in µs. Each 96-sample cell's nearest-rank p99 is its maximum.

## Paged confirmation

[Raw confirmations](check/edits.csv) · [Per-cell distributions](check/cells.csv) · [Executable hashes](check/programs.csv)

Two new seeds used the paged API with 250 ms before **every** measured edit. These 648 requests are separate from the primary matrix. All 648 saves began with the service advertising its wait state. The observed median pause was 250.619 ms. The answers, 216 warmups and 54 final checks passed count and byte verification. The fixtures matched after restoration.

Both orders passed all nine three-query mixes. Seed 1803 reached 51.5–66.3 µs p95 and seed 1804 reached 46.7–68.7 µs. For the largest replies alone, the first order passed eight cases and the second passed all nine. The only request reaching 100 µs was a 103.1 µs Blood hot edit. The combined large-query p95 is the second slowest of 24 samples per cell, so this is evidence for the percentile target on this machine, with limited precision at the tail.

| Tree | Edit | Mix p95 | Large p95 | Mix + copy p95 | Large + copy p95 | Save + private p95 |
|---|---|---:|---:|---:|---:|---:|
| CPython 725 | Hot | 52.1 | 52.4 | 88.2 | 107.5 | 338.5 |
| CPython 725 | Mixed | 61.2 | 61.2 | 98.3 | 99.7 | 357.8 |
| CPython 725 | Resize | 66.3 | 66.3 | 101.1 | 103.9 | 378.6 |
| CPython 3,196 | Hot | 51.2 | 49.2 | 93.5 | 93.8 | 333.7 |
| CPython 3,196 | Mixed | 60.5 | 64.2 | 99.2 | 108.1 | 381.8 |
| CPython 3,196 | Resize | 62.4 | 63.2 | 102.8 | 107.0 | 376.1 |
| Blood 6,228 | Hot | 49.8 | 46.7 | 76.3 | 78.4 | 329.7 |
| Blood 6,228 | Mixed | 59.8 | 61.4 | 86.6 | 89.1 | 369.2 |
| Blood 6,228 | Resize | 60.4 | 63.3 | 86.5 | 90.4 | 369.0 |

All times are µs. The per-cell mix has 72 observations, split evenly by query. The second copy passed seven of nine mixes and five of nine large-query subsets. Use `Lines::default()` for ordered slices. Use `Lines::contiguous()` when the client needs a single private slice after each update. Keep a separate buffer per active query.

## Wake diagnostics

The separate [250 ms trace](wake/edits.csv) repeats CPython 3,196 resize with both seeds. Compare the first measured save after warmup with the medians of the following 47 saves. All times are µs. The return interval includes client validation and application of block records. The phase medians should not be added. The first row per seed is a single observation.

| Seed | Sample | N | Dispatch | Watch | Read | Compare + commit | Scan | Return + apply | Private | With copy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1801 | First | 1 | 16.9 | 19.7 | 18.4 | 12.9 | 4.3 | 24.6 | 107.9 | 134.4 |
| 1801 | Later | 47 | 7.1 | 0.4 | 10.5 | 7.3 | 7.2 | 5.3 | 50.7 | 66.4 |
| 1802 | First | 1 | 17.6 | 21.8 | 29.8 | 19.1 | 7.2 | 8.2 | 116.3 | 154.0 |
| 1802 | Later | 47 | 7.0 | 0.4 | 7.2 | 6.7 | 6.8 | 5.1 | 47.5 | 63.4 |

[Phase medians](wake/wake.csv) · [25 ms diagnostic groups](phases.csv)

The two slowest large responses in the flat CPython 3,196 resize case came from different files. The first edit in seed 1801 rewrote 132,850 bytes before the optional resize. Seed 1802 rewrote 241,068 bytes before resize. Both were the first measured saves after the short warmups. The trace puts an extra 19–21 µs of notification handling on those requests relative to the subsequent median. The same delay before later saves did not consistently reproduce the spike.

These traces start at close and cannot see early work during the save. The server's 250 ms [pipe liveness timeout](../../crates/ipc/src/event.md) coincides with the requested pause. The data cannot isolate a power-state transition, scheduling policy or timeout as the sole cause of any slow wake.

## Scope and correctness

The main run validated 5,184 measured first replies, 1,296 warmups and 324 final checks. The service advertised its wait state before 5,184 measured saves, including 864 of 864 flat saves. Fixture digests matched before and after the experiment. The [legacy summaries](service.csv) group by arm and can mix delays and readiness definitions. The [cell table](cells.csv) keeps delays and endpoints explicit.

These are resident single-client searches on cached trees with compiled patterns. They exclude startup, inventory and the first full result per pattern. Retained handles can interfere with exclusive writers. Close the save before querying. This experiment does not establish cross-core latency, uncached performance or a guarantee for arbitrary queries.
