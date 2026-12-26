# SpiteGrep

An experimental Rust search command for a single LF-delimited file or stdin. Archmage handles SIMD filtering by default. ISPC and Google Highway are optional comparison backends.

On an i7-14650HX, SpiteGrep counted matches for a service and latency regex on a 50 MB log in **18.92 ms**. The same run measured **57.52 ms** for ripgrep 16 and **67.29 ms** for bgrep 0.1.9. On the log-level query, SpiteGrep and bgrep were effectively tied. These are warm-file medians on one logical processor.

[Read the B2 comparison](docs/research/b2/README.md) · [Reproduce the runs](docs/tools/lab/README.md) · [B0 and B1](docs/research/i7-14650hx/README.md) · [B1 disassembly](docs/research/i7-14650hx/paired/asm/index.csv)

## Try it

Build on Windows x64 with Rust and the MSVC toolchain. The default workspace build needs no external SIMD compilers.

```powershell
cargo build --locked --release
.\target\release\spitegrep.exe -c 'ERROR|WARN' .\app.log
.\target\release\spitegrep.exe 'svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}' .\app.log
```

The [command](docs/crates/cli/src/main.md) writes each matching line once. It uses the Rust bytes regex engine for patterns without a specialized search plan. Directory traversal and parallel search are outside the current scope.

## Project structure

| Path | Content |
|---|---|
| [crates/scan](crates/scan) | CPU selection and paired-byte classification |
| [crates/engine](crates/engine) | Query planning, verification and streaming |
| [crates/cli](crates/cli) | Single-file command and output |
| [tools/lab](tools/lab) | Opt-in benchmark harness and analysis |
| [docs](docs/README.md) | Source mirrors, decisions, research and raw data |
