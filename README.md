# SpiteGrep

An experimental Rust search library and command for LF-delimited files, source trees and stdin on Windows x64. Archmage handles SIMD filtering by default. ISPC and Google Highway are optional comparison backends.

[Build and search](#try-it) · [Rust API](crates/cli/README.md) · [C and C++](crates/native/README.md) · [PowerShell](tools/pwsh/README.md) · [All measurements](docs/README.md)

## Fresh search on Windows

[4,500 measured launches](docs/research/b31/README.md#packaged-cli-against-bgrep-and-ripgrep) on an i7-14650HX. Median / p95 in ms. The original four commands direct output to NUL. Every command starts a new process with warm filesystem data. Neither SpiteGrep build uses a saved index, answer cache, training profile, affinity settings or priority boost.

| Workload | SpiteGrep B31 | bgrep 0.1.9 | ripgrep 16 |
|---|---:|---:|---:|
| 50 MB literal, one worker | 14.32 / 27.14 | 14.47 / 25.95 | 26.54 / 35.47 |
| 50 MB regex, one worker | 19.29 / 26.04 | 66.33 / 72.44 | 56.13 / 63.98 |
| 10,000-file count, one worker | 184.89 / 201.89 | 218.19 / 242.39 | 197.72 / 210.13 |
| 10,000-file count, defaults | 38.58 / 48.07 | 39.31 / 46.57 | 43.88 / 54.33 |
| CPython C glob, four workers, pipe | 17.02 / 25.83 | 14.41 / 20.28 | 18.09 / 22.63 |

SpiteGrep won 125 of 240 literal rounds against bgrep. The paired interval includes zero. bgrep led at p95 on the literal and default tree, and at median on the C glob and absent folded literal. The earlier B28 binary had a lower literal median and p95 in this run. See the [13,300-launch B28 study](docs/research/b28/README.md) and the [reproduction guide](docs/tools/lab/README.md#b31).

## Indexed snapshots

[B32](docs/research/b32/README.md) saves the occurrence index alongside a source archive. Opening a new mapping and returning the first large answer took **63.6 ms on CPython** and **167.6 ms on Blood** at median with warm files. Rebuilding took 581 ms and 1,795 ms. A separate [watched host](tools/catalog/README.md#receive-only-changed-results-from-a-separate-process) checks current file contents at startup and processes later edits through Windows notifications.

The [final B32 confirmation](docs/research/b32/recency/README.md#rebuilt-confirmation) tested an experimental client that switches how it copies recently reused output buffers. Pooled post-close p99 reached **80.7 µs warm** and **106.5 µs after 250 ms idle**. Eight of nine warm workloads and three of nine parked workloads cleared 100 µs at p99. Adaptive staging remains [opt-in](tools/catalog/README.md#experimental-client-staging).

With [SIMD detection of changed lines](docs/research/b32/lines/README.md), the independent host cleared 100 µs p99 in **8/9 warm workloads**. Its pooled p99 fell from 99.1 to 83.2 µs in paired release tests. Blood resize regressed from 75.4 to 108.6 µs. After 250 ms idle the instrumented line-based build missed the target in all nine cases. The [earlier release run](docs/research/b32/dispatch/README.md#independent-service-after-250-ms-idle) also missed all nine. These tests use three registered queries, retained read handles and complete copies of every answer. Use the default file reopening policy for editors using atomic replacement. The [interactive report generator](docs/tools/lab/b32view.md) includes post-idle measurements and uncached controls.

The optional [movable private copy](docs/research/b32/window/README.md#regular-release) subsequently cleared **9/9 warm workloads** at 75.8–91.1 µs p99 in a paired release run. The fixed vector passed 8/9. Four of 27 individual pattern groups still exceeded 100 µs. After [250 ms idle](docs/research/b32/window/README.md#regular-release-after-250-ms-idle) the same release binaries passed **0/9** with both policies. Pooled p99 was 164.7 µs for fixed output and 162.2 µs for movable output.

With [optional NTFS read signals](docs/research/b32/notify/README.md#regular-release-after-250-ms-idle), the parked service cleared 100 µs at **p95 in 9/9 workloads** and **p99 in 0/9**. After 250 ms idle, pooled post-close p99 fell from 154.8 to 126.3 µs. In a separate warm run it rose from 91.4 to 100.8 µs. Both comparisons use retained handles and full private copies. A [repeat measuring the save too](docs/research/b32/clocks/README.md#after-250-ms-idle) passed 8/9 post-close at p95 and 0/9 at p99. Save-through-reply p99 was 440.9 µs for the directory control and 438.2 µs for signals. The default continues to reopen files for editors that replace them.

The [watcher now remembers recent file positions](docs/research/b32/rank/README.md). Its short parked trial passed 2/9 workloads at p99 with or without these cached positions. A separate [archive metadata experiment](docs/research/b32/reader/README.md#regular-release) improved pooled post-idle p99 from 118.4 to 110.3 µs but regressed during bursts. That version of the probe remains a research patch.

The [wake-only archive probe](docs/research/b32/gate/README.md) is available as an opt-in experiment. After 250 ms idle it reduced pooled post-close p99 from 120.8 to 113.7 µs. Both modes passed **9/9 at p95**, but the probe cleared **1/9 at p99** and the read signal control cleared **2/9**. Including the write, pooled p99 was 440.8 µs with the probe. Across two warm runs the control passed all nine at p99 and the probe passed seven.

With [client request storage reuse](docs/research/b32/frame/README.md#rebuilt-release), the rebuilt prime configuration measured **81.6 µs pooled p99 warm** and **114.1 µs after 250 ms idle**. All nine warm workloads and two parked workloads cleared 100 µs at p99. Including the write, the parked p99 was 439.0 µs. Both the [shorter paired tests](docs/research/b32/frame/README.md#same-service-with-different-clients) and the longer run include full private copies.

[Skipping repeated watcher names](docs/research/b32/duplicate/README.md) cut the median after idle from 42.95 to 40.15 µs in a paired release run. Pooled p99 rose from 102.9 to 115.3 µs. The new host passed **9/9 warm and 3/9 parked p99s**. Including the save, parked p99 reached 443.7 µs. These results use the optional prime service with compatible in-place writes.

The [B31 experiment](docs/research/b31/README.md) returned full lines for 1,024 changing queries per tree at **55.1 µs p99 on CPython** and **70.6 µs p99 on Blood** in Rust. Most results were small. One quarter of patterns were misses. The larger 5,062-line CPython pair took 114.3 µs median and 280.9 µs p99. The B31 [optional catalog](tools/catalog/README.md) built an index in memory over a saved copy of the source. It paid 0.52–1.63 s for construction on these trees and cached no answers. The regular CLI and SDK operate independently. The B31 CLI recheck had slower p95 on five of seven workloads against the B28 control.

## In-process search

The [B31 SDK](docs/research/b31/README.md#retained-sdk) took **2.23 ms median** to search a resident CPython tree and return all 5,062 lines through the DLL with answer caching disabled. With an unchanged cached answer, PowerShell copied 685,482 bytes into a reusable array in **64.2 µs median and 96.5 µs p95**. The module ran without a child process.

[B27](docs/research/b27/README.md) compiles `Invoke-SpiteGrep` into the [PowerShell module](tools/pwsh/README.md). A fresh 4 KiB count in an existing shell took **72.3 µs median and 168.5 µs p95**, with an edit before every twentieth call. Direct calls to the managed method took **43.0 µs median and 99.5 µs p95**.

[B26](docs/research/b26/README.md) lets [Rust](crates/cli/README.md#search-the-current-filesystem), [C](crates/native/README.md#fresh-file-or-directory-search) and [PowerShell](tools/pwsh/README.md#search-a-file-or-tree-directly) search a file or directory freshly without a child process or snapshot. A 1 MiB count took **198 µs** in Rust, **422 µs** through the PowerShell function and **5.30 ms** as a CLI launch. The same integrations took **27.02, 27.57 and 33.52 ms** to walk CPython and return 5,062 records.

<details>
<summary>Earlier results and how the engine changed</summary>

[B25](docs/research/b25/README.md) adds Unicode-aware SIMD shortcuts and short literal counting. Across 7,680 measured fresh launches, the 0.25 build beat bgrep on 15 of 18 medians and 13 of 18 p95s, and packaged ripgrep 16 on 18 medians and 17 p95s. The absent folded search and both C-file filters favored bgrep. Earlier, simpler SpiteGrep builds still win on several workloads.

[B24](docs/research/b24/README.md) selects a directory scheduler from the worker budget and filter options. CPython full lines fell from **44.09 to 32.47 ms** with four workers in a within-build comparison. Listing the 6,228-file Blood fixture fell from **82.97 to 24.58 ms** at the default worker count.

[B23](docs/research/b23/README.md) adds one-shot ignore rules, globs, binary detection, Unicode case folding and structured output. On the i7 the compatibility baseline kept the original log regex lead and lost the generated tree count lead. The [18-workload campaign](docs/research/b23/summary.csv) includes results for the previous CLI, bgrep and ripgrep 14 and 16.

[B22](docs/research/b22/README.md) adds [C and C++ static and DLL linkage](crates/native/README.md) and an [in-process PowerShell module](tools/pwsh/README.md) alongside the [Rust API](crates/cli/README.md). On 3,196 CPython files the DLL returned 5,062 matching lines in **2.21 ms median** with answer caching disabled and the tree resident. For unchanged cached queries PowerShell copied all 685,482 bytes to a reusable array in **61.75 µs median**. Opening a session is a separate one-time cost.

[B21](docs/research/b21/README.md) overlaps an independent client copy with the search. After 250 ms idle, the full vector took **127.6–236.4 µs p99** across nine cases. None cleared 100 µs p99. Against B20, [full misses](docs/research/b21/misses.svg) fell from 408 to 249 in 2,160 saves, while pooled full p99 rose from 153.4 to 167.1 µs. The fixed policy wrote 26.7% more vector bytes than the final output size. The [adaptive option](docs/crates/ipc/src/lines.md#adaptive-staging) limits wasted work after shifts. Both programs ran with unrestricted scheduling and normal priority.

[B20](docs/research/b20/README.md) measured **118.3–163.8 µs p99** from file close through private pages and **125.8–164.1 µs p99** including a separate full copy. None of the nine cases cleared 100 µs p99 after 250 ms idle. The service can interrupt watcher prefetch when a query arrives. Against B19, fewer private answers missed 100 µs but more full copies did. The [Windows scheduler traces](docs/research/b20/scheduler.svg) show why long wake delays can overlap the save. Both processes used normal priority and unrestricted scheduling on the i7-14650HX.

[B19](docs/research/b19/README.md) ran the independent service with unrestricted scheduling on all 24 logical processors of the i7-14650HX. After 250 ms idle, the [burst client](docs/crates/ipc/src/mailbox.md#b19-burst-waits) reached **134.2–177.9 µs p99** across nine cases through private line updates and **134.7–230.1 µs p99** including a separate full copy. All nine missed the 100 µs p99 goal. Both processes used normal priority. The [matched B18 comparison](docs/research/b19/README.md#comparison-with-b18) uses the same unrestricted setup.

[B18](docs/research/b18/README.md) delivers [client-owned line updates](docs/crates/ipc/src/lines.md) from an independent Windows service. After 250 ms idle, the paged client reached **49.8–66.3 µs p95** across all nine workload mixes on the i7-14650HX, including **46.7–66.3 µs** for the largest queries alone. The contiguous client reached **49.3–71.7 µs** across the mixes. Both use normal priority, automatic file notifications and one retained buffer per query. Both processes ran on logical CPU 14. A separate full copy from the paged client passed seven of nine mixes. The timer starts after file close.

[B17](docs/research/b17/README.md) tested the largest replies at normal priority. After a 2 ms pause the [embedded watcher](crates/cli/README.md#retained-readers) with idle refill took **58.9–97.9 µs p95** across nine cases. The final build reached **57.9–100.6 µs** in a separate confirmation, passing eight of nine. Including refill left four passes. The independent service passed three. After pauses of 10–250 ms the original campaign saw three or four embedded passes and zero service passes. All these results include copying the entire answer.

[B16](docs/research/b16/README.md) cleared both post-idle targets in all nine workloads on an i7-14650HX. Without editor hints, the automatic watcher took **66.1–95.6 µs p95** from file close through a complete client copy. The editor service took **52.4–78.5 µs p99**. Both processes shared logical CPU 14. The watcher used [opt-in shared handles, eager notifications and above-normal listener priority](docs/crates/cli/src/command.md#b16-watcher-options). The default watcher took **103.1–133.8 µs p95**. Including the save, shared handles alone were fastest.

[B15](docs/research/b15/README.md) adds [editor-owned snapshots](crates/cli/README.md#editor-owned-buffers) and incremental line blocks. On an i7-14650HX, a parked service with editor-supplied changes reached **66.1–87.3 µs p95** from file close through the full client copy after a short pause. All nine combinations passed in both orders with one worker and both processes on logical CPU 14. Automatic filesystem refresh took **121.8–154.2 µs p95** on the same CPU.

[B14](docs/research/b14/README.md) adds Windows event waits and an adaptive transport. On the i7-14650HX, [adaptive mode](docs/research/b14/adaptive/README.md) reached **48–73 µs p95** from file close to handler entry after a pause and **68–93 µs p95** through a complete client copy during bursts. The entire first search and copy after a pause took **233–275 µs p95**.

[B13](docs/research/b13/README.md) exposes a [Rust library](crates/cli/README.md) and adds opt-in mailbox IPC. The independent four-worker service reached **68.0 / 82.3 / 90.1 µs p95** after same-file, mixed and resizing edits during bursts on an i7-14650HX. With an idle pause, p95 rose to **277–295 µs**. Timings start after the file closes and end when the client can read the mapped answer.

[B12](docs/research/b12/README.md) adds numbered lines and profiles automatic edits. On an i7-14650HX, the piped 50 MB regex took **25.58 ms** against **77.54 ms** for bgrep, **91.21 ms** for ripgrep 14 and **67.54 ms** for ripgrep 16. The source command uses a public compiler proxy. The four-worker in-process example reached **60–89 µs p95** across three pooled warm edit workloads, while the separate service took **152–176 µs p95**.

[B11](docs/research/b11/README.md) won all four Blood CLI cases by median on an i7-14650HX in two run orders, with fresh processes and application caches disabled. Literal count took **14.99 ms** against bgrep’s **15.64 ms**. Automatic workers cut the default 10,000-file search to **33.06 ms** against **44.06 ms**. The report also covers the optional trigram index and a missed latency target. Hot edits took **79.8 µs median and 167.6 µs p95** with a resident client.

On an i7-14650HX, SpiteGrep B3 counted lines matching `ERROR|WARN` on a 50 MB log in **15.00 ms**. The same one-worker run measured **16.09 ms** for bgrep 0.1.9 and **31.61 ms** for ripgrep 16. The report includes a replication, process overhead and recursive searches of 1,029 source files across three public projects.

B4 adds adaptive SIMD probes. On a 725-file CPython source subset, the one-worker literal count fell from **24.41 ms** with B3 to **22.39 ms**. The [B4 report](docs/research/b4/README.md) includes the repeat, four-worker results and measured Windows startup and read costs.

B5 overlaps traversal with search. With four workers on the CPython subset, SpiteGrep counted the literal query in **10.73 ms** versus **12.36 ms** for bgrep. [B5 results and Windows ETW attribution](docs/research/b5/README.md) include a second shuffle and a redirected-output check.

B6 adds [persistent file sessions](docs/crates/cli/src/session.md) and a native Rust launcher. A warm mapped literal count took **3.71–4.08 ms** on the 50 MB log. Including startup and first touch, reuse overtook streaming on the third alternating count. See the [B6 measurements and startup controls](docs/research/b6/README.md).

[B7](docs/research/b7/README.md) adds persistent source-tree search. Four-worker snapshots of 725 CPython files answered a warm literal count in **0.88–0.99 ms** across two runs. The report separates loading, repeated requests and cleanup and follows long process-exit waits through Windows scheduler traces.

[B8](docs/research/b8/README.md) adds incremental refresh, byte-balanced workers and a local Windows search service. On that CPython subset, a resident Rust client got a repeated count in **0.221 ms** after saving a known file. This uses the optional per-file count cache. Starting a fresh CLI client for the same operation took **5.3–5.6 ms**.

[B9](docs/research/b9/README.md) watches Windows directories and updates cached full-line results after edits. Across 725-file and 3,196-file CPython trees and 6,228 Blood sources, a resident client received full results after an in-place save in **124.5 µs median, 260.3 µs p95**. Replacing a file by rename took **163.1 µs median, 315.6 µs p95**. Timings start after the save and include the full pipe reply for warm queries.

[B10](docs/research/b10/README.md) adds shared-memory delivery. A resident client could read the complete full-line answer **79.75 µs** after an edit to one hot file and **92.55 µs** after rotating edits across four files, at the median. Copying those answers took the medians to 87.4 and 100.6 µs. The report covers tails, growing files, two-file batches and changing query sets.

[B3 results](docs/research/b3/README.md) · [B2 comparison](docs/research/b2/README.md) · [Reproduce the runs](docs/tools/lab/README.md) · [B0 and B1](docs/research/i7-14650hx/README.md) · [B1 disassembly](docs/research/i7-14650hx/paired/asm/index.csv)

</details>

## Try it

Build on Windows x64 with Rust and the MSVC toolchain. The default workspace build needs no external SIMD compilers.

```powershell
cargo build --locked --release
.\target\release\spitegrep.exe -c 'ERROR|WARN' .\app.log
.\target\release\spitegrep.exe -j4 'Result|Option' .\crates
.\target\release\spitegrep.exe 'svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}' .\app.log
```

The [command](docs/crates/cli/src/command.md) respects ignore rules, skips hidden and binary files in recursive searches and accepts multiple paths. Override with `--no-ignore`, `--hidden` and `-a` as needed. The native engine handles ordinary searches. The [rich output path](docs/crates/cli/src/output.md) uses Rust libraries from ripgrep. Snapshot and service APIs retain their byte-oriented behavior.

```powershell
.\target\release\spitegrep.exe -in -g '*.rs' 'todo|fixme' .
.\target\release\spitegrep.exe -t rust --column -C2 'Searcher' crates
.\target\release\spitegrep.exe --json -e 'pub fn' -e 'struct' crates
.\target\release\spitegrep.exe --files --hidden -g '!.git' .
```

See [matching options](docs/crates/cli/src/flags.md) and [file selection](docs/crates/cli/src/paths.md). Directories and large files use automatic parallelism. Use `-j1` for streaming output or `-jN` to set the worker budget. Parallel workers buffer their results before merging. Tree sessions and services also accept `--trigram-index` to filter files on new queries.

For repeated searches on a stable file, send tab-separated commands to a session. PowerShell inserts a tab with `` `t `` inside double quotes.

```powershell
@("count`tERROR|WARN", "count`tWARN", "count`tERROR", "quit") | .\target\release\spitegrep.exe --session .\app.log
```

Mapped sessions hold the file open with read sharing. Send `release` before replacing it, then `reload`. Use `--session --no-mmap` to reopen a changing file per request.

For source trees, add `--tree`. The default snapshot keeps owned bytes and worker threads alive. Use `refresh` to pick up edits or `reload` to rebuild. Both tree commands return length-prefixed data with paths, followed by the total match count. See the [binary pipe protocol](docs/crates/cli/src/session.md).

```powershell
@("count`tResult|Option", "lines`tpub fn", "quit") | .\target\release\spitegrep.exe --session --tree -j4 .\crates
```

## Search directly in PowerShell

Build once in a Windows x64 PowerShell host with the Rust MSVC toolchain. The [module](tools/pwsh/README.md) loads an in-process DLL. Use the same PowerShell runtime to build and run it.

```powershell
./tools/pwsh/build.ps1
Import-Module ./target/embed/SpiteGrep
Invoke-SpiteGrep 'TODO|FIXME' ./crates -Glob '*.rs' -LineNumber
$s = Open-SpiteGrep ./crates
try { Find-SpiteGrep $s 'TODO|FIXME' -Count } finally { Close-SpiteGrep $s }
```

The cmdlet reads the current files and applies ignore rules. The session reuses a watched snapshot. It has [different selection and refresh semantics](crates/cli/README.md). Opening the module or a session has a one-time cost.

## Share a tree across commands

Run the foreground service in one terminal.

```powershell
.\target\release\spitegrep.exe --serve=project -j4 --cache-counts --cache-lines .\crates
```

Use a second terminal for queries and shutdown.

```powershell
$sg = '.\target\release\spitegrep.exe'
& $sg --connect=project -c 'Result|Option'
& $sg --connect=project --changed=cli\src\main.rs -c 'Result|Option'
& $sg --connect=project --stop
```

Each ordinary request checks pending directory notifications. For metadata polling start the service with `--no-watch`. The optional count and full-line caches share 16 MiB by default. Set `--cache-mib=N` to adjust it. Use `--changed` only when you know the single tracked file that changed. Use `--cached` to read the existing snapshot without checking for edits. [Service details and limitations](docs/decisions/0009-watch.md).

## Reuse a shared connection

With the service running, use a persistent client for interactive queries. In PowerShell, this example sends two tab-separated commands and releases the channel.

```powershell
@("lines`tResult|Option", "lines`tpub fn", "quit") | .\target\release\spitegrep.exe --connect=project --shared --session
```

The client refreshes automatically and prints [length-prefixed replies](docs/crates/cli/src/session.md). It holds the service's only connection until quit or EOF. Add `--cache-queries=16` to the server command for a larger working set. The default is eight. Rust clients can [borrow the mapped answer](docs/crates/ipc/src/lib.md) until the next request. Replies over 4 MiB use the pipe.

Replace `--shared` with one of these [client flags](docs/crates/ipc/src/lib.md) to change how the processes wait.

| Flag | Behavior |
|---|---|
| `--park` | Block immediately on paired Windows events. |
| `--adaptive` | Poll briefly during bursts. When waking a parked server, block immediately for its answer. |
| `--mailbox` | Use the original bounded polling and pipe wakeups. |

The polling modes can keep a core busy during continuous queries. Both park when the connection is quiet.

## Embed in Rust

Add `spitegrep = { path = "SpiteGrep/crates/cli" }` to your Cargo dependencies, adjusting the relative checkout path. See the [API guide](crates/cli/README.md) for limits and options.

```rust
let mut search = spitegrep::Searcher::open("src")?;
let mut output = Vec::new();
let matches = search.lines_into("TODO|FIXME", &mut output)?;
let count = search.count("TODO")?;
```

## Project structure

| Path | Content |
|---|---|
| [crates/scan](crates/scan) | CPU selection, adaptive probes and byte classification |
| [crates/engine](crates/engine) | Query planning, verification and streaming |
| [crates/cli](crates/cli) | Library, command, file I/O, tree traversal and ordered parallel search |
| [crates/ipc](crates/ipc) | Windows named pipe listener and client |
| [crates/native](crates/native) | C ABI, static library and DLL |
| [tools/pwsh](tools/pwsh) | PowerShell module and managed binding |
| [tools/bench](tools/bench) | Native Windows process and session benchmarks |
| [tools/lab](tools/lab) | Opt-in benchmark harness and analysis |
| [docs](docs/README.md) | Source mirrors, decisions, research and raw data |
