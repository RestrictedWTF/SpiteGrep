# SpiteGrep

An experimental Rust search command for LF-delimited files, source trees and stdin on Windows x64. Archmage handles SIMD filtering by default. ISPC and Google Highway are optional comparison backends.

On an i7-14650HX, SpiteGrep B3 counted lines matching `ERROR|WARN` on a 50 MB log in **15.00 ms**. The same one-worker run measured **16.09 ms** for bgrep 0.1.9 and **31.61 ms** for ripgrep 16. The report includes a replication, process overhead and recursive searches of 1,029 source files across three public projects.

B4 adds adaptive SIMD probes. On a 725-file CPython source subset, the one-worker literal count fell from **24.41 ms** with B3 to **22.39 ms**. The [B4 report](docs/research/b4/README.md) includes the repeat, four-worker results and measured Windows startup and read costs.

B5 overlaps traversal with search. With four workers on the CPython subset, SpiteGrep counted the literal query in **10.73 ms** versus **12.36 ms** for bgrep. [B5 results and Windows ETW attribution](docs/research/b5/README.md) include a second shuffle and a redirected-output check.

[B3 results](docs/research/b3/README.md) · [B2 comparison](docs/research/b2/README.md) · [Reproduce the runs](docs/tools/lab/README.md) · [B0 and B1](docs/research/i7-14650hx/README.md) · [B1 disassembly](docs/research/i7-14650hx/paired/asm/index.csv)

## Try it

Build on Windows x64 with Rust and the MSVC toolchain. The default workspace build needs no external SIMD compilers.

```powershell
cargo build --locked --release
.\target\release\spitegrep.exe -c 'ERROR|WARN' .\app.log
.\target\release\spitegrep.exe -j4 'Result|Option' .\crates
.\target\release\spitegrep.exe 'svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}' .\app.log
```

The [command](docs/crates/cli/src/main.md) writes each matching line once. It uses the Rust bytes regex engine for patterns without a specialized search plan. Directory searches skip dot entries and reparse points. Ignore files and binary detection are unsupported. Use the default single worker to stream output, or opt into ordered parallel search with `-jN`. Each worker buffers its results before merging.

## Project structure

| Path | Content |
|---|---|
| [crates/scan](crates/scan) | CPU selection, adaptive probes and byte classification |
| [crates/engine](crates/engine) | Query planning, verification and streaming |
| [crates/cli](crates/cli) | Command, file I/O, tree traversal and ordered parallel search |
| [tools/lab](tools/lab) | Opt-in benchmark harness and analysis |
| [docs](docs/README.md) | Source mirrors, decisions, research and raw data |
