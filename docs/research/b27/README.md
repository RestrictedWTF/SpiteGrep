# B27 · Calling the search engine from PowerShell

26 December 2026 · Intel Core i7-14650HX · Windows 10 · PowerShell 7.7 · normal priority and unrestricted scheduling

[Decision](../../decisions/0027-cmdlet.md) · [Reproduction](../../tools/lab/README.md#b27) · [Builds](programs.csv) · [All calls](times.csv) · [Summary](summary.csv)

Compiling Invoke-SpiteGrep cut the 4 KiB median from **105.7 to 72.3 µs**. Of 4,000 measured calls, 3,314 finished below 100 µs. The compiled cmdlet missed that threshold at p95. The direct .NET method reached 99.5 µs p95 in the same test. Neither path uses a session, cache of answers or file mapping. Each call reopens the file.

## Fresh counts in an existing host

Median / p95 / p99 in µs. Four thousand observations per cell from eight fresh shell processes. The same Rust DLL served all three paths. Both commands used direct named PowerShell arguments with byte output. The method took the already resolved filename. The first 20 calls per process are excluded. This is a longer, single-file dispatch experiment with a different invocation and warmup protocol from [B26](../b26/README.md).

| Input | Script function | Compiled cmdlet | Direct method |
|---|---:|---:|---:|
| 4 KiB | 105.7 / 258.1 / 424.9 | 72.3 / 168.5 / 285.7 | 43.0 / 99.5 / 162.8 |
| 64 KiB | 113.1 / 280.7 / 479.0 | 80.4 / 188.6 / 296.6 | 45.8 / 108.7 / 185.9 |
| 1 MiB | 183.9 / 352.4 / 518.9 | 147.75 / 279.2 / 409.0 | 99.6 / 175.5 / 252.5 |

## Immediate post-edit subset

The [host](../../../tools/lab/b27.ps1) overwrote the file before every twentieth call and closed it before starting the timer. File sizes stayed fixed. The expected count alternated between one and two. Every returned array was checked. These 200 observations per cell are included in the first table. They measure a fresh count initiated by the caller after a write. No watcher delivery or idle interval is involved.

| Input | Cmdlet median / p95 | Method median / p95 | Cmdlet below 100 µs |
|---|---:|---:|---:|
| 4 KiB | 100.9 / 231.0 | 50.6 / 142.9 | 98 / 200 |
| 64 KiB | 119.4 / 261.3 | 56.8 / 126.7 | 35 / 200 |
| 1 MiB | 230.3 / 383.2 | 158.75 / 266.4 | 0 / 200 |

For the 4 KiB blocks, module import medians were 53.71 ms for the old function and 55.57 ms for the new cmdlet. The first call after import and command discovery took 24.74 and 3.87 ms respectively. These eight-sample medians describe first use in an existing shell. Shell startup is excluded.
