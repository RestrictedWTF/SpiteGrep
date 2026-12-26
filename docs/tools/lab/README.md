# Reproduce the lab

Use PowerShell on Windows x64, an x86-64-v3 CPU with AES and PCLMUL, the MSVC linker and Windows SDK. Use CPython 3.14, Rust 1.100.1, LLVM 23.1.6 and ISPC 1.32.0. Run from the workspace root. Put clang++, llvm-objdump and ispc on PATH, or set ISPC to the compiler's absolute path. Use an empty target directory for the first build.

## Reference tools

Supply the Windows x64 executables listed in the [run manifest](../../research/i7-14650hx/manifest.md). Use absolute paths. For the matched build, check out ripgrep 16.0.0 and run `cargo build --locked --release --bin rg --features pcre2` in that checkout with `RUSTFLAGS=-C target-cpu=x86-64-v3`. Return to the SpiteGrep root. Set the four executable path variables below before running. The control intentionally repeats the same binary.

```powershell
$env:SPITE_CPU = '8'
python tools/lab/baseline.py "rg15=$rg15" "rg16=$rg16" "blood=$bgrep" "control=$rg16" "v3=$v3"
```

CPU 8 was valid on the recorded machine. Run `python tools/lab/host.py` without the override to inspect another system. Run `python tools/lab/baseline.py` without arms to create only the corpus. The harness creates target/log50m.txt. Both expected output digests must match the manifest.

## B1

```powershell
git clone --depth 1 --branch 1.4.0 https://github.com/google/highway.git target/highway
$env:HIGHWAY_DIR = (Resolve-Path target/highway).Path
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo fmt --all --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
cargo build --locked --release
python tools/lab/measure.py
python tools/lab/assembly.py
python tools/lab/summary.py
```

Stop on any error. Close other intensive programs before timing. The scripts overwrite files under target. The summary step needs both b0.csv and b1.csv. It writes two summary CSVs. The assembly step writes the linked entry listings and their index to target/asm. Compare the loop bodies and branch targets. Rebuilds can change addresses.

Use a release build with the target flags shown. This experiment selects the CPU target at build time. It is unsuitable for a portable binary. No install or system power setting change is required.
