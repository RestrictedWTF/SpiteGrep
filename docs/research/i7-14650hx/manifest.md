# Run manifest

26 December 2026. Windows 10 Pro build 19045, Intel Core i7-14650HX, 8 performance cores, 8 efficiency cores, 24 logical processors. Windows High performance power plan. Group 0 logical processor 8, efficiency class 1, sibling 9. The lab checks the topology and uses a one-bit affinity mask. The sibling and system background work were not isolated.

Rust 1.100.1 (20ddd0171, LLVM 23.1.5), x86_64-pc-windows-msvc. Archmage 0.9.33, Fearless SIMD 1.4.0, memchr 2.8.4. Clang++ and llvm-objdump 23.1.6, [Highway 1.4.0](https://github.com/google/highway/tree/2607d3b5b0113992fe84d3848859eae13b3b52c1), [ISPC 1.32.0](https://github.com/ispc/ispc/releases/tag/v1.32.0) with LLVM 23.1.2. Python 3.14.8. See [build options](../../../tools/lab/build.rs) and [instructions](../../tools/lab/README.md).

## SHA-256 fingerprints

| Artifact | SHA-256 |
|---|---|
| Local rg 15.2.0, revision e89fff89ac | `14231169855ec5205cf5a1b6f1db358ff4aed4247c86b69ce8aae647c77f6680` |
| [rg 16.0.0 Windows MSVC](https://github.com/BurntSushi/ripgrep/releases/tag/16.0.0), also control | `a140ac0ec5346e6aa59e13bdb09f001237632bafcede54c13b885e08efcecf64` |
| rg 16.0.0 built from [669cb4c7](https://github.com/BurntSushi/ripgrep/tree/669cb4c755db20b26c3af3d923c042ae224c7496), v3 and PCRE2 | `ddba321093475985f057b04ce24e31c7ea37e6c45bed90c011d0132bad60316e` |
| [bgrep 0.1.9 Windows x64](https://anoma.ly/release/bgrep/files/29273ae076bcbbf5a9d82dd2301fdd87c18a39e2429a71e727b3a8647c03f4d2/bgrep-0.1.9-windows-x64.zip) | `f5dd37d1c3601b61795e2a893f1afc305f95704cb451cdfb28e019fb2210b777` |
| Input, 50,347,177 bytes | `5cd8bb327d8124c941add4ff761722957628528ea7ac02b142b62b2ff62663a4` |
| L output, 50,029 lines, 5,069,895 bytes | `f1f77fcaf3e1e137126f21f6188f1de7911b8ffc7a189c447d7c79f08e3b5f6a` |
| R output, 28,166 lines, 2,835,982 bytes | `ddf22ccd0ed11ebbf06c36470c816a7ebd2d9a10dd953b90d7ec583e90e2e0d5` |
| B1 initial executable at a55c5ee | `df22384a1f694047119c4f91160c0cf3f8f53544697ce5b754aa77cf34efafcc` |
| B1 paired-slice executable | `12cb02bfa194a3c58741dd76dd7eefe85b580cd4b4126c3143531b0612d09d10` |

Tool fingerprints identify the executable after extraction. PCRE2 support was compiled into the matched build. The commands use the default regex engine. B0 uses the packaged Windows bgrep CLI. Its compiler release and platform differ from the historical Linux benchmark. Compare the tools within this run only.

Raw data includes warmups, slot order, round number and duration. B0 records bytes and output digests. B1 records iterations and input bytes per call. No binaries or full log are tracked. No hardware performance counters were collected.
