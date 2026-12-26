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
cargo clippy -p lab --locked --release --all-targets -- -D warnings
cargo test -p lab --locked --release
cargo build -p lab --locked --release
python tools/lab/measure.py
python tools/lab/assembly.py
python tools/lab/summary.py
```

Stop on any error. Close other intensive programs before timing. The scripts overwrite files under target. The summary step needs both b0.csv and b1.csv. It writes two summary CSVs. The assembly step writes the linked entry listings and their index to target/asm. Compare the loop bodies and branch targets. Rebuilds can change addresses.

Use a release build with the target flags shown. This experiment selects the CPU target at build time. It is unsuitable for a portable binary. No install or system power setting change is required.

## B2

Use the reference tool variables and processor selection above. Set HIGHWAY_DIR, ISPC and RUSTFLAGS as for B1. Make llvm-lib available on PATH. The B2 launcher regenerates and checks the B0 log. Use the same order for the reference programs to reproduce the shuffle.

```powershell
cargo fmt --all --check
cargo clippy --workspace --locked --release --all-targets --all-features -- -D warnings
cargo test --workspace --locked --release --all-features
cargo build --locked --release --features native
cargo build --locked --release --features native --example measure
python tools/lab/b2.py "rg15=$rg15" "rg16=$rg16" "blood=$bgrep" "v3=$v3"
python tools/lab/compare.py
python tools/lab/b2.py --verification --skip-memory --out target/b2/verification
python tools/lab/compare.py target/b2/verification --verification
```

Check target/b2 for [raw data](b2.md) and [summaries](compare.md). Verify the programs.csv fingerprints against the expected reference tools. To recalculate statistics from the published CSVs, pass docs/research/b2 to compare.py and docs/research/b2/verification with --verification for the second comparison. No search executable is needed to recompute the statistics.

For ordinary single-file use, start in a clean shell without the lab flags. Run `cargo build --locked --release` for the Rust-only command. Use `cargo test --release --locked` for Rust-only checks. The default workspace selection excludes the external B1 lab.

## B3

Use the B2 toolchain, reference paths and RUSTFLAGS above. Run from a Git checkout with B2 commit 1ee0296 available. The phase script rebuilds B2 in an ignored snapshot and saves the unmodified executable. In the published comparison the saved B2 binary came directly from the previous run. Use that artifact if available or copy the unmodified rebuild as below. Local rebuilds may have different SHA-256 digests.

```powershell
git clone --depth 1 --branch 16.0.0 https://github.com/BurntSushi/ripgrep.git target/rg-src
git clone --depth 1 --branch v3.14.0 https://github.com/python/cpython.git target/cpython
python tools/lab/phases.py
Copy-Item target/b3/original.exe target/b3/b2.exe
cargo build --locked --release --features native
$paths = @('--blood', $bgrep, '--rg16', $rg16, '--rust', 'target/rg-src', '--cpp', $env:HIGHWAY_DIR, '--python', 'target/cpython')
python tools/lab/b3.py --sweep
python tools/lab/b3.py @paths
python tools/lab/b3.py @paths --repeat
python tools/lab/results.py
```

The pinned tree commits must be present in their respective checkouts. These experiments target the recorded CPU topology with SPITE_CPU=8 and four P-cores at 8, 10, 12 and 14. The launcher and analysis use that layout. Source trees appear under target/b3/trees. Store fresh material in an empty target/b3 directory. Run `python tools/lab/results.py docs/research/b3` to recheck the archived rounds without rebuilding any executable. This rewrites summary.csv with the same statistics.

For the original B2 CLI timings, use a separate checkout at 1ee0296. Later releases explicitly select the B2 strategies in the B2 harness but share the newer CLI.

## B4

Use the B3 source checkouts, reference executable paths, native tools, CPU layout, RUSTFLAGS and `$paths` array above. Preserve a copy of B3 as target/b4/b3.exe before rebuilding. To create a separate comparison build, run these commands from the repository root with B3 history available.

```powershell
New-Item -Type Directory -Force target/b4
git archive --format=zip -o target/b4/source.zip eece6fd
Expand-Archive target/b4/source.zip target/b4/source
cargo build --manifest-path target/b4/source/Cargo.toml --target-dir target/b4/previous --release --locked --features native
Copy-Item target/b4/previous/release/spitegrep.exe target/b4/b3.exe
cargo fmt --all --check
cargo clippy --workspace --locked --release --all-targets --all-features -- -D warnings
cargo test --workspace --release --locked --all-features
cargo build --release --locked --features native
cargo build -p spitegrep --release --locked --features native --examples
python tools/lab/windows.py
python tools/lab/b4.py @paths
python tools/lab/b4.py @paths --repeat
python tools/lab/b4.py @paths --checks
python tools/lab/b4stats.py
```

Use an empty target/b4 for a new run. The recorded B3 binary is the original measured image. Fresh builds can have different hashes. The Windows launcher regenerates the log, checks the expected results and profiles stable warm input. The process launcher verifies the pinned trees and uses the B3 oracle. The workspace test step builds the probes example with the test profile's panic settings. Leave that binary in place for the checks step, which writes probes.csv. An earlier resident-only pass is archived separately as initial.csv. Recompute the two summary files from archived rounds with `python tools/lab/b4stats.py docs/research/b4`.

## B5

Use the same native build environment, CPU layout, source checkouts, reference executables and `$paths` array as B3. Use an empty target/b5. Preserve the original B4 command and instrumented entry example as target/b5/b4.exe and target/b5/entry.exe. To rebuild these controls in isolation from Git history, use the following commands. Rebuild hashes can differ.

```powershell
New-Item -ItemType Directory -Force target/b5
git archive --format=zip -o target/b5/source.zip 9d7af7e
Expand-Archive target/b5/source.zip target/b5/source
cargo build --manifest-path target/b5/source/Cargo.toml --target-dir target/b5/previous --release --locked --features native -p spitegrep --bin spitegrep --example entry
Copy-Item target/b5/previous/release/spitegrep.exe target/b5/b4.exe
Copy-Item target/b5/previous/release/examples/entry.exe target/b5/entry.exe
python tools/lab/baseline.py
```

### Kernel trace

Install the Windows Performance Toolkit and Debugging Tools for Windows in the standard Windows Kits 10 locations. Use the x64 kit and a shell with xperf on PATH. Close other trace sessions before capturing. The controller requests Windows elevation for the kernel logger and automatically stops its own session. The benchmark remains under the normal account. Use stable files. The ETL and dumps include unrelated system activity and must stay local.

```powershell
python tools/lab/trace_run.py
$t = (Resolve-Path target/b5/trace).Path
xperf -i "$t/kernel.etl" -o "$t/stats.txt" -a tracestats
$env:_NT_SYMCACHE_PATH = "$t/cache"
$env:_NT_SYMBOL_PATH = "$t/symbols"
New-Item -ItemType Directory -Force "$t/cache","$t/symbols"
xperf -merge "$t/kernel.etl" "$t/merged.etl"
$kit = [Environment]::GetFolderPath('ProgramFilesX86')
foreach ($name in 'ntoskrnl.exe','ntdll.dll','kernelbase.dll','drivers\fltmgr.sys','drivers\ntfs.sys') {
    & "$kit\Windows Kits\10\Debuggers\x64\symchk.exe" "$env:windir\System32\$name" /s "srv*$env:_NT_SYMBOL_PATH*https://msdl.microsoft.com/download/symbols"
}
xperf -i "$t/merged.etl" -symbols -o "$t/resolved.csv" -a dumper
clang++ -std=c++17 -O2 tools/lab/native/clock.cc -o target/b5/clock.exe -ladvapi32
python tools/lab/etw.py
```

Use `--extension NAME.dll` on the last command to track a particular local module. The recorded run selected one desktop customization module. The parser targets English xperf output and the B4 image. Verify module symbols and event loss before interpreting sampled stacks. Only the derived phases.csv is needed for the public summary.

### Competitive timings

Run after the kernel logger stops. Keep the same binaries across all stages.

```powershell
cargo fmt --all --check
cargo clippy --workspace --locked --release --all-targets --all-features -- -D warnings
cargo test --release --workspace --locked --all-features
cargo build --release --locked --features native
python tools/lab/b5.py @paths
python tools/lab/b5.py @paths --stage other
python tools/lab/b5.py @paths --stage repeat
python tools/lab/b5.py @paths --stage redirect
python tools/lab/b5stats.py
```

To verify the archived aggregates independently of the capture tools, use `python tools/lab/b5stats.py docs/research/b5`. It recalculates summary.csv and trace.csv. Raw ETL processing requires a new local capture.
