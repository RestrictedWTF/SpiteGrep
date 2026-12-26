# B31 · What the caller gets

26 December 2026 · i7-14650HX · Windows 10 x64 v3 · default priority and unrestricted scheduling

**2,041 of 2,048 changing queries returned full lines in under 100 µs** in the resident Rust experiment. The two trees reached 55.1 and 70.6 µs at p99. This includes planning a new expression each time. Neither tree passed the same target for its large fixed pair. The caller pays extra to copy results over a pipe. The separate CLI trial also showed some slower tails.

[Decision](../../decisions/0031-pairs.md) · [Commands](../../tools/lab/README.md#b31) · [Session example](../../../tools/catalog/README.md) · [Indexed results](summary.csv) · [Host results](host.csv) · [Binary identities](programs.csv)

## Changing queries, same snapshots

Median / p95 / p99 in µs, 1,024 distinct patterns per tree, equal shares of identifiers, interior fragments, misses and literal pairs. Compare successive runs with identical pattern digests, matched output sizes and the same balanced [order and byte oracle](../../tools/catalog/examples/terms.md). B31 handles pairs of plain ASCII literals directly. B30 first built a general regex for them. These are separate campaigns. Differences include run-to-run variation.

| Full relative-path lines | B30 line index | B31 line index | B31 trigram filter and scan |
|---|---:|---:|---:|
| CPython | 7.0 / 87.0 / 114.6 | 5.5 / 21.0 / 55.1 | 33.25 / 1,245.6 / 2,280.2 |
| Blood | 9.6 / 98.9 / 143.8 | 7.8 / 32.4 / 70.6 | 257.65 / 4,886.7 / 8,014.7 |

For only the 256 changing pairs per tree, median full-line latency fell from 48.5 to 13.0 µs on CPython and from 74.3 to 17.5 µs on Blood. The median number of lines in the overall mix was two on CPython and four on Blood. Worst observed times were 272.7 and 462.0 µs. The index does not cache prior answers. All source bytes were resident. A reference search ran before each group of four measurements. These observations are specific to the distribution and cache conditions.

Building in memory from a validated archive took [516 ms and 84.9 MB on CPython](cpython/build.csv) and [1,634 ms and 219.5 MB on Blood](blood/build.csv). These are one build each and vector capacities at completion. [Archive and validation costs](../b29/README.md) are additional. The optional experiment retains the source and postings separately from the normal CLI and DLL. See [CPython](cpython/times.csv) and [Blood](blood/times.csv) samples.

## Full round trips

Median / p95 / p99 in µs. For the Rust column run one precompiled fixed pattern 256 times and rebuild output each time. For the pipe columns rotate four patterns and two modes in a Python caller, 128 calls per cell. Time the request write through complete response receipt including query compilation, scheduling and transfer. Each server owns a fixed snapshot with no answer reuse. Both pipe arms see the same requests, with the order reversed in the second pass. Different request sequences and planning boundaries prevent attributing the Rust-to-pipe gap solely to transport.

| Workload | Direct Rust with postings | Pipe with postings | Pipe with trigram rows |
|---|---:|---:|---:|
| CPython pair count | 14.8 / 19.5 / 24.8 | 41.5 / 110.8 / 149.0 | 1,797.85 / 2,311.9 / 2,473.3 |
| CPython pair lines | 114.3 / 155.4 / 280.9 | 299.55 / 522.9 / 614.5 | 1,852.1 / 2,334.3 / 2,698.3 |
| Blood pair count | 10.7 / 16.2 / 48.8 | 37.0 / 126.2 / 192.8 | 1,661.4 / 2,037.6 / 2,179.2 |
| Blood pair lines | 84.9 / 108.1 / 158.2 | 264.7 / 454.3 / 1,239.5 | 1,738.25 / 2,106.5 / 2,619.5 |

The CPython query `PyErr_SetString|PyErr_Format` emits 5,062 lines and 412,134 bytes. The Blood query `BirInst|BirBlock` emits 3,229 lines and 487,046 bytes. Every size and byte was checked against Python. The two [launch-to-ready observations](open.csv) with postings ranged from 573–579 ms for CPython and 1.81–1.90 s for Blood. Row-only startup was 35 ms and 90–97 ms. These [pipe timings](pipe.csv) do not include watcher delivery, edits or idle waits.

Dividing the extra mean launch cost by the difference in pair-line medians gives a rough break-even of **349 CPython requests** and **1,195 Blood requests** per process. That illustration assumes every request costs the respective median and both modes start with an existing archive. The savings will change with the workload. A row-only session is a sensible starting point for short-lived clients.

## Fresh CLI regression check

Median / p95 in ms. Two passes totaling 64 fresh processes per cell per build. Use the B28 regular binary and a B31 release built for the same ISA. Neither uses the index. Warm filesystem data, status checked per launch, pipe output checked every time and NUL cases verified with captured output before and after each block. [Raw launches](cli.csv) · [Method](../../tools/lab/b31.md)

| Case | B28 | B31 |
|---|---:|---:|
| Log literal | 14.56 / 25.17 | 14.35 / 27.12 |
| Log regex | 19.13 / 25.69 | 19.62 / 26.39 |
| Serial tree | 184.31 / 201.66 | 182.78 / 199.98 |
| Default tree | 38.31 / 48.39 | 37.46 / 50.41 |
| Compiler proxy | 67.40 / 78.19 | 68.30 / 79.35 |
| CPython pair | 32.62 / 35.90 | 32.39 / 34.71 |
| CPython C glob | 17.46 / 29.71 | 17.28 / 31.49 |

B31 had five lower medians but only two lower p95s. The regex median increased 2.6%. The literal tail was 1.95 ms higher. Tails for both builds were noisier than in the [B28 comparison with other programs](../b28/README.md). These data do not establish a CLI speedup, or show how B31 ranks against competitors on a different run.

## Correctness and packaging

The [28,000-case comparison](B31.csv) against ripgrep 16 reproduced the [B23 categories](../b23/README.md#correctness). There were 27,972 agreements on normalized output, status and stderr presence, 25 known differences in inverted context separators and three unavailable reference outcomes. No new mismatch was observed. The native-feature workspace passed 83 release tests. The separate catalog passed five, including same-size replacements with restored timestamps, dense unions across bitmap boundaries, truncated archives, foreign views, changing requests, arbitrary bytes and invalid pattern recovery.

The [Windows package](../../tools/lab/b31sdk.md) includes the ordinary CLI, catalog, C header, static library, DLL, import library, two example programs and PowerShell module. The extracted package passed both C examples with each type of linkage. Each returned the expected five records. Import tables confirmed the linkage. The extracted module passed the PowerShell tests and the snapshot session accepted multiple requests. This is an experimental x86-64-v3 package built for PowerShell 7.7. A Rust consumer uses the [source library](../../../crates/cli/README.md).

## Packaged CLI against bgrep and ripgrep

The [four-pass campaign](../../tools/lab/b31fresh.md) used the two extracted executables and the same three competitor binaries as B28. Warm filesystem, new process per search, normal unrestricted scheduling, no SpiteGrep index or answer cache. Disable bgrep caching. Verify status on every launch. Verify the four original commands with captured output before and after each NUL block. Check every piped output. The public compiler proxy and piped log regex share the default folder count with the original suite. Across 4,500 measured launches the literal has 240 samples per program, log regex and default tree 100, serial tree 60 and other cases 80. Median / p95 in ms.

| Workload | B31 | B28 | bgrep 0.1.9 | rg 14.1.0 | rg 16.0.0 |
|---|---:|---:|---:|---:|---:|
| Log literal | 14.32 / 27.14 | 14.05 / 17.21 | 14.47 / 25.95 | 46.95 / 59.43 | 26.54 / 35.47 |
| Log regex | 19.29 / 26.04 | 19.27 / 31.01 | 66.33 / 72.44 | 77.58 / 85.15 | 56.13 / 63.98 |
| Serial tree | 184.89 / 201.89 | 184.64 / 200.82 | 218.19 / 242.39 | 245.06 / 266.19 | 197.72 / 210.13 |
| Default tree | 38.58 / 48.07 | 38.26 / 49.80 | 39.31 / 46.57 | 69.31 / 79.14 | 43.88 / 54.33 |
| Piped log regex | 25.10 / 38.42 | 24.80 / 30.57 | 73.81 / 78.69 | 83.59 / 95.66 | 62.02 / 74.69 |
| Compiler proxy | 66.07 / 76.73 | 66.75 / 73.94 | 69.90 / 78.24 | 175.76 / 191.12 | 89.74 / 99.19 |
| CPython lines | 32.44 / 44.61 | 32.58 / 43.83 | 35.33 / 39.29 | 80.66 / 93.13 | 34.89 / 45.63 |
| CPython C glob | 17.02 / 25.83 | 17.37 / 24.19 | 14.41 / 20.28 | 49.86 / 54.17 | 18.09 / 22.63 |
| Folded absent | 15.18 / 25.99 | 14.97 / 21.65 | 14.48 / 25.40 | 49.11 / 57.04 | 27.65 / 37.28 |

B31 led both ripgrep versions on nine medians and bgrep on seven. Against bgrep the log regex was 3.44× faster by median. The literal won only 125 of 240 paired rounds with a median saving of 0.110 ms and approximate 95% bootstrap interval of −0.109 to +0.341 ms. The default folder count won 63 of 100, saving 0.670 ms in the median pair. Both lost at p95. Compared with B28, B31 lost 0.224 ms in the median literal pair and had a higher p95 in seven of nine cases. The indexed improvements do not imply an across-the-board CLI improvement.

[All launch samples](latest/fresh.csv) · [Schedules and summaries](latest/summary.csv) · [Paired differences](latest/pairs.csv) · [Builds](latest/programs.csv)

## Retained SDK

The [B22 host protocol](../../tools/lab/b22.md) exercises the same CPython pair with four workers and absolute paths. Output is 685,482 bytes. The library and PowerShell module came from the same build as the extracted package, with hashes checked. A Windows job observed one process throughout module import, live and retained searches, edits, errors and disposal. This rules out a child CLI for the tested module calls. No installation or shell profile change was used.

Full-line median / p95 over 128 warm calls per cell. Separate import, open and first-call measurements appear in the [summary](session/summary.csv). Cache off still retains the source tree, workers and compiled pattern. Cache on reuses the prior answer for unchanged files. Rust and C expose borrowed bytes. The PowerShell reusable array includes the entire copy.

| Host | Cache off, ms | Cache on, µs |
|---|---:|---:|
| Rust | 2.261 / 2.928 | 25.45 / 48.6 |
| Static C | 2.139 / 2.845 | 28.7 / 44.2 |
| DLL C | 2.227 / 2.955 | 25.9 / 35.8 |
| PowerShell method | 2.648 / 3.427 | 267.05 / 698.5 |
| PowerShell function | 2.749 / 3.570 | 347.4 / 683.0 |
| PowerShell reusable array | 2.485 / 3.393 | 64.2 / 96.5 |

In the same session experiment, 24 fresh full-line launches per program with pipe collection yielded 32.96 / 39.94 ms for B31, 29.99 / 38.94 for the simpler B21, 35.71 / 51.38 for bgrep, 81.14 / 92.29 for ripgrep 14 and 35.27 / 46.71 for ripgrep 16. Fresh processes also traverse the filesystem. The difference includes that work. The reusable array fell below 100 µs p95 here but took 105.3 µs p95 in [B28](../b28/README.md). The tests used unchanged data and no deliberate sleep between requests. They do not settle the post-idle watcher target.

[All samples](session/times.csv) · [Program identities](session/programs.csv) · [Fresh filesystem calls](../b26/README.md) · [PowerShell cmdlet](../b27/README.md)
