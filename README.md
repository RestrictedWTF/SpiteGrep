# SpiteGrep

Rust text search research. The workspace contains an executable benchmark lab. The search CLI is planned for B3.

**First result on an i7-14650HX.** Rust intrinsics, Archmage and Fearless SIMD produced the same normalized instruction listings for all four original kernels. ISPC generated native byte masks. The largest difference in the 1 MiB count tests appeared when comparing adjacent bytes. Changing how Rust presents overlapping windows changed the generated loop.

[Read the benchmark report](docs/research/i7-14650hx/README.md) · [Compare disassembly](docs/research/i7-14650hx/paired/asm/index.csv) · [Reproduce the runs](docs/tools/lab/README.md)

## Project structure

| Path | Content |
|---|---|
| [tools/lab](tools/lab) | Rust harness, native backends, B0 process driver and analysis tools |
| [docs/tools/lab](docs/tools/lab) | Source mirrors and contracts |
| [docs/decisions](docs/decisions) | Architecture decisions |
| [docs/planning](docs/planning) | Implementation sequence |
| [docs/research](docs/research) | Measurements, raw samples, tool fingerprints and instruction listings |

The current lab targets Windows x64 with x86-64-v3, AES and PCLMUL. It uses the MSVC linker, Rust, Python, LLVM, ISPC and Google Highway. Keep the data generation, tool selection and processor affinity consistent when comparing results.

B0 times existing command-line searches. B1 times preloaded byte operations. Kernel throughput does not measure regex matching or file search speed.
