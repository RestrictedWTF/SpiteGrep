# B24 · Discover ignore files during traversal

26 December 2026 · i7-14650HX · Windows 10 x64 · unrestricted scheduling

[Build digest](programs.csv) · [Raw launches](fresh.csv) · [Summary](summary.csv) · [Runner](../../../tools/lab/b24.py) · [Reproduction](../../tools/lab/README.md#b24) · [Decision](../../decisions/0024-walk.md)

Parallel discovery reduced median time to list the Blood fixture from 82.97 to 24.58 ms and CPython from 38.48 to 18.47 ms. Searching CPython at the default thread count fell from 46.81 to 25.40 ms. At four workers the separate producer was more effective, with full lines in 32.47 ms. Globbing benefited more from parallel discovery. The generated tree still has significant open and read costs, even without rule processing.

## Median / p95, ms

The same native executable took all four flags. Each entry includes 48 measured launches in two passes, for 3,072 measured launches. Two extra warmups per pass and arm are excluded. The runner verified the selected records, output, stderr and exit status on each launch. Use the [B23 inputs](../b23/README.md). The compiler runs at one worker, CPython at four, the generated tree and file listings at defaults, except where the name specifies another budget. The two file listings use 3,196 and 6,228 files respectively. Tree raw adds `--no-ignore -a`.

| Case | Queue | Walk | Feed | Static |
|---|---:|---:|---:|---:|
| tree | 50.11 / 53.30 | 37.42 / 46.87 | 43.96 / 52.80 | 61.30 / 67.28 |
| tree_raw | 28.36 / 29.92 | 34.11 / 36.12 | 29.54 / 30.84 | 36.73 / 37.79 |
| compiler | 75.38 / 81.84 | 67.33 / 73.51 | 66.31 / 70.14 | 75.25 / 81.10 |
| cpy_lines | 44.09 / 48.57 | 34.78 / 37.08 | 32.47 / 34.05 | 62.53 / 66.18 |
| cpy_regex | 44.01 / 45.81 | 33.30 / 34.80 | 31.11 / 33.15 | 60.26 / 64.43 |
| cpy_absent | 42.90 / 45.42 | 32.68 / 34.60 | 30.33 / 32.30 | 60.59 / 64.10 |
| glob | 35.88 / 38.15 | 17.67 / 19.29 | 19.91 / 21.14 | 38.33 / 40.29 |
| column | 36.01 / 38.90 | 16.80 / 25.93 | 19.86 / 26.31 | 37.54 / 41.37 |
| fold_cpy | 66.58 / 78.04 | 62.90 / 76.48 | 63.02 / 76.72 | 92.85 / 106.90 |
| tree_serial | 178.49 / 196.77 | 180.69 / 199.01 | 183.35 / 204.00 | 177.19 / 196.02 |
| tree_four | 64.40 / 67.53 | 65.89 / 69.49 | 63.57 / 66.88 | 85.67 / 90.95 |
| tree_eight | 44.04 / 47.46 | 47.39 / 50.03 | 43.17 / 46.58 | 70.63 / 79.98 |
| cpy_default | 46.81 / 49.51 | 25.40 / 28.31 | 31.89 / 33.89 | 53.50 / 58.30 |
| compiler_default | 38.78 / 41.02 | 25.44 / 28.32 | 28.05 / 30.30 | 41.68 / 45.52 |
| cpy_files | 38.48 / 42.57 | 18.47 / 20.33 | 40.78 / 43.70 | 38.97 / 42.63 |
| blood_files | 82.97 / 88.36 | 24.58 / 27.09 | 83.35 / 87.74 | 79.86 / 87.00 |

Queue uses the B23 serial iterator with a path queue. Static waits for every path before searching. Walk uses a parallel visitor with a local search buffer. Feed uses one such visitor to supply a path queue. At one worker, feed and walk share a path, as do queue and static. With multiple workers only walk parallelizes file listings. Small discrepancies between identical paths illustrate measurement noise. These are within-binary controls on cached data, without affinity or priority adjustments. The version string in this trial precedes selection of the B24 defaults.

In ignore 0.4.35 the parallel implementation can construct a child ignore context from entries already read. This removes repeated negative lookups for absent rules. The size of the gain also depends on parallelism, file size distribution and selectivity. The experiment measures their combined effect. The unfiltered raw control favored the existing queue. Retain it when automatic rules are off and there is more than one search worker. Folded symbol searches still take over 60 ms.
