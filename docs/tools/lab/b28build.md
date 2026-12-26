# Generate and consume a Rust profile

[Build script](../../../tools/lab/b28build.ps1) · [Training](b28train.md) · [Commands](README.md#b28)

Build a control, an instrumented executable and a profile-guided candidate using the explicit Windows MSVC target, native comparison features and x86-64-v3 flags. Pass the counters directory to rustc and use LLVM's per-module merging. Merge raw data with llvm-profdata and print the profile census before compiling the candidate. The control goes through the same target-specific Cargo invocation. No change to workspace defaults.

Use an unused directory with a path containing no spaces. The script rejects an existing counters directory to prevent accidental reuse. Raw counters, profiles and binaries stay local. Build hashes can differ across toolchains, target directories, linkers and timestamps.
