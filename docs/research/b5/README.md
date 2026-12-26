# B5 · Four-worker search and Windows ETW

26 December 2026 · Core i7-14650HX · Windows 10 Pro build 19045 · High performance

**With four workers SpiteGrep beat bgrep on the CPython literal and regex tasks, for both counts and full lines.** The literal count took 10.73 ms versus 12.36 ms, and 10.60 versus 12.46 ms in a second shuffle. The Windows trace separately identified substantial pre-main loader activity and cache-manager work during warm file reads.

[Reproduction](../../tools/lab/README.md#b5) · [Scheduler decision](../../decisions/0005-directory.md) · [Measured programs](programs.csv) · [Process statistics](summary.csv) · [ETW aggregates](trace.csv)

## CPython with four workers

Use the [B4 source fixtures](trees.csv), 725 C files and headers from CPython totaling 27,274,968 bytes. The two-literal query `PyErr_SetString|PyErr_Format` selects 4,898 lines. The regex `Py[A-Za-z]+_Check\(` selects 2,719. Count emits positive per-file counts. Lines emits complete path-prefixed records.

All programs receive `--no-config --color=never -j4 --no-ignore -a`, the same query and directory, and the same four logical processors on separate P-cores (8, 10, 12, 14). The kernel logger was stopped before competitive timing. Each cell is a median in milliseconds across 40 shuffled rounds after five warmups. Lower is better.

### Literal · [main](main.csv) · [repeat](repeat.csv)

| Program | Count | Lines | Repeat count | Repeat lines |
|---|---:|---:|---:|---:|
| SpiteGrep B5 queue | 10.73 | 12.11 | 10.60 | 11.85 |
| B5 static | 12.31 | 13.10 | 12.76 | 13.01 |
| SpiteGrep B4 | 12.23 | 13.19 | 12.67 | 13.18 |
| bgrep 0.1.9 | 12.36 | 13.45 | 12.46 | 13.37 |
| ripgrep 16 | 14.78 | 15.41 | 14.54 | 15.18 |
| B5 queue duplicate | 10.58 | 12.12 | 10.88 | 11.85 |

### Regex · [main](main.csv) · [repeat](repeat.csv)

| Program | Count | Lines | Repeat count | Repeat lines |
|---|---:|---:|---:|---:|
| SpiteGrep B5 queue | 10.31 | 11.06 | 10.59 | 10.93 |
| B5 static | 12.12 | 12.48 | 12.12 | 12.44 |
| SpiteGrep B4 | 11.82 | 12.49 | 12.30 | 12.50 |
| bgrep 0.1.9 | 16.60 | 16.36 | 16.80 | 16.54 |
| ripgrep 16 | 15.85 | 16.16 | 15.96 | 16.20 |
| B5 queue duplicate | 10.36 | 10.92 | 10.48 | 10.96 |

The new directory scheduler overlaps traversal and file reads. For four workers, three start consuming paths while the caller enumerates files. The caller then becomes the fourth consumer. Each consumer reuses a buffer. Sort only files with matches before writing results. The count path also delays formatting file names until output. The static arm uses the same B5 binary and the former equal-file-count partitions. This comparison measures all those changes together. The adaptive SIMD code is unchanged.

### Paired effects

The ratios below divide bgrep time by queue time in each round. Above one favors the queue. Parentheses show 95% bootstrap intervals. See [analysis](../../tools/lab/b5stats.md) for the method.

| Task | Main | Repeat |
|---|---:|---:|
| Literal count | 1.153 (1.131–1.177) | 1.177 (1.158–1.185) |
| Literal lines | 1.120 (1.098–1.157) | 1.117 (1.105–1.147) |
| Regex count | 1.607 (1.591–1.632) | 1.594 (1.569–1.635) |
| Regex lines | 1.499 (1.466–1.530) | 1.522 (1.497–1.548) |

The duplicate command was about 1.1% quicker than the nominal baseline on the first literal count in paired rounds. Its interval narrowly missed parity. That effect did not repeat. Treat small differences cautiously. Both CPython runs showed substantially larger gaps against bgrep and the static scheduler.

### Redirected-output control · [samples](redirect.csv)

The ETW capture showed some long waits after the child exited. A separate run redirected stdout and stderr to temporary files prepared before timing. Stop the timer at child completion, then read and validate both files. This also changes the output destination, so compare within this table.

| Program | Literal count | Literal lines | Regex count | Regex lines |
|---|---:|---:|---:|---:|
| SpiteGrep B5 queue | 10.89 | 11.58 | 10.57 | 10.97 |
| B5 static | 13.10 | 13.30 | 12.21 | 12.50 |
| SpiteGrep B4 | 12.55 | 12.73 | 12.53 | 12.69 |
| bgrep 0.1.9 | 12.51 | 13.12 | 17.09 | 16.52 |
| ripgrep 16 | 19.74 | 19.07 | 20.44 | 20.21 |
| B5 queue duplicate | 11.13 | 11.53 | 10.46 | 11.13 |

### Other four-worker inputs · [samples](other.csv)

Thirty measured rounds after five warmups using the B4 literal patterns.

| Program | Rust count | Rust lines | Highway count | Highway lines |
|---|---:|---:|---:|---:|
| SpiteGrep B5 queue | 6.97 | 7.36 | 9.02 | 12.13 |
| B5 static | 7.28 | 7.45 | 8.91 | 11.54 |
| SpiteGrep B4 | 7.09 | 7.37 | 9.06 | 11.33 |
| bgrep 0.1.9 | 8.03 | 8.12 | 9.69 | 11.95 |
| ripgrep 16 | 9.32 | 9.58 | 11.44 | 13.76 |
| B5 queue duplicate | 7.31 | 7.25 | 9.23 | 11.23 |

The queue advantage over static scheduling on CPython did not generalize clearly to the smaller trees. For example, Highway output had a higher median with the queue than with B4, and the paired interval included parity. The queue can grow with the number of pending paths. Parallel output still buffers matching records in memory.

## ETW · Startup

The trace used the [B4 instrumented entry example](../b4/windows.csv) on logical processor 8. Its single-file query and version command isolate costs that preceded the B5 directory change. Capture one warmup per command and 32 measured launches of each. Match process-start QPC timestamps against event times, then reconstruct the primary thread's scheduled intervals from context switches. [Per-run numeric data](phases.csv) · [Parser](../../tools/lab/etw.md)

The 2.184-second kernel recording reported zero lost buffers and events. During symbolized export xperf flagged six invalid events for processes outside the measured set. All 64 subjects had usable process, thread and scheduling records. The ETL, absolute timestamps, system-wide dumps and module paths remain local. The numeric summary permits aggregate checks without identifying the host processes.

| Phase | Version median ms | Count median ms |
|---|---:|---:|
| Parent starts launch to process-start event | 0.410 | 0.445 |
| Process start to first thread creation | 0.080 | 0.081 |
| Thread creation to first scheduled interval | 0.515 | 0.484 |
| Primary thread scheduled before Rust main | 3.316 | 3.270 |
| Primary thread off CPU after first dispatch before main | 0.098 | 0.076 |
| **Parent start to Rust main** | **4.533** | **4.446** |
| Command body | 0.032 | 10.488 |
| Body completion to process-end event | 0.375 | 0.555 |
| Process end to parent completion | 0.471 | 0.687 |
| **Full traced launch** | **5.396** | **16.260** |

Each run reconciles before taking medians. Separate medians need not add to the total. ETW and timestamp diagnostics perturb timing. Use the [previous untraced controls](../b4/README.md) for normal process costs.

Across the two commands, 154 of 213 primary-thread samples before main contained a loader frame. Each process mapped 13 images before main. A local desktop customization DLL appeared before main in every launch and on 38 sampled pre-main stacks. Its median image-load event was about 1.52 ms before main. That interval includes subsequent initialization of other code. It cannot establish savings from removing a module. Stack categories overlap.

Six count launches took over 7 ms from process exit to parent completion, with first observed readiness of a parent helper 7.09–13.91 ms after exit. The parent created two helper threads per launch to collect pipe output. These tail delays occur outside the search executable. The trace alone cannot identify the cause of every wait.

## ETW · Warm file reads

All 32 counts returned 50,029 for `ERROR|WARN` on the original 50,347,177-byte log. The parser matched 6,208 reads to their completions by IRP and checked sequential offsets, returned bytes and status. Each run had 193 data reads and one EOF read. The median sum of read intervals was **7.174 ms**. The primary thread spent just 474 microseconds off CPU within those intervals across all 32 runs combined. Scheduled time can include interrupt work.

There were three child-attributed disk reads and three hard faults across both commands. The reads were for DLLs. No physical disk reads for the log appeared in the trace. This was a warm-cache experiment.

| Frame seen during log read intervals | Samples out of 242 |
|---|---:|
| NtReadFile | 219 |
| NtfsCopyReadA | 217 |
| CcMapAndCopyFromCache | 216 |
| CcCopyBytesToUserBuffer | 98 |
| CcFetchDataForRead | 84 |
| MmUnmapViewInSystemCache | 30 |

The dominant sampled path runs through NTFS and the Windows cache manager. Copying bytes to the caller and making cached data available both contribute. The frames are inclusive and overlap. Sampling cannot assign exact exclusive milliseconds to each routine. The result explains why changing read size alone in B4 had limited impact beyond 256 KiB. It says little about cold storage.

## Validation and limits

4,080 competitive launches including warmups passed affinity, exit, stderr and full-output checks. A shorter pilot is excluded. The [tree oracle](../../tools/lab/trees.md) canonicalizes path separators and order between files while preserving all records within each file. Integration tests independently require exact serial output order from both B5 schedules. No raw source trees or system trace files are distributed. Results apply to this machine, the chosen warm inputs, text mode and disabled ignore processing.
