# B17 · Large automatic replies at normal priority

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · High performance · Rust 1.100.1 · x86-64-v3

**The 100 µs target did not hold across all nine cases.** On the [final build](#confirmation-on-the-final-build), the embedded watcher with idle refill passed eight cases. Resizing a file in the 725-file CPython tree reached **100.6 µs p95**. The independent service passed three.

## Main campaign

**The independent watcher reached 75.4–120.7 µs p95 on the largest query and passed 2/9 cases.** The embedded Rust watcher reached **62.9–103.3 µs p95** and passed **8/9**. These figures use B16's schedule with a 2 ms pause and an immediate repeat after each first response. Both complete the full output copy at normal priority.

With no repeat, the library passed 4/9. When the host explicitly refilled the notification queue between edits, it passed 9/9. Charging that work to the response brought the count to 5/9. Longer pauses exposed additional latency.

[All observations](edits.csv) · [Results by query and order](cells.csv) · [Readiness](service.csv) · [Binary identities](programs.csv) · [Decision](../../decisions/0017-queue.md) · [Method](../../tools/lab/b17.md) · [Reproduction](../../tools/lab/README.md#b17)

## The largest query in each tree

Use the [B16](../b16/README.md) three-query rotation. The CPython pattern is `PyErr_SetString|PyErr_Format` and the Blood pattern is `BirWire|BirBlock`. These are the largest responses in this rotation, from 359,620 to 508,312 bytes. Keep the two smaller queries in the workload but exclude them from every large-query percentile. Hot edits one file repeatedly. Mixed rotates through four files. Resize also adds or removes trailing LF bytes.

Each number is the nearest-rank p95 in µs for 240 first requests after a real file close. Time includes automatic refresh, search and copying the entire answer into caller-owned memory. The caller sends only a pattern immediately after close. No editor hints, path hints, retries or priority changes are used. Both services use `--retain`, one search worker and a resident client. Both processes share logical CPU 14. The library runs in the caller on that CPU.

The first three columns repeat each query immediately after validation. The next two have one search per save. The final column also has one search per save and performs a timed `Searcher::rearm` after verification, before the next idle period.

| Tree | Edit | B16 service | B17 service | B17 library | Service single | Library single | Library rearmed |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CPython 725 | Hot | 103.8 | 83.5 | 72.0 | 91.9 | 82.1 | 70.4 |
| CPython 725 | Mixed | 113.4 | 108.3 | 96.7 | 122.0 | 101.7 | 93.7 |
| CPython 725 | Resize | 130.2 | 120.7 | 103.3 | 115.7 | 109.4 | 95.0 |
| CPython 3,196 | Hot | 105.7 | 100.7 | 76.6 | 103.5 | 104.1 | 79.7 |
| CPython 3,196 | Mixed | 113.9 | 108.2 | 92.3 | 125.0 | 103.0 | 97.0 |
| CPython 3,196 | Resize | 112.6 | 111.9 | 97.6 | 121.2 | 106.4 | 97.9 |
| Blood 6,228 | Hot | 84.3 | 75.4 | 62.9 | 94.7 | 69.1 | 58.9 |
| Blood 6,228 | Mixed | 112.7 | 109.5 | 85.6 | 120.5 | 96.1 | 86.7 |
| Blood 6,228 | Resize | 116.7 | 110.7 | 89.0 | 122.8 | 98.4 | 87.7 |

With the original immediate-repeat schedule, all nine B17 service mappings were ready in **52.4–99.9 µs p95**. Copying those results into client memory took **21.4–39.9 µs p95** on its own. Seven of the nine cells missed the target when the timer included ownership. With no repeat, mapping availability itself reached 110.1 µs p95 in the slowest cell. Improving the copy alone would leave that case over budget.

## Repeat cost and order sensitivity

The new watcher queues five directory reads. The next request refills consumed slots unless the host has already done so. B16 service repeat readiness took 6.0–9.9 µs p95. The B17 service took 17.0–22.3 µs. A repeat can absorb real work. In the library, `rearm` only replaces consumed directory reads. It receives no file data or future query. Every search still drains notifications and rereads the full changed file.

Counts below are out of nine cells strictly below 100 µs p95. Forward and reverse use 120 large responses per cell. Combined uses both orders. The all-query column includes all three sizes. The far right column adds each actual save to that row's large-query time before ranking.

| Schedule | Forward | Reverse | Combined | Large p95 µs | All queries | With save p95 µs |
|---|---:|---:|---:|---:|---:|---:|
| B16 service + repeat | 3 | 1 | 1 | 84.3–130.2 | 4 | 263.3–336.0 |
| B17 service + repeat | 3 | 2 | 2 | 75.4–120.7 | 6 | 239.9–305.4 |
| Library + repeat | 9 | 6 | 8 | 62.9–103.3 | 9 | 223.6–301.6 |
| Service single | 1 | 3 | 2 | 91.9–125.0 | 3 | 251.9–303.8 |
| Library single | 4 | 5 | 4 | 69.1–109.4 | 9 | 225.4–300.7 |
| Library rearmed | 9 | 9 | 9 | 58.9–97.9 | 9 | 214.6–277.6 |

### Library with explicit refill

All columns are µs p95. Changed selects rows whose requested answer changed according to the [fixture digests](../b10/fixtures.csv). The refill and save columns use paired observations. Neither adds independently calculated percentiles. The refill timer excludes the check against the oracle.

| Tree | Edit | Forward | Reverse | Changed | Refill | With refill | With save |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CPython 725 | Hot | 70.2 | 70.4 | 70.4 | 9.8 | 79.6 | 230.9 |
| CPython 725 | Mixed | 96.2 | 91.1 | 93.7 | 10.1 | 102.4 | 271.1 |
| CPython 725 | Resize | 95.0 | 93.4 | 95.0 | 10.7 | 104.1 | 265.8 |
| CPython 3,196 | Hot | 84.6 | 75.8 | 79.7 | 11.7 | 90.8 | 255.2 |
| CPython 3,196 | Mixed | 99.7 | 93.1 | 97.0 | 10.7 | 106.9 | 270.6 |
| CPython 3,196 | Resize | 96.6 | 97.9 | 97.9 | 9.9 | 106.8 | 277.6 |
| Blood 6,228 | Hot | 55.9 | 61.7 | 58.9 | 9.3 | 68.6 | 214.6 |
| Blood 6,228 | Mixed | 86.7 | 82.7 | 86.7 | 10.5 | 95.6 | 261.1 |
| Blood 6,228 | Resize | 89.6 | 83.6 | 87.7 | 9.8 | 96.0 | 258.3 |

## Longer pauses

Sleep before writing, then query immediately after close. Compare the independent service with one search per save and the library with explicit refill. The measured pause column shows the range of per-cell medians in milliseconds. The remaining columns show p95 ranges in µs. Where present, counts give the number of cells below 100 µs. Service ready ends at mapping availability. Service copy measures only the following copy. Their percentiles need not add to the complete latency.

| Requested ms | Rows per cell | Measured ms | Service ready | Service copy | Service complete | Library complete | Library with refill |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 2 | 240 | 2.7–2.8 | 61.5–110.1 | 21.9–36.3 | 2/9, 91.9–125.0 | 9/9, 58.9–97.9 | 5/9, 68.6–106.9 |
| 10 | 120 | 10.7–10.8 | 78.2–134.9 | 25.5–40.0 | 0/9, 103.5–158.4 | 4/9, 75.2–118.7 | 2/9, 85.2–131.4 |
| 50 | 96 | 50.6–50.8 | 81.8–138.9 | 27.8–39.5 | 0/9, 111.1–153.5 | 3/9, 82.2–122.8 | 1/9, 92.8–138.7 |
| 250 | 24 | 250.3–250.8 | 75.8–124.8 | 24.3–51.5 | 0/9, 103.8–152.9 | 3/9, 79.8–116.4 | 1/9, 91.2–130.0 |

Complete p95 in µs by cell. Labels give the requested sleep in milliseconds.

| Tree | Edit | Service 10 | Service 50 | Service 250 | Library 10 | Library 50 | Library 250 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CPython 725 | Hot | 113.7 | 126.7 | 117.1 | 88.1 | 96.7 | 90.5 |
| CPython 725 | Mixed | 134.7 | 153.5 | 137.4 | 110.7 | 115.9 | 116.4 |
| CPython 725 | Resize | 146.5 | 147.0 | 146.3 | 118.7 | 122.8 | 114.0 |
| CPython 3,196 | Hot | 125.5 | 124.0 | 152.9 | 89.5 | 97.6 | 100.0 |
| CPython 3,196 | Mixed | 142.5 | 137.2 | 148.8 | 111.9 | 118.8 | 108.9 |
| CPython 3,196 | Resize | 143.3 | 147.6 | 133.0 | 116.8 | 118.9 | 111.5 |
| Blood 6,228 | Hot | 103.5 | 111.1 | 103.8 | 75.2 | 82.2 | 79.8 |
| Blood 6,228 | Mixed | 132.4 | 140.8 | 135.7 | 96.3 | 110.9 | 98.3 |
| Blood 6,228 | Resize | 158.4 | 150.4 | 135.8 | 105.3 | 117.3 | 111.0 |

At 250 ms each p95 is the second slowest of 24 observations. This pause also coincides with the service's [pipe liveness timeout](../../crates/ipc/src/event.md). Treat the result as a sample of interactive use. No trace establishes how much of the difference comes from scheduler wakeups, cache state or processor power management.

## Confirmation on the final build

[Raw confirmation](check/edits.csv) · [Per-cell results](check/cells.csv) · [Executables](check/programs.csv)

After preserving the original single-event behavior in eager mode, we rebuilt at `595bcd6` and repeated the 2 ms comparison with two fresh seeds. We kept the same query rotation, fixed CPU, normal priority and 240 large answers per cell. Service and library use an immediate repeat. Rearmed uses a single query per edit and refills the watcher after verification. Keep these results separate from the main campaign.

| Path | Seed 1703 | Seed 1704 | Combined | Combined p95 µs |
|---|---:|---:|---:|---:|
| Service | 3/9 | 3/9 | 3/9 | 75.1–120.2 |
| Library | 9/9 | 6/9 | 7/9 | 56.2–101.6 |
| Library rearmed | 9/9 | 8/9 | 8/9 | 57.9–100.6 |

The first campaign cleared all nine with explicit idle refill in both orders. The confirmation missed on CPython 725 resize. Of 240 first responses, 227 finished under 100 µs. The nearest-rank p95 is observation 228. Including refill on each row gave **66.3–110.7 µs p95** and **4/9** passes. The service cleared the three hot-file cases. Mixed and resizing edits still need work.

The confirmation validated all 19,440 first responses, 648 warmups, 13,392 repeats including warmups, and 162 final checks. All 6,480 measured service saves began with the server advertising its wait state. Fixture digests matched after restoration.

## Validation and scope

In the main campaign all 51,840 measured first responses, 1,728 warmups, 20,088 immediate repeats including warmups, and 432 final checks passed full-byte and count verification. The service advertised its wait state before 25,920 of 25,920 measured service saves. Fixture digests were verified before and after the campaign. The final B16 hot-file job on the smaller CPython tree overlapped the start of the portable test build. Keep that sample in the record and treat that baseline comparison as potentially noisy. Both passes used the same B16 executable as the original report. The B17 binaries came from `90894fd`. A follow-up preserved single-event wakeups for the separate `--eager` mode, which no measured arm enabled.

These are warm, single-client results. The close-to-copy timer excludes process launch, tree inventory, warming queries, saving, validation, idle refill and rendering. The ordinary watcher is still the default. Retained file handles can prevent exclusive opens. Use compatible writers and finish saving before asking for results. No global priority or power settings are needed by the code.
