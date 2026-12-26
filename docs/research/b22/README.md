# B22 · Search from a running application

26 December 2026 · Intel Core i7-14650HX · Windows 10 Pro · PowerShell 7.7 · Rust 1.100.1 · Windows x64 v3

A long-lived host pays for the directory snapshot once. With answer caching disabled, the DLL returned all 5,062 matching lines in **2.21 ms median**. Repeating an unchanged cached query took **25.5 µs** in the DLL and **61.75 µs** through PowerShell with a caller-owned byte array. Windows job accounting observed exactly one process during module import, searches, edits and disposal.

[Native contract](../../../crates/native/README.md) · [PowerShell](../../../tools/pwsh/README.md) · [Decision](../../decisions/0022-embed.md) · [Reproduction](../../tools/lab/README.md#b22) · [Build hashes](programs.csv) · [Raw timings](times.csv) · [Distributions](summary.csv)

## A directory search

The CPython fixture holds 3,196 files and 70,423,143 source bytes. Search `PyErr_SetString|PyErr_Format` with four workers. The independent byte oracle selects 5,062 lines. Full output with this machine's absolute paths is 685,482 bytes. Python checked every CLI response as sorted records retaining duplicates. Embedded callers checked ordered raw bytes or total counts on each query. A CLI count emits per-file records, while the API returns a single total.

### Fresh process

Median / p95 milliseconds over 24 launches per cell. Include process creation, output collection and exit. Warm OS file cache, normal scheduling, no affinity request, no application result reuse. Set BGREP_NO_CACHE=1 and remove RIPGREP_CONFIG_PATH. Rotate order in four passes and exclude one warmup per arm per pass.

| Program | Count | Full lines |
|---|---:|---:|
| SpiteGrep B21 | 27.79 / 29.86 | 29.33 / 37.59 |
| SpiteGrep B22 | 28.53 / 29.48 | 29.84 / 32.34 |
| bgrep 0.1.9 | 33.02 / 34.11 | 35.40 / 38.67 |
| ripgrep 14.1.0 | 80.50 / 88.06 | 80.49 / 83.89 |
| ripgrep 16.0.0 | 34.67 / 35.78 | 36.05 / 41.88 |

B22 is the same CLI source and version as B21, rebuilt alongside the new package. The primary run shows median increases of 2.7% for count and 1.7% for lines. The follow-up below checks these differences with matched executable names. CLI traversal semantics are narrower than the competitors' and the packaged rivals may target different processors.

### Warm API calls

Median / p95. Each cell contains 128 measured intervals in four hosts. Each host opens the tree once, times its first call separately, then repeats the same pattern 32 times without writes. Zero cache bytes keeps source bytes, workers and the compiled expression resident. It rescans the stored data. The 16 MiB setting also reuses previous answers. Every query goes through the automatic watcher path. No service, editor hints, CPU pinning or priority boosts.

| Host | Count, cache off (ms) | Full lines, cache off (ms) | Count, cache on (µs) | Full lines, cache on (µs) |
|---|---:|---:|---:|---:|
| Rust | 2.187 / 2.945 | 2.205 / 2.823 | 0.040 / 0.042¹ | 28.05 / 30.10 |
| Static C | 2.173 / 3.017 | 2.197 / 2.773 | 0.057 / 0.079¹ | 25.00 / 28.90 |
| DLL C | 2.082 / 2.791 | 2.207 / 2.655 | 0.058 / 0.071¹ | 25.50 / 32.70 |
| PowerShell method | 2.276 / 3.127 | 2.700 / 3.829 | 1.70 / 10.60 | 268.55 / 682.40 |
| PowerShell function | 2.453 / 3.230 | 2.780 / 3.800 | 28.60 / 88.70 | 331.65 / 889.80 |
| PowerShell CopyLines | — | 2.439 / 3.221 | — | 61.75 / 107.60 |

¹ The Windows clock sometimes returned equal timestamps on consecutive reads. For these three cells only, each raw interval times 1,024 checked cached counts. Divide by 1,024 before summarizing. These values describe throughput and the distribution of batch means. Individual call latency below clock resolution is unknown.

Rust reuses a vector. Both C hosts borrow the native vector until the next call. The managed method and module function allocate and copy a new byte array. CopyLines writes every byte to reusable caller memory and was 4.35× faster at the cached median than allocating a new array. It still exceeded 100 µs at p95. The module test requests bytes and excludes rendering or decoding into separate text objects. No post-edit timing is implied by these unchanged queries.

### Setup costs

Median native open times pooled by host ranged from 52.4 to 54.0 ms. PowerShell session opens took about 64–65 ms plus a separate 49.28 ms median module import. The [initial prototype](pilot-import.csv) compiled the binding at import and took 238.73 ms median across 32 imports ([hashes](pilot-programs.csv)). The packaged build loads a precompiled binding, measured across 40 imports. The scripts time imports inside a running shell, excluding shell startup. The first native query after open took 2.55–2.87 ms median across host aggregates. No native executable startup or static DLL loader costs are included in open. For a single query, the standalone CLI remains the better starting point here.

### Matched-name CLI checks

[Forty pairs per case](paired.csv) over two passes. Copy the recorded binaries to equal filenames, swap paths between passes and alternate which one runs first. Verify every piped answer including the 50 MB log and B12 public compiler proxy. All timings below are medians in ms. Same CLI source and release flags. These results show small changes in both directions and do not establish statistical equivalence.

| Case | B21 | B22 |
|---|---:|---:|
| 50 MB literal | 13.847 | 13.862 |
| 50 MB regex | 24.212 | 24.400 |
| Compiler proxy | 57.083 | 56.554 |
| Folder count | 27.486 | 27.387 |
| CPython count | 27.521 | 27.885 |
| CPython lines | 29.590 | 29.172 |

## Persistent signature experiment

The [isolated lab](../../tools/archive/src/main.md) archives relative names and the production trigram bit layout with rkyv 0.8.18. The archive occupied 11,480,372 bytes. Encoding took 5.123 ms in one observation. Each of 24 rotating rounds rebuilt from resident source, loaded a separate byte vector or reopened a read-only mapping. Both restore paths used checked access and validated version, file count and signature dimensions. Filtering `PyErr_SetString` admitted 309 files, including all 302 files with an exact hit. The other seven would require rejection by the normal matcher. A truncated archive was rejected.

| Median ms | Prepare | First candidate filter | Combined per round |
|---|---:|---:|---:|
| Rebuild from RAM | 55.883 | 0.121 | 56.002 |
| Read and validate | 2.809 | 0.097 | 2.906 |
| Map and validate | 1.309 | 0.949 | 2.259 |

[Raw index runs](archive.csv) · [Archive census](archive.txt). The map postpones considerable work to the first probe. Combined times are medians of sums. The 24.8× difference between rebuilding and mapping applies only to this warm signature experiment. Ordinary Searcher opens do not build this optional index. The experiment excludes source loading, filesystem reconciliation, actual matching, output delivery and cold boot. It does not persist live session state. Require verified generation identity and conservative invalidation before enabling a negative filter across restarts.
