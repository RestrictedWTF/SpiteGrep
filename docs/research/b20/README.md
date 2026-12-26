# B20 · Scheduler latency and automatic file reads

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro 19045 · High performance · Windows x64 native release · x86-64-v3

**Zero of nine cases cleared 100 µs p99.** B20 reached 118.3–163.8 µs through private pages and 125.8–164.1 µs including a separate full copy. The scheduler trace shows two distinct failures. A service could arrive late, or it could arrive before close and still spend most of its budget on a cached read and comparison.

[Decision](../../decisions/0020-wake.md) · [Reproduction](../../tools/lab/README.md#b20) · [Uninstrumented raw observations](burst/edits.csv) · [All cells](burst/cells.csv) · [Measured binaries](burst/programs.csv) · [B19 baseline](../b19/README.md)

## After 250 ms idle

The independent service used one search worker, automatic notifications, retained handles, line caching and three warm queries. The launcher wrote a real file, closed it and immediately sent a query without specifying the edit. Every one of 2,160 measured saves started with the wait state advertised. The minimum observed idle time was 250.0199 ms. No immediate repeat queries ran. Both processes had the normal priority class and all 24 processors eligible. Neither program requested affinity or a priority increase. Windows retained its normal dynamic scheduling behavior.

Timings in µs start at close. Pages includes receipt and application of the changed blocks to a complete private answer. Full includes another copy of every byte into a reusable private vector. The final column includes the save as well. Both representations and counts were checked against the B10 reference after timing. Each case has 240 observations across two orders. Nearest-rank p99 is the third slowest. Miss counts include equality at 100 µs. The B19 columns use the previous uninstrumented run with the same launcher binary, schedules and outputs.

| Tree | Edit | Pages p50 | Pages p95 | B19 pages p99 | B20 pages p99 | Full p95 | B19 full p99 | B20 full p99 | Pages misses | Full misses | Save + full p99 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| CPython 725 | Hot | 54.0 | 110.6 | 150.6 | 143.3 | 121.0 | 161.3 | 148.8 | 15 | 29 | 480.5 |
| CPython 725 | Mixed | 56.75 | 95.9 | 159.0 | 149.5 | 112.7 | 172.8 | 153.4 | 9 | 29 | 470.6 |
| CPython 725 | Resize | 63.2 | 109.4 | 177.9 | 154.4 | 135.7 | 230.1 | 157.0 | 18 | 56 | 616.9 |
| CPython 3,196 | Hot | 65.8 | 94.7 | 175.8 | 163.8 | 123.9 | 181.3 | 164.1 | 8 | 69 | 440.5 |
| CPython 3,196 | Mixed | 64.55 | 92.7 | 152.0 | 135.8 | 125.3 | 174.3 | 160.3 | 9 | 72 | 561.0 |
| CPython 3,196 | Resize | 66.75 | 104.8 | 165.1 | 126.3 | 127.4 | 192.9 | 153.0 | 17 | 79 | 493.4 |
| Blood 6,228 | Hot | 61.2 | 89.3 | 140.4 | 133.3 | 106.6 | 148.9 | 152.8 | 8 | 17 | 1022.7 |
| Blood 6,228 | Mixed | 58.9 | 95.4 | 134.2 | 118.3 | 108.2 | 134.7 | 125.8 | 8 | 25 | 565.3 |
| Blood 6,228 | Resize | 62.85 | 100.0 | 148.4 | 151.0 | 115.6 | 153.3 | 151.7 | 13 | 32 | 534.9 |

B20 had lower observed p99 in eight of nine cases for each endpoint. Blood resize regressed for pages and Blood hot regressed for full. Five cases cleared 100 µs p95 for pages, zero for full. Blood resize measured exactly 100.0 µs at page p95.

Across all saves, pooled pages p99 fell from 157.0 to 142.8 µs, while median rose from 54.3 to 62.0 µs. Full p99 fell from 172.8 to 153.4 µs, while median rose from 63.4 to 71.8 µs. The largest-query p99 per workload ranged from 108.6 to 416.9 µs for pages and 132.4 to 464.3 µs for full. At 80 observations per query the p99 is the maximum. Pooled save-inclusive full p99 rose from 480.5 to 534.9 µs.

## Why full-copy misses increased

| Query | B19 late pages | B20 late pages | B19 crossed during copy | B20 crossed during copy | B19 late full | B20 late full |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Largest | 79 | 37 | 111 | 282 | 190 | 319 |
| Middle | 73 | 40 | 17 | 21 | 90 | 61 |
| Smallest | 73 | 28 | 0 | 0 | 73 | 28 |
| All | 225 | 105 | 128 | 303 | 353 | 408 |

Of the 303 crossings in B20, 282 came from the largest query. Copy alone rose from 27.1 to 44.3 µs at pooled p95 and fell from 57.7 to 54.6 µs at p99. The full result missed 201 times in order 1901 and 207 times in the reverse order. B19 missed 168 and 185 times respectively.

CPU placement changed substantially. In B20 the client began 1,405 saves on an efficiency core, up from 459 in B19. Of the B20 copy crossings, 293 began with that placement. The client CPU sample precedes the save. It cannot tell which core executed the copy. This difference and the higher median write time limit attribution of gains or regressions to the server change.

A [separate alternating control](crossover.csv) on CPython resize ran B19, B20, B20, B19 using the first 60 measured rounds of each seed. Client saves started on E cores 26 times for B19 and 24 times for B20. Of 120 saves per version, page misses fell from 14 to 6 and full misses from 20 to 17. Page p99 moved from 141.3 to 126.5 µs and full p99 from 154.5 to 149.1 µs. The [control samples](control.csv) support a smaller improvement on this case. Each p99 here is the second slowest observation. The other eight cases have no alternating control.

## What Windows recorded

![Dispatch and read timeline relative to file close](scheduler.svg)

[Trace join](../../tools/lab/b20trace.md) · [Groups](groups.csv) · [B19 timeline](trace/timeline.csv) · [B20 timeline](updated/timeline.csv) · [B19 trace binaries](trace/programs.csv) · [B20 trace binaries](updated/programs.csv)

The separate ETW runs used the CPython 3,196-file resize workload, seed 2000, 120 measured saves per version and a phase-enabled service. These observations stay out of the headline matrix. In each capture the first ready event came from the writing thread for all 120 saves, a median 2 µs after the first directory completion. In 119 of 120 dispatches per version the service replaced the idle thread. All 240 initial ready events recorded an increment of one and the first switch in recorded dynamic priority 9. That adjustment came from Windows during the wake. The launcher verified normal process priority and neither executable called the explicit priority-boost path.

| Version | Median ready → run on P / E (µs) | Dispatched before close | Late pages | Late pages by read CPU, P / E | Matching disk reads | Service-thread hard faults |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| B19 | 4 / 45.5 | 116 / 120 | 9 | 0 / 9 | 0 | 0 |
| B20 | 4 / 60 | 114 / 120 | 13 | 3 / 10 | 0 | 0 |

Classify dispatch by the CPU at the first switch in and reads by the CPU issuing the operation. The CPU number changed between those points in six requests in each capture. The longer wake delay on E cores correlates with placement. ETW does not identify the precise hardware power state, effective clock or cause of that placement.

### Time on late page responses

Means in µs. The first two columns overlap the save and request. The post-close part is already included in entry time. File I/O is inside the read phase.

| Version | Ready → run | Of which after close | Close → handler | First stat | Read | Of which file I/O | Verify | Commit | Scan | Pages |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| B19, 9 late | 70.1 | 8.4 | 41.1 | 15.1 | 34.7 | 30.8 | 4.7 | 15.9 | 9.5 | 134.6 |
| B20, 13 late | 72.5 | 9.3 | 29.5 | 15.3 | 34.7 | 30.7 | 4.2 | 17.5 | 8.2 | 127.4 |

Subtracting only the observed post-close ready wait would still leave 10 of B20's 13 late answers over budget. This is arithmetic on the measured intervals. A change in scheduling could change the remaining work too.

- **B20 round 94** shows a wake problem. The service became ready 57.8 µs before close, waited 112 µs and ran 54.2 µs after close. It entered the handler at 91.0 µs, spent 13.2 µs reading and delivered pages at 145.4 µs.
- **B20 round 26** shows a different limit. The service ran 4.1 µs before close and entered the handler 14.4 µs after close. Reading took 58.0 µs including 54 µs in file I/O, then commit took 35.1 µs. Pages arrived at 162.2 µs.

Every measured request produced one successful file read of the expected size. Across the two traces, 238 of 240 reads had no observed service switch-out during the operation. The other two each had 1 µs off CPU at dump resolution. There were no matching disk reads, service-thread hard faults or same-CPU interrupt or DPC timestamps inside those read intervals. The results are consistent with cached file reads. They cannot isolate copying from filesystem or filter-driver work inside the kernel, or exclude an overlapping interrupt with a timestamp outside the interval.

For the approximately 241 KB edit in B20, the mean file operation took 48 µs on E cores and 22 µs on P cores. Commit, which includes comparison and invalidation, averaged 24.0 versus 10.7 µs. Five of six E-core reads missed the pages deadline, compared with zero of 24 P-core reads. This split is small and observational. A follow-up should collect sampled stacks during file I/O and comparison, and observe the client's actual CPU during large copies.

Both recorders reported zero lost events and buffers. Each xperf dump contained six undecodable events in unrelated processes outside the measured interval. The two clock-origin estimates differed by 0.5 µs in B19 and 0.8 µs in B20. Raw ETLs and dumps remain local. The [parser](../../../tools/lab/b20trace.py) emits relative timings and processor numbers without local paths or thread IDs.
