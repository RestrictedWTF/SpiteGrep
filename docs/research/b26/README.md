# B26 · Search the current filesystem without a child process

26 December 2026 · i7-14650HX · Windows 10 Pro · PowerShell 7.7 · x86-64-v3

[Rust](../../../crates/cli/README.md#search-the-current-filesystem) · [C contract](../../../crates/native/README.md#fresh-file-or-directory-search) · [Module](../../../tools/pwsh/README.md#search-a-file-or-tree-directly) · [Decision](../../decisions/0026-disk.md) · [Protocol](../../tools/lab/b26.md) · [Reproduction](../../tools/lab/README.md#b26)

A fresh 4 KiB count in Rust took **39.4 µs median** compared with **5.25 ms** from the CLI. The PowerShell function reached **214.3 µs**. The DLL's 75.35 µs pooled median varied substantially across short blocks. Inspect the four pass medians before interpreting small differences between host implementations. For the 50 MB literal the Rust host took 8.60 ms and the CLI took 14.33 ms. Across the full CPython tree the difference narrowed to a factor of 1.24. Most work there still happens after startup.

## What the timer includes

The host is running. Every timed host call compiles the query, opens the path, reads the source and returns the complete byte output. Each directory call rebuilds the file selection from the filesystem. No retained corpus, file mapping, cached query, cached result or service. Windows file data is warm. Rust starts with a new vector. C returns an owned allocation and frees it after validation. The managed method and PowerShell function copy all bytes and free the native allocation inside the timer. The function also binds parameters and resolves the provider path.

The five CLI arms start from process creation and finish after capturing output and process exit. Their individual launches rotate. Host blocks rotate separately, with 25 measurements after two warmups per block. Four passes give 100 observations per cell across 10,000 measured searches. Machine scheduling is unrestricted. bgrep runs with its cache disabled. Windows job accounting during a separate module import, search, edit and disposal test reported one process. Module import, initial DLL loading and host startup are outside the host query timings.

## Median / p95 in microseconds

[Programs](programs.csv) · [Expected output](answers.csv) · [Every call](times.csv) · [Per-pass summaries in ms](summary.csv)

| Workload | Rust | Static C | C DLL | .NET method | PS function | B26 CLI | B25 CLI | bgrep | rg14 | rg16 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| log4096 | 39.40 / 100.40 | 38.90 / 86.50 | 75.35 / 188.60 | 62.55 / 144.90 | 214.30 / 301.10 | 5247.50 / 7215.90 | 5255.65 / 8262.10 | 5714.50 / 6849.70 | 27948.75 / 34886.70 | 6448.20 / 16296.80 |
| log65536 | 48.60 / 96.90 | 48.00 / 94.70 | 49.50 / 220.70 | 74.20 / 172.20 | 257.40 / 775.20 | 5278.95 / 7157.90 | 5214.30 / 9349.60 | 5865.20 / 7511.10 | 28266.85 / 37766.10 | 6552.90 / 19606.30 |
| log1048576 | 198.15 / 352.80 | 197.75 / 296.70 | 257.20 / 417.90 | 231.40 / 431.60 | 422.35 / 708.60 | 5297.50 / 6687.00 | 5316.40 / 6100.60 | 6167.35 / 6874.80 | 28072.60 / 32897.70 | 7025.00 / 16897.80 |
| literal | 8595.25 / 9665.90 | 8789.95 / 9837.90 | 8726.05 / 9549.40 | 8774.15 / 9799.10 | 9642.75 / 10266.30 | 14334.65 / 18743.70 | 14154.45 / 20617.30 | 14614.05 / 21086.30 | 47823.65 / 57576.90 | 26365.20 / 30589.60 |
| fold | 10664.30 / 11679.20 | 10783.20 / 13297.50 | 10242.55 / 11392.60 | 10446.05 / 13943.90 | 10870.85 / 11914.10 | 16275.05 / 18393.80 | 16192.15 / 22517.70 | 17005.15 / 22671.90 | 64096.00 / 70964.00 | 46450.20 / 54109.40 |
| missing | 8271.55 / 9614.40 | 8417.25 / 9411.00 | 8241.45 / 9477.00 | 8417.25 / 9323.70 | 8790.00 / 10081.60 | 13854.45 / 17562.00 | 13929.70 / 21703.90 | 14066.25 / 25413.20 | 46500.20 / 58720.30 | 25830.45 / 32073.70 |
| lines | 27023.65 / 31831.20 | 26890.95 / 28983.10 | 27130.60 / 28657.10 | 27551.55 / 30183.80 | 27574.15 / 31070.00 | 33521.00 / 41576.40 | 33695.75 / 45359.50 | 36475.45 / 45604.10 | 82233.90 / 93320.30 | 35633.35 / 42285.30 |
| count | 26080.95 / 27420.50 | 26540.35 / 27725.40 | 26144.00 / 27229.70 | 26760.70 / 31083.60 | 26865.20 / 30365.30 | 32450.45 / 36457.10 | 33040.45 / 42373.70 | 33620.40 / 37779.30 | 80849.20 / 88725.30 | 35216.85 / 42189.10 |
| glob | 12145.35 / 14096.40 | 12540.40 / 14388.20 | 12492.95 / 14292.00 | 12592.05 / 14814.00 | 13328.70 / 15689.90 | 17972.10 / 26969.70 | 18314.20 / 31040.00 | 14714.75 / 26022.90 | 50786.60 / 58739.40 | 18127.00 / 24781.40 |
| tree | 32477.10 / 35801.00 | 32570.85 / 35811.40 | 32752.15 / 35980.00 | 32949.60 / 37666.00 | 33694.00 / 37525.50 | 37804.25 / 42321.70 | 38220.75 / 48327.30 | 38781.70 / 52312.60 | 92353.15 / 101050.00 | 43637.30 / 52788.50 |

The first three cases count matching lines for svc- in exact byte prefixes of the B12 log. Literal, fold and missing count ERROR, case-insensitive level=error svc and NEEDLE_B on the whole log. All log cases use one worker. Lines and count search the 3,196-file CPython fixture for PyErr_SetString or PyErr_Format. Glob narrows the count to C files. Those use four workers. Tree counts NEEDLE_A across the 10,000-file B12 tree with automatic scheduling. Folder output includes absolute paths.

The harness checks status and expected output on every call. It compares host bytes in path order and CLI directory output after record sorting. CPython lines contains 5,062 records and 685,482 bytes. The earlier [resident comparison](../b22/README.md) measured this same output under a different contract. A retained session can avoid the fresh walk and reuse prior results. These fresh calls remove the launch component only. They still pay for filesystem work. For infrequent one-shot searches, include the cost of starting the host or importing the module when deciding which integration to use.
