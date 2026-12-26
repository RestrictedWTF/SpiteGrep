# B8 · Searching CPython immediately after a save

26 December 2026 · Core i7-14650HX · Windows 10 Pro 19045 · Warm local files

**A resident client received verified counts about 221 µs after closing an edited CPython file.** That path tells the service which file changed and reuses counts for unchanged files. Asking again without another refresh took 61–65 µs. A separate CLI client took 5.33–5.54 ms including process creation and exit.

[Reproduction](../../tools/lab/README.md#b8) · [Service examples](../../decisions/0008-refresh.md) · [Protocol](../../crates/cli/src/session.md) · [Method](../../tools/bench/src/edit.md) · [Program hashes](programs.csv)

## The edit

Use a disposable copy of the [B5 CPython subset](../b5/trees.csv), 725 files totaling 27,274,968 bytes. Alternate two versions of Objects/listobject.c, each **132,850 bytes**. In one version a type check and error call change. Padding preserves file size. A stale answer is detectable for either pattern.

| Query | Original | Edited |
|---|---:|---:|
| L · `PyErr_SetString\|PyErr_Format` | 4,898 | 4,897 |
| R · `Py[A-Za-z]+_Check\(` | 2,719 | 2,718 |

The [fixture builder](../../tools/lab/b8.md) generates both positive per-file counts and full path-prefixed records independently using Python byte regexes. The Rust client checks exact output bytes and, for framed requests, the total. The original fixture stayed untouched. The generated copy was restored and its tree digest verified.

## One service and a resident client

Run four persistent workers on CPUs 8, 10, 12 and 14 with `--cache-counts`. For each save, issue a known-file count immediately after closing the file. Then count the same pattern again, count the other previously compiled pattern, and request the first pattern's full matching lines. Each request opens a new local named pipe connection. There is no client process start in this experiment.

[200 measured saves](burst.csv) after five warmups, 100 observations per starting query. [Summary](live.csv). All values below are microseconds. L and R identify the first pattern in each sequence.

| Interval | L median | L p95 | R median | R p95 |
|---|---:|---:|---:|---:|
| Write and close file | 170 | 267 | 163 | 259 |
| File close to first count | 221 | 363 | 221 | 333 |
| Write start through first count | 395 | 581 | 380 | 575 |
| Same count again | 65 | 187 | 61 | 200 |
| Other compiled count | 72 | 202 | 73 | 181 |
| Full lines, original pattern | 1,011 | 1,986 | 734 | 1,234 |

The first count rereads the saved file, scans it, reuses 724 other file counts, and emits current path-prefixed counts. The second pattern also needs to scan the changed file. A new or evicted pattern scans the entire tree. Line output always scans the entire tree. Durations end after the terminal reply. Validation occurs before accepting a sample. The write interval measures an ordinary buffered write and close, with no forced disk flush.

## Comparing refresh strategies and client startup

Separate sessions and services see the same saved edit in randomized order each round. Each persistent instance refreshes its own snapshot independently. For these comparisons the clock begins at submission of that arm's request after the edit. The isolated experiment above measures directly from file close.

Cells give median milliseconds in [run 811](edit811.csv) / [run 813](edit813.csv), four workers, five warmups and 80 measured rounds per run. Each pattern occurs 40 times, half per version. [All phases and p95](summary.csv) · [Paired ratios](effects.csv)

### Refresh only

| Session operation | Before L | Before R |
|---|---:|---:|
| B7 full reload | 13.12 / 12.85 | 13.21 / 13.02 |
| B8 inventory check and incremental refresh | 2.14 / 2.52 | 2.14 / 2.48 |
| B8 known file | 0.173 / 0.201 | 0.172 / 0.176 |

The B8 session controls require the acknowledgment to report exactly one file loaded, zero removed and 132,850 bytes read. A known-file refresh was 68–78× faster than B7 reload by median paired ratios. The metadata pass is useful for changes where the caller cannot supply a complete file hint. It handles additions, deletions and renames. When timestamps and length are preserved, force the tracked file update or rebuild the snapshot.

### First count including refresh

| Path | L | R |
|---|---:|---:|
| B7 session, reload then count | 14.45 / 14.00 | 13.99 / 13.78 |
| B8 fresh standalone CLI | 12.17 / 11.48 | 11.83 / 11.69 |
| B8 session, known file, full scan | 1.53 / 1.17 | 1.15 / 0.95 |
| Resident client, auto refresh, full scan | 3.51 / 3.37 | 3.14 / 3.10 |
| Resident client, known file, full scan | 1.48 / 1.17 | 1.13 / 0.99 |
| Resident client, auto refresh, cached counts | 2.28 / 2.34 | 2.30 / 2.28 |
| Resident client, known file, cached counts | **0.278 / 0.281** | **0.277 / 0.291** |
| New CLI client, auto refresh, full scan | 8.53 / 9.05 | 8.33 / 8.39 |
| New CLI client, known file, full scan | 6.65 / 6.55 | 6.22 / 6.47 |
| New CLI client, known file, cached counts | **5.42 / 5.54** | **5.33 / 5.50** |

The standalone and CLI client timings include spawn, collection and exit. Service startup and initial snapshot construction are outside request timings. As in [B7](../b7/README.md), some CLI launches took substantially longer than the median. The cached CLI client's literal p95 was 8.07 / 12.54 ms. This experiment did not trace its cause.

The [single-worker run](edit812.csv) took 3.00 ms and 2.17 ms for resident known-file counts without count reuse. With reuse the same requests took 0.276 and 0.271 ms. There is little remaining parallel work when just one document needs counting.

### Worker balance

On both four-worker runs the `layout` request returned these sorted groups. Equal-size edits kept the ranges stable.

| Worker | Files by count | Bytes by count | Files by bytes | Bytes by bytes |
|---|---:|---:|---:|---:|
| 1 | 182 | 4,974,634 | 215 | 6,820,762 |
| 2 | 182 | 5,658,071 | 239 | 6,993,699 |
| 3 | 182 | 8,611,809 | 140 | 6,816,636 |
| 4 | 179 | 8,030,454 | 131 | 6,643,871 |

The heaviest group shrank by 18.8%. The time benefit was uncertain. For a known edit followed by a full literal scan, the median paired file-count / byte-balanced ratios were 1.032 (95% interval 0.997–1.068) and 1.039 (0.949–1.211). Both regex intervals also included parity. Byte balancing controls input volume, while verification cost and match density also vary by file. Use `--schedule=files` to compare.

## Boundaries and data

The service processes one request at a time. Use the ordinary automatic client for general edits. Use `--changed=PATH` only for a single known tracked edit. `--cached` skips the refresh altogether. Count caching is a separate server option and defaults off. The fastest measurements assume repeated patterns, warmed files, a trusted client and an already running service. They do not measure editor notification latency, concurrent builds or whole-repository indexing.

The [analysis](../../tools/lab/b8stats.md) uses paired round ratios and 4,000 bootstrap resamples. The CSV arms `files`, `bytes` and `scan` use full scans. `memo` is a count-caching session. `rpc_` and `memo_` denote service calls from a resident client without and with count reuse. `cli_` includes a fresh client process. `once` launches the standalone command. Zero in a timing column marks an unavailable phase. The shuffled benchmark used edit-launch.exe. The final launcher adds the isolated burst mode. Both used the same measured B8 search executable.
