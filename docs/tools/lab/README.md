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

## B6

Use the B1 native build environment above. Preserve the native B5 command from `c7f9962` at `target/b6/b5.exe`. Supply `$bgrep` and `$rg16` as in B0. Compare the [program hashes](../../research/b6/programs.csv). The initial measurements used the launcher at `f071d5c`. The final launcher adds the series command and uses the same search and startup timing boundaries. Run in an ordinary PowerShell session with tracing off.

```powershell
cargo build --release --locked --features native
cargo build --release --locked --features native -p spitegrep --example entry
cargo build --release --locked -p bench
python tools/lab/b6.py prepare
$launch = 'target/release/launch.exe'
$b6 = 'target/release/spitegrep.exe'
$b5 = 'target/b6/b5.exe'
foreach ($seed in 601,602) {
    & $launch 8 40 $seed search $b5 $b6 $bgrep $rg16 | Set-Content -Encoding ascii "target/b6/search$seed.csv"
    if ($LASTEXITCODE) { throw 'search failed' }
}
& $launch 8 80 603 series $b6 | Set-Content -Encoding ascii target/b6/series.csv
if ($LASTEXITCODE) { throw 'series failed' }
```

The [fixture script](b6.md) generates `target/log50m.txt`, `L.expected` and `R.expected` under the lab paths and two identical entry copies. Keep these files unchanged for the duration of the tests. CPU 8 is local to the recorded machine.

### Optional module and launcher controls

These controls require an installed desktop customization tool with per-app exclusions and a known DLL name. Skip them on other systems. The benchmark reads the observed state and never edits the exclusion list. Use the tool's settings to preserve all existing entries and change only the specified benchmark path. Always restore the original list when finished. The [archived results](../../research/b6/README.md) can be analyzed without changing settings.

```powershell
$left = (Resolve-Path target/b6/left/entry.exe).Path
$right = (Resolve-Path target/b6/right/entry.exe).Path
function Measure-StartupPair ($phase, $seed, $moduleName) {
    & $launch 8 100 $seed startup $left $right $moduleName | Set-Content -Encoding ascii "target/b6/$phase.csv"
    if ($LASTEXITCODE) { throw 'startup failed' }
    Import-Csv "target/b6/$phase.csv" | Group-Object arm,present
}
```

Set `$moduleName` to the DLL filename. Run `Measure-StartupPair before 101 $moduleName` with both copies enabled. Exclude only `$left` and run `Measure-StartupPair left 102 $moduleName`. Swap the exclusion to `$right` and run `Measure-StartupPair right 103 $moduleName`. Restore the original settings and run `Measure-StartupPair after 104 $moduleName`. Confirm 105 launches per side with the expected presence flag in each phase. Use the original settings for all searches and for `python tools/lab/b6.py control --module $moduleName`.

Run `python tools/lab/b6stats.py` to validate all local samples and generate aggregates. For an independent check of the published data alone, run `python tools/lab/b6stats.py docs/research/b6`. This recalculates summary.csv, startup.csv, launcher.csv and crossover.csv.

## B7

Use the same Windows toolchain, CPU layout and release environment as B5. Preserve the native B6 `entry.exe` from `e474477` in `target/b7/entry.exe`. Use the existing B5 fixtures under `target/b5/trees` and B0 log. If needed, create the log with `python tools/lab/baseline.py` and run the B5 fixture generator with the three source checkouts. The B7 verifier checks each source tree against the archived B5 digest. The probe and launcher require Windows x64.

```powershell
cargo build --release --locked --features native
cargo build --release --locked --features native -p spitegrep --example touch
cargo build --release --locked -p bench
python tools/lab/b7.py
python -c "import sys,subprocess as sp;sys.path.insert(0,'tools/lab');from host import affinity
with affinity(8),open('target/b7/touch.csv','wb') as f:sp.run(['target/release/examples/touch.exe'],stdout=f,check=True)"
foreach ($seed in 701,702) {
    & target/release/launch.exe 8 500 $seed tail target/b7/entry.exe | Set-Content -Encoding ascii "target/b7/tail$seed.csv"
    if ($LASTEXITCODE) { throw 'tail run failed' }
}
$ErrorActionPreference='Stop'
foreach($row in @(@('python','8',711),@('python','8,10,12,14',712),@('rust','8,10,12,14',713),@('cpp','8,10,12,14',714),@('python','8,10,12,14',715))) {
    $name,$cpus,$seed=$row
    & target/release/launch.exe $cpus 40 $seed tree target/release/spitegrep.exe $name | Set-Content -Encoding ascii "target/b7/tree$seed.csv"
    if ($LASTEXITCODE) { throw "tree run $seed failed" }
    Write-Output "$seed $((Get-Content target/b7/tree$seed.csv).Count)"
}
```

Use an ordinary shell for the measured programs. Keep the logger off for those runs. For the separate scheduler diagnostics install the Windows Performance Toolkit, use the B5 clock helper and prepare B5's local kernel symbols as above. Start each trace in a fresh directory. The controller requests elevation for the logger. Raw traces contain system-wide activity and stay local.

```powershell
.\tools\lab\tail.ps1
python tools/lab/tail.py
$env:_NT_SYMCACHE_PATH = (Resolve-Path target/b5/trace/cache).Path
$env:_NT_SYMBOL_PATH = (Resolve-Path target/b5/trace/symbols).Path
.\tools\lab\tail.ps1 -Stacks
python tools/lab/tail.py --driver nvpcf.sys
python tools/lab/b7stats.py
```

The driver argument identifies the module to classify on the recorded machine. It never changes the driver. Check event loss, symbol resolution, clock alignment and the validity of the relevant events on a different host. Use `python tools/lab/b7stats.py docs/research/b7` to recalculate the published summaries without new traces or benchmarks.

## B8

Use the B7 native build environment above. Preserve the B7 `spitegrep.exe` at `target/b8/b7.exe` from `60377bd`. Prepare the original B5 CPython tree under `target/b5/trees/python`. From the repository root, run the following commands in an ordinary shell with tracing off. The edit benchmark needs a **disposable physical copy**. Let the Python script create it. Never redirect the generated tree to a checkout.

```powershell
cargo build --release --locked --features native -p spitegrep -p bench
python tools/lab/b8.py
if ($LASTEXITCODE) { throw 'fixture error' }
$ErrorActionPreference='Stop'
foreach ($seed in 811,812,813) {
    $cpus=if($seed -eq 812){'8'}else{'8,10,12,14'}
    & target/release/launch.exe $cpus 80 $seed edit target/b8/b7.exe target/release/spitegrep.exe | Set-Content -Encoding ascii "target/b8/edit$seed.csv"
    if($LASTEXITCODE){throw "edit $seed failed"}
    Write-Output "$seed $((Get-Content target/b8/edit$seed.csv).Count)"
}
& target/release/launch.exe 8,10,12,14 200 814 burst target/release/spitegrep.exe | Set-Content -Encoding ascii target/b8/burst.csv
if ($LASTEXITCODE) { throw 'burst failed' }
python -c "import sys;sys.path.insert(0,'tools/lab');import b8;print(len(b8.verify()))"
python tools/lab/b8stats.py
```

Keep target/b8/python idle during the tests. Each run alternates two equal-size versions and restores the original generated file on normal completion. The final verification should report 725 files. The Rust launcher prints the two worker layouts on stderr and writes only timings and receipts on stdout. The burst order is fixed. Use `python tools/lab/b8stats.py docs/research/b8` to reproduce summaries from the archived CSVs without launching services or touching a source tree.

## B9

Use the B8 native environment, including `RUSTFLAGS=-C target-cpu=x86-64-v3`, the original B5 CPython tree and a checkout containing CPython revision `ebf955df7a89ed0c7968f79faec1de49f61ed7cb`. Preserve the B8 native executable built at `33b9c71` as `target/b9/b8.exe` before building B9. Run from the repository root. Use a private local target directory with no junctions or linked source files.

```powershell
New-Item -ItemType Directory -Force target/b9 | Out-Null
curl.exe -fsSL --retry 2 -o target/b9/blood.zip https://codeload.github.com/anomalyco/blood/zip/103c292fdff467dcdb331371a9d7494658125627
if ($LASTEXITCODE) { throw 'archive' }
cargo build --release --locked --features native -p spitegrep -p bench
if ($LASTEXITCODE) { throw 'build' }
python tools/lab/b9.py target/cpython
if ($LASTEXITCODE) { throw 'fixture' }
python tools/lab/b9stats.py run
if ($LASTEXITCODE) { throw 'measurement' }
```

Compare target/b9/fixtures.csv with the [reference](../../research/b9/fixtures.csv) before comparing performance. Keep these generated trees idle during the run. The [runner](b9stats.md) checks the restored trees after the last service exits. To analyze the archived samples without starting a service, run `python tools/lab/b9stats.py docs/research/b9`. To run one arm after fixture preparation, use `target/release/launch.exe 8,10,12,14 600 911 watch target/release/spitegrep.exe cpython watch`.

## B10

Use the B9 native environment and prepare the three B9 trees first. Preserve two native release builds of spitegrep.exe from separate checkouts. Place the B9 build from `3b99e44` at `target/b10/spitegrep.exe` and the page-rounded control from `132cdea` at `target/b10/page.exe`. See [binary identities](../../research/b10/programs.csv). Run from the final revision in an ordinary shell. Keep the generated trees idle. The script creates physical copies, edits only these copies and verifies restoration.

```powershell
cargo build --release --locked --features native -p spitegrep -p bench
if ($LASTEXITCODE) { throw 'build' }
python tools/lab/b10.py
if ($LASTEXITCODE) { throw 'fixtures' }
python tools/lab/b10stats.py run
if ($LASTEXITCODE) { throw 'delivery' }
```

Compare target/b10/fixtures.csv with the [archived manifest](../../research/b10/fixtures.csv) before comparing timings. One current shared arm needs only the B10 build and prepared inputs. Run `target/release/launch.exe 8,10,12,14 360 1011 delivery target/release/spitegrep.exe cpython shared mixed` followed by `python tools/lab/b10.py verify`. To regenerate the analysis from the archived CSV files, run `python tools/lab/b10stats.py docs/research/b10`.

## B11

Prepare the three B10 fixtures as above. Copy a preserved native release CLI from `d6bebfe` into `target/b11/spitegrep.exe`. Set `$bg` to the full path of the packaged Windows bgrep 0.1.9 executable. Use the same Windows native environment, `RUSTFLAGS=-C target-cpu=x86-64-v3`, ISPC and Highway as B10. The runner expects CPU 8 for the serial trials and CPUs 8, 10, 12 and 14 for the service. Leave default tree commands unrestricted.

```powershell
cargo build --release --locked --features native -p spitegrep -p bench
if ($LASTEXITCODE) { throw 'build' }
python tools/lab/b11.py $bg
if ($LASTEXITCODE) { throw 'fresh commands' }
python tools/lab/b11stats.py run
if ($LASTEXITCODE) { throw 'service' }
python tools/lab/b11stats.py colocated
if ($LASTEXITCODE) { throw 'scheduling control' }
python tools/lab/b11cuts.py
if ($LASTEXITCODE) { throw 'resize audit' }
```

The [fresh suite](b11.md) creates or checks generated inputs and records SHA-256 digests. The [service suite](b11stats.md) checks the same binaries, edits disposable B10 trees and verifies restoration. Avoid concurrent changes to these fixtures. Use `python tools/lab/b11stats.py docs/research/b11` to regenerate both summaries offline. See [results](../../research/b11/README.md).

## B12

Prepare the B10 fixtures and use the B11 native environment including `RUSTFLAGS=-C target-cpu=x86-64-v3`. Put the B11 native CLI from `cd8cde0` at `target/b12/spitegrep.exe`. Set `$bg`, `$rg14` and `$rg16` to the absolute paths of the Windows x64 binaries in the [manifest](../../research/b12/programs.csv). The ripgrep builds are the official [14.1.0](https://github.com/BurntSushi/ripgrep/releases/tag/14.1.0) and [16.0.0](https://github.com/BurntSushi/ripgrep/releases/tag/16.0.0) MSVC archives.

Download the [pinned upstream receipt](https://raw.githubusercontent.com/anomalyco/blood-benchmarks/a093f1b164ce82a11b5e2d418816631dace3a19e/results/v0.0.17/cli-suite.json) to `target/b12/receipt.json` and the [public compiler proxy](https://codeload.github.com/anomalyco/blood/zip/2d107f137191b2c89b36998034017627a48fbf34) to `target/b12/source.zip`. Use the commit URL to preserve the archive prefix. Keep only generated inputs in `target/b12/compiler` and `target/b12/tree`. Run from the repository root with Python 3.11 or newer.

```powershell
cargo build --release --locked -p spitegrep -p bench --features native,phases
if ($LASTEXITCODE) { throw 'profile build' }
Copy-Item target/release/spitegrep.exe target/b12/profile.exe
cargo build --release --locked -p spitegrep -p bench --features native
if ($LASTEXITCODE) { throw 'release build' }
python tools/lab/b12.py $bg $rg14 $rg16
if ($LASTEXITCODE) { throw 'fresh processes' }
python tools/lab/b12service.py
if ($LASTEXITCODE) { throw 'service trials' }
python tools/lab/b12stats.py target/b12
if ($LASTEXITCODE) { throw 'summary' }
```

The [CLI suite](b12.md) records program digests. The [service suite](b12service.md) verifies them and writes only to disposable fixture copies and local trace files. Run sequentially on an idle host. Regenerate the archived summaries with `python tools/lab/b12stats.py docs/research/b12`. See the [report](../../research/b12/README.md).

After the main B12 series run the [local control](b12local.md) and the [literal replication](b12literal.md) sequentially.

```powershell
cargo build --release --locked -p spitegrep --features native --example local
if ($LASTEXITCODE) { throw 'example build' }
python tools/lab/b12local.py run
if ($LASTEXITCODE) { throw 'local control' }
python tools/lab/b12literal.py run $bg
if ($LASTEXITCODE) { throw 'literal replication' }
```

Use `python tools/lab/b12local.py docs/research/b12` and `python tools/lab/b12literal.py docs/research/b12` for offline reanalysis.

## B13

Use the same native environment, Windows host settings and verified disposable B10 trees as B12. Run sequentially from the repository root. Create `target/b13/initial`. Build the native command from `c48419e` and `9963eab` in separate clean checkouts with `cargo build --release --locked -p spitegrep --features native`. Copy their executables to `target/b13/spitegrep.exe` and `target/b13/initial/spitegrep.exe` respectively. Compare artifact identities with [programs.csv](../../research/b13/programs.csv). The runner records fresh digests.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release --locked -p spitegrep --features native,phases
if ($LASTEXITCODE) { throw 'profile build' }
Copy-Item target/release/spitegrep.exe target/b13/profile.exe
cargo build --release --locked -p spitegrep --features native -p bench
if ($LASTEXITCODE) { throw 'release build' }
cargo build --release --locked -p spitegrep --features native --example local
if ($LASTEXITCODE) { throw 'library build' }
python tools/lab/b13.py run
if ($LASTEXITCODE) { throw 'measurement' }
```

The [driver](b13.md) writes to `target/b13`. To revalidate the archived data and regenerate summaries without running executables, run `python tools/lab/b13.py docs/research/b13` and `python tools/lab/b13.py docs/research/b13/initial`.

## B14

Use the B13 native environment including ISPC and HIGHWAY_DIR, the same Windows x64 host topology and the prepared B10 fixtures. In a separate checkout of `8ac3712`, build `spitegrep` with `--release --locked --features native` and separately with `--features native,phases`. Preserve the binaries in the current workspace as `target/b14/spitegrep.exe` and `target/b14/b13-profile.exe`. Set `RUSTFLAGS=-C target-cpu=x86-64-v3` in both workspaces.

```powershell
cargo build --release --locked -p spitegrep -p bench --features native,phases
if ($LASTEXITCODE) { throw 'profile build' }
Copy-Item target/release/spitegrep.exe target/b14/profile.exe
cargo build --release --locked -p spitegrep -p bench --features native
if ($LASTEXITCODE) { throw 'native build' }
python tools/lab/b14.py run
if ($LASTEXITCODE) { throw 'service comparison' }
python tools/lab/b14cpu.py
if ($LASTEXITCODE) { throw 'quiet CPU samples' }
```

Run sequentially from the root on a quiet host. The [service driver](b14.md) and [idle check](b14cpu.md) write to `target/b14`. Run `python tools/lab/b14.py docs/research/b14` to audit the archived samples and regenerate latency summaries.

The original event comparison used commit `23e9ace`. To reproduce the adaptive follow-up on the final B14 sources, repeat the build steps above, then run `python tools/lab/b14.py adaptive` and `python tools/lab/b14cpu.py adaptive`. The latter checks the executable against the adaptive manifest. Use `python tools/lab/b14.py docs/research/b14/adaptive` for offline reanalysis.

## B15

Prepare the B10 fixtures, B14 toolchain, `ISPC`, `HIGHWAY_DIR` and `$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'`. Build the previous native release from `bae031a` in a separate checkout with the same flags. Copy its `target/release/spitegrep.exe` into `target/b15/spitegrep.exe` in this checkout. Use the i7 topology in [the matrix](b15.md). Run sequentially from the repository root. No other process should modify the fixtures.

```powershell
cargo build --release --locked -p spitegrep -p bench --features native,phases
if ($LASTEXITCODE) { throw 'profile build' }
Copy-Item target/release/spitegrep.exe target/b15/newprofile.exe
cargo build --release --locked -p spitegrep -p bench --features native
if ($LASTEXITCODE) { throw 'release build' }
python tools/lab/b15.py run
if ($LASTEXITCODE) { throw 'B15 measurement' }
```

Outputs go to `target/b15`. Use `python tools/lab/b15.py docs/research/b15` from the root with Python 3.11 or later for offline validation and summary regeneration. Use `cells.csv` for full post-idle latency and `ownership.csv` for phase means selected by that end point.

## B16

Use the B15 native toolchain, B10 fixtures, Windows topology and `$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'`. Build the B15 native release from `2b8a572` separately. Place its `spitegrep.exe` at `target/b16/spitegrep.exe`. Run from the workspace root on a quiet host. Keep other programs away from the fixtures.

```powershell
cargo build --release --locked -p spitegrep -p bench --features native,phases
if ($LASTEXITCODE) { throw 'profile build' }
Copy-Item target/release/spitegrep.exe target/b16/profile.exe
cargo build --release --locked -p spitegrep -p bench --features native
if ($LASTEXITCODE) { throw 'release build' }
python tools/lab/b16.py run
if ($LASTEXITCODE) { throw 'B16 measurement' }
```

[The runner](b16.md) writes to `target/b16`. Use `python tools/lab/b16.py docs/research/b16` to regenerate all summary tables from the archived samples. The full-copy percentiles in `cells.csv` include all measured rows.

## B17

Use the [B16](#b16) native toolchain, fixtures and affinity on the same machine. Build the native B16 release from `bcbd6f9` separately and put its `spitegrep.exe` in `target/b17/spitegrep.exe`. Use the B16 release SHA-256 in [programs.csv](../../research/b17/programs.csv) to check a retained copy. Leave the fixture directory alone while running the matrix.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release --locked -p spitegrep -p bench --features native
if ($LASTEXITCODE) { throw 'release build' }
python tools/lab/b17.py run
if ($LASTEXITCODE) { throw 'B17 measurement' }
```

[The runner](b17.md) writes into `target/b17`. Run `python tools/lab/b17.py docs/research/b17` from the project root with Python 3.11 or later to check the archived rows and rebuild the summaries without benchmarking.

The recorded B17 binaries come from `90894fd`. A subsequent change preserves single-event wakeups under `--eager`, which this matrix never enables. For the extra per-row copy statistic, run the latest B17 analysis on the recorded data.

Rebuild from the final sources and run `python tools/lab/b17.py check` for the separate short-pause confirmation. Use `python tools/lab/b17.py docs/research/b17/check` to regenerate only those summaries.

## B18

Use the same Windows x64 native toolchain and B10 fixture layout as [B17](#b17). Keep the release from `595bcd6` in `target/b18/spitegrep.exe`. The campaign checks it against the archived B17 confirmation hash. Run on a quiet host with logical CPU 14 available. Use the workspace root so relative paths match the reference.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release --locked -p spitegrep -p bench --features native,phases
if ($LASTEXITCODE) { throw 'profile build' }
Copy-Item target/release/spitegrep.exe target/b18/profile.exe
cargo build --release --locked -p spitegrep -p bench --features native
if ($LASTEXITCODE) { throw 'release build' }
python tools/lab/b18.py run
if ($LASTEXITCODE) { throw 'B18 measurement' }
```

The [six configurations](b18.md) have different timing boundaries and pause lengths. To validate the checked-in data and regenerate the summaries without rerunning searches, use `python tools/lab/b18.py docs/research/b18` with Python 3.11 or later.

For the separate CPython long-pause trace, use `python tools/lab/b18.py wake` after the main run. Rebuild only its summaries with `python tools/lab/b18.py docs/research/b18/wake`.

Run `python tools/lab/b18.py check` for the paged confirmation after 250 ms before all three query sizes. Regenerate it from the archive with `python tools/lab/b18.py docs/research/b18/check`. Run campaigns sequentially because they edit the same fixtures.

## B19

Follow the [B18](#b18) toolchain and B10 fixture preparation. Keep the native release from `3da2604` in `target/b19/base.exe`. Keep the B18 build with phases in `target/b19/baseprofile.exe`. The runner checks both hashes against the B18 record. Use a normal-priority shell with access to the full Windows processor mask. The two programs share the same fixture directories, so run campaigns serially.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release --locked -p spitegrep -p bench --features native,phases
if ($LASTEXITCODE) { throw 'profile build' }
Copy-Item target/release/spitegrep.exe target/b19/profile.exe
cargo build --release --locked -p spitegrep -p bench --features native
if ($LASTEXITCODE) { throw 'native build' }
python tools/lab/b19.py burst trace base short reftrace compare
if ($LASTEXITCODE) { throw 'B19 campaign' }
```

Use `python tools/lab/b19.py docs/research/b19` to validate and regenerate every summary directly from the published CSVs. See [method and sample sizes](b19.md).

## B20

Use the B19 setup and B10 fixtures. Copy the released B19 launcher and phase-enabled service from the `e4309e0` build into `target/b20/launch.exe` and `target/b20/b19trace.exe`. Preserve the exact [launcher identity](../../research/b19/burst/programs.csv) to validate against the historical results. For a new machine or different launcher, collect a fresh B19 baseline with the same launcher first and compare within that pair. The archived comparison enforces the recorded launcher hash.

Run from the repository root with the Windows Performance Toolkit installed, sufficient free space for two ETLs and a CSV dump per service, and no competing kernel logger. Run only one writer at a time. Use a normal-priority parent shell with all CPUs eligible. Each capture starts a separate elevated logger. The service and launcher inherit the normal parent environment. Use fresh recording directories. Keep the raw traces private.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
New-Item -ItemType Directory -Force -Path target/b5,target/b20 | Out-Null
clang++ -std=c++17 -O2 tools/lab/native/clock.cc -o target/b5/clock.exe -ladvapi32
if ($LASTEXITCODE) { throw 'QPC reader' }
cargo build --release --locked -p spitegrep --features native,phases
if ($LASTEXITCODE) { throw 'profile build' }
Copy-Item target/release/spitegrep.exe target/b20/b20trace.exe
cargo build --release --locked -p spitegrep -p bench --features native
if ($LASTEXITCODE) { throw 'release build' }
Copy-Item target/release/spitegrep.exe target/b20/b20.exe
foreach ($run in 'trace','updated') {
    powershell.exe -NoProfile -File tools/lab/b20capture.ps1 -Run $run
    if ($LASTEXITCODE) { throw 'capture failed' }
}
python tools/lab/b20trace.py
if ($LASTEXITCODE) { throw 'trace join' }
python tools/lab/b20.py measure
if ($LASTEXITCODE) { throw 'campaign failed' }
```

To rebuild only the public summaries and timeline chart, run `python tools/lab/b20.py docs/research/b20` and `python tools/lab/b20trace.py docs/research/b20` on the Windows lab host. The latter uses the published relative timelines. Rejoining events requires the private captures, original CPU topology and binaries. See the [trace schema](b20trace.md) and [campaign](b20.md).

For the separate alternating check, keep the [B19 native service](../../research/b19/burst/programs.csv) in `target/b20/b19.exe` and run `python tools/lab/b20.py control` after the main campaign. The public summary command also validates those rows when present.

## B21

Prepare the [B20](#b20) toolchain, B10 fixtures, `target/b5/clock.exe` and Windows symbol cache at `target/b5/trace/symbols` from the [B5 kernel capture](#kernel-trace). Use the archived B20 launcher and phase-enabled service from the [B20 trace](../../research/b20/updated/programs.csv) at `target/b20/launch.exe` and `target/b20/b20trace.exe`. Start a normal-priority shell with unrestricted scheduling at the repository root. Run these commands sequentially. Keep both raw recordings private. xperf needs an available kernel logger and fresh `dense` and `idle` directories.

```powershell
New-Item -ItemType Directory -Force target/b21 | Out-Null
foreach ($run in 'dense','idle') {
    powershell.exe -NoProfile -File tools/lab/b21capture.ps1 -Run $run
    if ($LASTEXITCODE) { throw 'sample capture' }
}
python tools/lab/b21stacks.py
if ($LASTEXITCODE) { throw 'sample join' }
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release --locked -p spitegrep -p bench --features native
if ($LASTEXITCODE) { throw 'release build' }
Copy-Item target/release/spitegrep.exe target/b21/b21.exe
Copy-Item target/release/launch.exe target/b21/launch.exe
Copy-Item target/release/launch.exe target/b21/control.exe
python tools/lab/b21.py measure
if ($LASTEXITCODE) { throw 'matrix' }
python tools/lab/b21.py control
if ($LASTEXITCODE) { throw 'ordered control' }
```

For the original two-build sequence, use the native binaries from `4233a4d` for `target/b21/launch.exe` and `target/b21/b21.exe`. Keep the final adaptive-capable build for `target/b21/control.exe`. The commands above run both campaigns on a fresh build.

Use `python tools/lab/b21.py docs/research/b21` with Python 3.11 or later on the lab host to validate and regenerate the public summaries and figure. The [sample parser](b21stacks.md) can reconstruct the public groups from filtered rows. Full extraction needs the original ETL files, symbols, application logs and binaries.

## B22

Use the B21 native environment, B12 reference binaries and prepared B12 corpus, target/b21/b21.exe and the B10 CPython fixture. Supply the same absolute paths in $bg, $rg14 and $rg16 as for B12. Use Windows x64 PowerShell 7.7, clang-cl with MSVC libraries, llvm-readobj and Python 3.14 with assertions enabled. Run in a fresh shell from the repository root with default scheduling. The host package itself does not need Highway or ISPC.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --locked --release -p spitegrep --features native --target-dir target/b22
./tools/lab/b22build.ps1
python tools/lab/b22.py $bg $rg14 $rg16
python tools/lab/b22check.py
cargo run --locked --manifest-path tools/archive/Cargo.toml --release --target-dir target/archive > target/b22/archive.csv
```

Stop on errors. The archive test requires target/b22/signatures.rkyv to be absent. Preserve any earlier archive under a different filename before rerunning. Absolute paths affect oracle bytes. The managed assembly is compiled by the local PowerShell runtime and its build digest may change. The pilot import results describe the earlier source-loading prototype. Reproduce the timing summary offline with `python tools/lab/b22.py docs/research/b22`. See [results](../../research/b22/README.md) and [native usage](../../../crates/native/README.md).

## B23

Prepare the B12 data, B10 CPython tree and B22 release binary. Use the native B22 build environment at the repository root. Set $rg16, $rg14 and $bg to the paths of the archived Windows packages. Run sequentially on an otherwise idle machine with Python assertions enabled.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
$env:PYTHONUTF8 = '1'
$env:REF_RG = $rg16
cargo build --release --locked -p spitegrep --features native --target-dir target/b23
Copy-Item target/b23/release/spitegrep.exe target/b23/compat.exe
python tools/lab/b23diff.py oracle 28000
python tools/lab/b23diff.py check 28000 target/b23/compat.exe B23
python tools/lab/b23.py target/b23/cost 20 all B22=target/b22/release/spitegrep.exe B23=target/b23/compat.exe "bgrep=$bg" "rg14=$rg14" "rg16=$rg16"
```

To inspect a generated case, use `python tools/lab/b23diff.py show 180 target/b23/compat.exe`. Rebuild the [performance summary](../../research/b23/summary.csv) with `python tools/lab/b23.py docs/research/b23`. The differential harness stores its local reference data in target/b23. Keep binaries, generated fixtures and local transcripts out of Git.

## B24

Use the B23 setup with the B10 Blood fixture as well. The four flags select a strategy explicitly. The initial comparison used the 0.23.0 version string before the automatic selector landed.

```powershell
cargo build --locked --release -p spitegrep --features native --target-dir target/b24
python tools/lab/b24.py target/b24/release/spitegrep.exe scheduler 24 queue walk feed static
python tools/lab/b24.py docs/research/b24
```

The second command writes to target/b24/scheduler. The last command recomputes the summary from the archived rounds.

## B25

Start with B23's environment, oracle and archived executables. Use the [v3 build](../../research/i7-14650hx/manifest.md) of ripgrep 16 with PCRE2 as $rg16v3. Use PowerShell 7 with native stdout redirection.

```powershell
cargo build --locked --release -p engine --example fold --target-dir target/b25
cargo build --locked --release -p spitegrep --features native --target-dir target/b25
Copy-Item target/b25/release/spitegrep.exe target/b25/spitegrep.exe
python tools/lab/b23diff.py check 28000 target/b25/spitegrep.exe B25
target/b25/release/examples/fold.exe target/b12/log50m.txt 100 > target/b25/kernel.csv
python tools/lab/b23.py target/b23/wide 32 all B22=target/b22/release/spitegrep.exe B23=target/b23/compat.exe "bgrep=$bg" "rg14=$rg14" "rg16=$rg16" B25=target/b25/spitegrep.exe "rg16v3=$rg16v3"
Copy-Item target/b25/kernel.csv target/b23/wide/
python tools/lab/b25.py target/b23/wide
```

Run the example and CLI timing separately. Regenerate the archived summary tables with `python tools/lab/b23.py docs/research/b25` and `python tools/lab/b25.py docs/research/b25`.

## B26

Use the B25 build inputs and Windows x64 toolchain. The new C, Rust and PowerShell hosts use the embed profile under target/embed. Leave CARGO_TARGET_DIR unset. Use a fresh PowerShell process when loading a different DLL. Run at the repository root. The B26 harness uses the B25 CLI as a control, the B12 generated log and tree, and the B10 CPython fixture.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
$env:PYTHONUTF8 = '1'
cargo build --locked --release -p spitegrep --features native --target-dir target/b26
Copy-Item target/b26/release/spitegrep.exe target/b26/spitegrep.exe
./tools/lab/b26build.ps1
python tools/lab/b26.py check target/b26/check $bg $rg14 $rg16
python tools/lab/b26.py run target/b26/fresh $bg $rg14 $rg16
python tools/lab/b26.py docs/research/b26
```

Each timing run starts with validation. The final command regenerates the summary from archived durations. Paths are absolute in host outputs and change the result digests on another checkout. The native drivers use narrow Windows argv and require a checkout path representable by the host encoding. Use UTF-8 in the C ABI.

## B27

Keep the module from commit e0781db in target/b26/old/SpiteGrep. Build the new binding using the same DLL. The runner compares the DLL bytes before starting. Use the same release environment as B26 and a fresh shell.

```powershell
./tools/pwsh/build.ps1
./tools/pwsh/test.ps1
python tools/lab/b27.py target/b26/old/SpiteGrep target/embed/SpiteGrep target/b27/host
python tools/lab/b27.py docs/research/b27
```

If rebuilding in separate checkout paths changes the DLL digest, use a copy of the same B26-compatible DLL for both modules. All native code is unchanged in B27.

## B28

Use B26's native prerequisites, B10 and B12 corpora, the B21 executable from B22 and the B27 module. Use Python with assertions enabled, Rust 1.100.1, LLVM 23 llvm-profdata, a repository path without spaces and the stock bgrep, rg14 and rg16 paths from B23. Use an unused target/b28 directory. Regenerate the B23 oracle only if absent or invalid. Check tools and all errors before starting a timed run. Run the two timing suites separately.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
$env:PYTHONUTF8 = '1'
$env:REF_RG = $rg16
./tools/lab/b26build.ps1
./tools/lab/b28build.ps1
python tools/lab/b23diff.py check 28000 target/b26/spitegrep.exe B26
python tools/lab/b23diff.py check 28000 target/b28/control.exe Control
python tools/lab/b23diff.py check 28000 target/b28/pgo.exe PGO
python tools/lab/b28.py target/b28 $bg $rg14 $rg16
python tools/lab/b28host.py target/b28 $bg $rg14 $rg16
```

To recompute summaries from archived data, use `python tools/lab/b28.py docs/research/b28` and `python tools/lab/b22.py docs/research/b28/session`.

## B29

Use the B10 CPython and Blood fixtures. Run the catalog in an isolated build directory. The measure example creates archives with complete source bytes. Choose new output directories on reruns and keep the archives private.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
$env:CARGO_TARGET_DIR = "$PWD/target/catalog"
$m = 'tools/catalog/Cargo.toml'
cargo test --locked --release --manifest-path $m
cargo build --locked --release --manifest-path $m --bins --examples
foreach ($bits in 16,12,18) {
    foreach ($tree in 'cpython','blood') {
        ./target/catalog/release/examples/measure.exe target/b10/$tree target/b29/$tree-$bits $bits 32
        if ($LASTEXITCODE) { throw 'catalog trial failed' }
    }
}
python tools/lab/b29.py target/b29
./target/catalog/release/catalog.exe snapshot-count target/b29/cpython-16/index.sgx PyErr_SetString
./target/catalog/release/catalog.exe live-count target/b29/cpython-16/index.sgx PyErr_SetString target/b10/cpython
```

For another directory, use `catalog build ROOT ARCHIVE [BITS]` once. The two count commands also support snapshot-lines and live-lines. To reproduce the archived tables offline, use `python tools/lab/b29.py docs/research/b29`.

## B30

Use the B29 environment, inputs, 16-bit archives and release settings with the B30 revision. The two numeric arguments are the sample count per changing class and rounds per fixed query.

```powershell
cargo build --locked --release --manifest-path tools/catalog/Cargo.toml --example terms
foreach ($tree in 'cpython','blood') {
    ./target/catalog/release/examples/terms.exe target/b10/$tree target/b29/$tree-16/index.sgx target/b30/$tree 256 256
    if ($LASTEXITCODE) { throw 'term verification failed' }
}
python tools/lab/b30.py target/b30
```

Reproduce the summary from tracked samples with `python tools/lab/b30.py docs/research/b30`.

## B31

Repeat the B30 instructions on this revision using target/b31 for the results and the same B29 inputs. Build the CLI using the B26 native environment and x86-64-v3 flags. Use the original B28 control named spitegrep.exe, B23 reference data, B12 fixtures and Python with assertions enabled. Keep build and verification activity outside timing.

```powershell
cargo build --locked --release --manifest-path tools/catalog/Cargo.toml --target-dir target/catalog --bins --examples
cargo build --locked --release -p spitegrep --features native --target-dir target/b23
python tools/lab/b31.py target/b31 target/catalog/release/catalog.exe target/b28/sdk-test/spitegrep.exe target/b23/release/spitegrep.exe
python tools/lab/b23diff.py check 28000 target/b23/release/spitegrep.exe B31
```

To reproduce the tracked summaries run `python tools/lab/b30.py docs/research/b31` and `python tools/lab/b31.py docs/research/b31`.

For a new Windows package, use a clean target/embed directory and run the following from the repository root with the native prerequisites above. Leave the default Cargo target directory in effect for b22build. The laboratory used a separate copy of the embed profile under target/b31 and verified the native binaries against the extracted SDK. The ZIP destination must be new.

```powershell
Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
./tools/lab/b22build.ps1
python tools/lab/b31sdk.py target/embed target/b23/release/spitegrep.exe target/catalog/release/catalog.exe target/b31/SpiteGrep-B31-win64.zip
Expand-Archive target/b31/SpiteGrep-B31-win64.zip target/b31/sdk-test
python tools/lab/b31fresh.py target/b31/latest target/b31/sdk-test/spitegrep.exe target/b28/sdk-test/spitegrep.exe $bg $rg14 $rg16
python tools/lab/b28host.py target/b31 $bg $rg14 $rg16 target/embed target/b31/sdk-test/spitegrep.exe
```

Use the original B28 control and B21 prior executables for exact reproduction. The latest comparison reuses B28's fresh launcher. Recompute the two additional summaries using `python tools/lab/b31fresh.py docs/research/b31/latest` and `python tools/lab/b22.py docs/research/b31/session`.

## B32

Use PowerShell 7.4 or later with native byte-preserving redirection. Run from the repository root with the B10 trees and their oracle directories present. Verify them using `python tools/lab/b10.py verify`. Start with no target/b32 directory. Use 16-bit B29 source archives for CPython and Blood or rebuild them from the matching trees as below. Keep all generated inputs outside Git. Run the timings serially with no other build or trace in progress. No processor selection is required.

```powershell
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
$env:CARGO_TARGET_DIR = "$PWD/target/catalog"
$m = 'tools/catalog/Cargo.toml'
cargo test --release --locked --manifest-path $m
cargo build --release --locked --manifest-path $m --bins --examples
$bin = 'target/catalog/release'
$d = 'target/b32'
$trees = 'python','cpython','blood'
New-Item -ItemType Directory $d
foreach ($t in $trees) {
    $r = "$d/$t"
    New-Item -ItemType Directory $r
    Copy-Item -LiteralPath "target/b10/$t" -Destination "$r/src" -Recurse
    & "$bin/catalog.exe" build "$r/src" "$r/index.sgx" 16
    & "$bin/catalog.exe" index "$r/index.sgx" "$r/index.sgp"
}
foreach ($t in $trees) {
    $pat = if ($t -eq 'blood') {'BirInst|BirBlock'} else {'PyErr_SetString|PyErr_Format'}
    & "$bin/examples/reopen.exe" "$d/$t" 8 $pat > "$d/$t/start.csv"
}
foreach ($t in 'cpython','blood') {
    & "$bin/examples/terms.exe" "target/b10/$t" "$d/$t/index.sgx" "$d/mapped/$t" 256 256 "$d/$t/index.sgp"
}
python tools/lab/b30.py "$d/mapped"
```

Use the [edit driver](../catalog/examples/edits.md) only on these disposable copies. Never link the fixture directory to a working tree. The original reuse series was an exploratory build before the comparison change. Delta used that change before pipe and diagnostic support. The historical CSVs can be analyzed with the same code.

```powershell
foreach ($i in 1..8) {
    $trial = "$d/confirm$i"
    New-Item -ItemType Directory $trial
    $order = $trees.Clone()
    if ($i % 2 -eq 0) { [array]::Reverse($order) }
    foreach ($t in $order) {
        & "$bin/examples/edits.exe" $t retained 0 > "$trial/$t-retained.csv"
    }
}
New-Item -ItemType Directory "$d/control","$d/idle"
foreach ($t in $trees) {
    foreach ($arm in 'direct','tracked','pipe','stream') {
        & "$bin/examples/edits.exe" $t $arm 0 > "$d/control/$t-$arm.csv"
    }
    & "$bin/examples/edits.exe" $t retained 250 > "$d/idle/$t-retained.csv"
}
python tools/lab/b32.py $d "$bin/catalog.exe"
python tools/lab/b32view.py $d "$d/report.html"
```

The third argument to edits is the sleep in ms per save. The fourth optionally reduces the measured requests per seed. The 250 ms run with the default 120 takes about ten minutes including warmups. The binary argument to b32.py runs fresh hosts on the new fixture and is unnecessary for offline summaries. To verify the published data without opening any source archive, run the following.

```powershell
python tools/lab/b30.py docs/research/b32/mapped
python tools/lab/b32.py docs/research/b32
python tools/lab/b32view.py docs/research/b32 target/b32.html
```

The phases build records a separate short diagnostic series with 36 measured saves per seed. Run it after the normal trials. Reverse the copy order for Blood. Each tracked answer is still verified. Never combine these instrumented samples with the ordinary trials.

```powershell
cargo build --release --locked --manifest-path $m --example edits --features phases
New-Item -ItemType Directory "$d/idletiming"
foreach ($t in 'cpython','blood','python') {
    $arms = 'retained','stream'
    if ($t -eq 'blood') { [array]::Reverse($arms) }
    foreach ($arm in $arms) {
        & "$bin/examples/edits.exe" $t $arm 250 36 > "$d/idletiming/$t-$arm.csv"
    }
}
python tools/lab/b32.py $d
```

After the phase run, build the ordinary executables again. The final independent delivery series uses every permutation of the three mailbox arms. Insert the embedded arm at a rotating position. The earlier matrix series used the initial rank layout. The pages series uses the shipping layout. The final idle series selects overlap with 120 measured calls per seed.

```powershell
cargo build --release --locked --manifest-path $m --bins --examples
@'
import itertools, pathlib, subprocess
exe = 'target/catalog/release/examples/edits.exe'
trees = ('python', 'cpython', 'blood')
for i, order in enumerate(itertools.permutations(('adaptive', 'shared', 'overlap'))):
    root = pathlib.Path(f'target/b32/pages{i+1}')
    root.mkdir()
    for j, tree in enumerate(trees[::1-2*(i%2)]):
        arms = list(order)
        arms.insert((i+j)%4, 'retained')
        for arm in arms:
            with (root/f'{tree}-{arm}.csv').open('wb') as f:
                subprocess.run([exe, tree, arm, '0'], stdout=f, check=True)
'@ | python -
New-Item -ItemType Directory "$d/idleservice"
foreach ($t in $trees) {
    & "$bin/examples/edits.exe" $t overlap 250 > "$d/idleservice/$t-overlap.csv"
}
python tools/lab/b32.py $d
python tools/lab/b32view.py $d "$d/report.html"
```

Verify the measured process and host both have the default allowed CPU set. Allow the idle run to finish before analyzing it. The repository includes the raw rows for historical variants. Rebuilding from this revision gives the final algorithm.

For the file sharing comparison, use the pages loop above with `list(itertools.permutations(('strict','overlap'))) * 3` as the order sequence, use policy in place of pages for output directories and omit the retained-arm insertion. The strict arm reopens each target. Both clients use the overlap mailbox. The atomic replacement compatibility check is separate from the in-place save schedule.

## B32 dispatch

Use the same B32 fixture directory, saved index pairs and PowerShell environment. Keep the binaries of each build together. The edits executable locates its sibling catalog.exe one level above the examples directory. Do not run two drivers on a tree at once. Use a compiler target directory outside the watched roots.

Build the release control from c5846a3 and the direct polling version from this revision. From the root of each checkout use a different value of OUT. Retain the native release directories. Set BASE and NEW to their absolute paths from the same PowerShell session.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --offline --release --locked --manifest-path tools/catalog/Cargo.toml --bins --example edits --target-dir $OUT
```

From the checkout with fresh copies of target/b32, run the following. The two-binary command expects complete trace folders for the final summary. Copy the four trace folders from docs/research/b32/dispatch into the new result directory for an offline control or generate them as described below. For a standalone run the generated before and after folders correspond to pollbefore and pollafter in the published direct-poll comparison. The original before and after folders in the repository hold the event probe comparison.

```powershell
$PSNativeCommandUseErrorActionPreference = $true
$d = 'target/b32/dispatch'
New-Item -ItemType Directory $d
Copy-Item -Recurse -Path docs/research/b32/dispatch/*trace -Destination $d
python tools/lab/b32trace.py $d "$BASE/examples/edits.exe" "$NEW/examples/edits.exe"
New-Item -ItemType Directory "$d/idleafter"
foreach ($t in 'python','cpython','blood') {
    & "$NEW/examples/edits.exe" $t overlap 250 > "$d/idleafter/$t-overlap.csv"
}
python tools/lab/b32trace.py $d
```

For the original traces use a separate checkout of ab09968. For the prototype apply [event-probe.diff](../../research/b32/dispatch/event-probe.diff) to another copy of ab09968. Build each with the command above plus `--features phases`. Run the trace commands from the directory that contains the B32 fixtures. Set BIN to the absolute release directory of that instrumented build and use a new result directory for each series. Set tag to hottrace or idletrace for the control, hotprefetchtrace or idleprefetchtrace for the prototype. Use 0 and 120 for the warm pause and rounds, 250 and 36 for the idle ones. Run CPython, Blood, then the smaller Python tree. Reverse the tree order for the prototype idle arm.

```powershell
New-Item -ItemType Directory "$d/$tag"
try {
    foreach ($t in $order) {
        $env:SPITE_CATALOG_TIMELINE = "$PWD/$d/$tag/$t.host.csv"
        & "$BIN/examples/edits.exe" $t overlap $pause $rounds > "$d/$tag/$t.client.csv"
    }
} finally {
    Remove-Item Env:SPITE_CATALOG_TIMELINE -ErrorAction SilentlyContinue
}
```

For offline verification use `python tools/lab/b32trace.py docs/research/b32/dispatch`. Regenerate the [interactive view](b32view.md) after computing both the original and dispatch summaries.

## B32 parked watchers

Use the same scratch trees and x86-64-v3 settings as [B32 dispatch](#b32-dispatch). Use commit b47fa8a as the direct-poll control. For an experimental host start from a separate clean copy of that commit and apply exactly one research diff from [the wake directory](../../research/b32/wake/README.md) with git apply. These patches are isolated experiments. Keep the control and each variant in separate target directories. Build the host and client with the same feature set.

```powershell
$PSNativeCommandUseErrorActionPreference = $true
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --offline --release --locked --manifest-path tools/catalog/Cargo.toml --bins --example edits --features phases --target-dir $OUT
```

From the measurement checkout set D to a fresh output directory and capture its CPU topology once. In each trial set BIN to the absolute path of that trial's release folder. Use the tree order and tag from the report. Keep both programs from that same build. Run one driver at a time. Each driver checks that the server has parked and compares all bytes and counts, including resets. If any invocation fails, retain the diagnostic separately and exclude the incomplete trial.

```powershell
New-Item -ItemType Directory $D
python tools/lab/b32cores.py $D --capture
New-Item -ItemType Directory "$D/$tag"
try {
    foreach ($t in $order) {
        $env:SPITE_CATALOG_TIMELINE = "$D/$tag/$t.host.csv"
        & "$BIN/examples/edits.exe" $t overlap 250 36 > "$D/$tag/$t.client.csv"
    }
} finally {
    Remove-Item Env:SPITE_CATALOG_TIMELINE -ErrorAction SilentlyContinue
}
python tools/lab/b32cores.py $D
```

For offline verification run `python tools/lab/b32cores.py docs/research/b32/wake` without the capture switch.

## B32 changed lines

Use [the parked watcher setup](#b32-parked-watchers) and [the B32 fixtures](#b32). Build 4c8395b and the line change at 5a066fb separately. Keep the historical signal patches in those scratch copies because the current watcher already provides its own signal mode. Copy [the range example](../../../tools/catalog/examples/ranges.rs) into the control checkout first. Build each checkout with the [dispatch command](#b32-dispatch) adding `--example ranges`. Use the absolute release paths for BASE and NEW. Run from the checkout containing the saved trees.

```powershell
python tools/lab/b32ranges.py target/b32/ranges "$BASE/examples/ranges.exe" "$NEW/examples/ranges.exe"
New-Item -ItemType Directory target/b32/linewarm
$env:PYTHONPATH = 'tools/lab'
python -c "from pathlib import Path as P;from b32trace import compare;from b32 import edits;d=P('target/b32/linewarm');compare(d,P(r'$BASE/examples/edits.exe'),P(r'$NEW/examples/edits.exe'));edits(d)"
```

For the optional parked trials build with `--features phases`. Use separate scratch copies and disposable fixtures. Apply [signal.diff](../../research/b32/lines/signal.diff) with git apply only to the two experimental copies and set SPITE_SIGNAL to 1 only for those processes. Use the parked watcher command with the following tags and orders.

| Tag | Build | Tree order |
|---|---|---|
| idlelinetrace | Line change | blood, python, cpython |
| idlesignaltrace | 4c8395b plus signal | cpython, blood, python |
| idlecombinedtrace | Line change plus signal | cpython, python, blood |

For offline analysis use `python tools/lab/b32cores.py docs/research/b32/lines`. Use `python tools/lab/b32wake.py docs/research/b32/lines idle.html` to include the archived control alongside the three trials. See [results and limits](../../research/b32/lines/README.md).

## B32 preparing a read

Start with the [changed line setup](#b32-changed-lines) and the historical driver from 5a066fb. In a separate scratch checkout of 5a066fb apply [the notification prototype](../../research/b32/lines/signal.diff), then [the preparation patch](../../research/b32/prepare/warm.diff). Use disposable local C drive fixtures and keep the original checkout untouched. Build with `--features phases --bins --example edits`. The preparation patch applies on top of the signal patch only. Set RELEASE to the absolute path of the scratch release directory.

From the checkout with the [B32 fixtures](#b32) and new scripts run the following with a fresh result directory. The collector runs each of the four settings for each tree using the same two binaries. The archived capture used equivalent individual process commands in the order listed in [the collector](../../../tools/lab/b32prepare.py). CPU topology was checked against the existing machine record.

```powershell
python tools/lab/b32prepare.py target/b32/preparation $RELEASE
python tools/lab/b32wake.py target/b32/preparation preparation.html
```

To replay the analysis without any Windows binaries use `python tools/lab/b32prepare.py docs/research/b32/prepare`. See [timings and caveats](../../research/b32/prepare/README.md).

## B32 owned results

Use the [B32 trees](#b32), v3 release flags and the archived host and driver at 930011a. Keep the release examples directory beside the catalog executable. In PowerShell set RELEASE to the absolute release directory and use a new path per capture.

```powershell
cargo build --offline --locked --release --manifest-path tools/catalog/Cargo.toml --bins --example edits --target-dir target/catalog
$RELEASE = (Resolve-Path target/catalog/release).Path
python tools/lab/b32window.py target/b32/regular $RELEASE warm
python tools/lab/b32window.py target/b32/parked $RELEASE idle
```

For offline results use `python tools/lab/b32window.py docs/research/b32/window/regular`. Substitute pilot or trace to check the earlier prototype captures. Generate [the overview](b32view.md) from the B32 directory and [the timelines](b32wake.md) from the trace directory.

For the archived prototypes apply the notification and preparation patches from [the preparation experiment](#b32-preparing-a-read) and [driver.diff](../../research/b32/window/driver.diff) in a separate scratch copy. Use only disposable local C drive fixtures. Both variants run as overlap. Set SPITE_WINDOW to 1 for the movable start and leave it absent for the fixed start. Keep SPITE_TOUCH and SPITE_PRIME absent. The warm pilot runs the same order as [the new driver](../../../tools/lab/b32window.py) with SPITE_SIGNAL absent and no instrumentation. The traces use a phases build, SPITE_SIGNAL set to 1 and SPITE_CATALOG_TIMELINE set to a fresh absolute host CSV path per process. Run `edits.exe TREE overlap 250 36` and capture standard output as the matching client CSV. Run Blood, full CPython and the smaller subset in that order. Alternate first position starting with the movable start.

## B32 early file reads

Use the [B32 fixtures](#b32) on a disposable local C drive tree with a compatible writer. Work from 930011a in a separate checkout and apply [signal.diff](../../research/b32/lines/signal.diff), [warm.diff](../../research/b32/prepare/warm.diff), then [early.diff](../../research/b32/early/early.diff). Use the v3 release flags, `--bins --example edits --features phases` and a separate target directory. No driver patch. Keep SPITE_PRIME and SPITE_TOUCH unset. Set SPITE_SIGNAL to 1. Set RELEASE to the scratch release directory and OUT to a fresh absolute output directory. Capture the topology using the procedure for [the parked trials](#b32-parked-watchers).

```powershell
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:SPITE_SIGNAL = '1'
try {
    foreach ($mode in 'shadow','next','guard','nextguard','fallback') {
        $env:SPITE_EARLY = if ($mode -eq 'fallback') { $null } else { $mode }
        $d = New-Item -ItemType Directory "$OUT/idle${mode}trace"
        $env:SPITE_CATALOG_TIMELINE = "$d/cpython.host.csv"
        & "$RELEASE/examples/edits.exe" cpython window 250 36 > "$d/cpython.client.csv"
    }
} finally {
    Remove-Item Env:SPITE_EARLY, Env:SPITE_SIGNAL, Env:SPITE_CATALOG_TIMELINE -ErrorAction SilentlyContinue
}
python tools/lab/b32early.py $OUT
```

Start with the shadow checks when running a new build. The [report](../../research/b32/early/README.md) identifies the order used for the archived data. This diagnostic changes writer timing and has only been evaluated on the controlled in-place workload.

## B32 read signals

Use the [B32 watched trees](#b32) on local fixed NTFS storage, x86-64-v3 flags and disposable in-place saves. Build the current catalog and driver without phases. Start with fresh destinations. The same two binaries must handle window and signal in each pair.

```powershell
cargo build --offline --locked --release --manifest-path tools/catalog/Cargo.toml --bins --example edits --target-dir target/catalog
$RELEASE = (Resolve-Path target/catalog/release).Path
python tools/lab/b32notify.py target/b32/notifywarm $RELEASE warm
python tools/lab/b32notify.py target/b32/notifyidle $RELEASE idle
```

Pass only `docs/research/b32/notify/idle` or `docs/research/b32/notify/warm` to b32notify.py for offline analysis. To reproduce the earlier registration trial use [the timing patch](../../research/b32/notify/earlier.diff) in a separate checkout. For the short instrumentation check, build with phases and set SPITE_CATALOG_TIMELINE to a separate fresh absolute file for each invocation. Run `edits.exe TREE signal 0` in order blood, python, cpython. The host CSV has all initial and reset requests in addition to the raw client rows. The registration check counts all host records. See [results](../../research/b32/notify/README.md).

For the instrumented parked pair, keep the same fixtures and use a separate release directory. The archived run used the same sequence of native processes as the phases command below. Run signal then window on Blood, window then signal on the smaller CPython tree, signal then window on the full CPython tree. Each invocation receives a separate absolute SPITE_CATALOG_TIMELINE destination. Each driver checks the 250 ms idle park and uses 36 measured saves per seed and case.

```powershell
cargo build --offline --locked --release --manifest-path tools/catalog/Cargo.toml --bins --example edits --features phases --target-dir target/b32/notifytrace
python tools/lab/b32notify.py target/b32/parkphases target/b32/notifytrace/release phases
python tools/lab/b32notify.py docs/research/b32/notify/phases
```

## B32 release clocks

Use the same fixtures, flags and paired warm and idle commands as [the signal comparison](#b32-read-signals). The client from bcad802 records only post-close time in regular release mode. Use the current driver to record both sides of the save. Keep the release host binary identical across modes. Use a fresh destination for each capture. To verify the archived results without launching any client run the following from the repository root.

```powershell
python tools/lab/b32notify.py docs/research/b32/clocks/warm
python tools/lab/b32notify.py docs/research/b32/clocks/idle
python tools/lab/b32view.py docs/research/b32 target/b32-clocks.html
```

## B32 file read experiments

Use two separate disposable checkouts of 3cd1829. Apply [worker.diff](../../research/b32/reader/worker/worker.diff) to one and [prime.diff](../../research/b32/reader/prime/prime.diff) to the other with git apply. The worker patch is only for the phases build. In each checkout set the x86-64-v3 release flags and use a separate target directory. Build with `cargo build --manifest-path tools/catalog/Cargo.toml --offline --locked --release --features phases --bins --example edits`. Point WORKER and PRIME to the respective absolute release directories. Back in the checkout with the [fixtures](#b32) and collector, run the following on the disposable CPython tree. The archived trial used equivalent individual process commands in the same order. Never run both writers at once.

```powershell
python tools/lab/b32reader.py target/b32/worker worker $WORKER
python tools/lab/b32reader.py target/b32/prime prime $PRIME
python tools/lab/b32reader.py docs/research/b32/reader/worker worker
python tools/lab/b32reader.py docs/research/b32/reader/prime prime
```

The last two commands only analyze saved captures. The archive trial runs CPython 3,196 in page, control, stamp and copy order. The remaining order is Blood control, CPython 725 stamp, Blood stamp, CPython 725 control, Blood copy and CPython 725 copy. All runs use signal, 250 ms idle and 36 measured rounds per seed and case. Use only the shadow configuration of the worker prototype. The reuse path is outside this experiment.

## B32 paired hosts

Use the [release setup](#b32-release-clocks) with a fresh output path for each run. Build the control at 3cd1829. Use only the control's regular release edits.exe as the client for both hosts. Define OLD and NEW as absolute paths to their respective release directories. Use the same working directory with disposable fixtures on local NTFS. Both hosts must implement the selected arm.

```powershell
python tools/lab/b32pair.py target/b32/rank/warm warm signal "$OLD/examples/edits.exe" "$OLD/catalog.exe" "$NEW/catalog.exe"
python tools/lab/b32pair.py target/b32/rank/idle idle signal "$OLD/examples/edits.exe" "$OLD/catalog.exe" "$NEW/catalog.exe"
python tools/lab/b32pair.py docs/research/b32/rank/warm
python tools/lab/b32pair.py docs/research/b32/rank/idle
```

The last two commands recheck archived captures without a live host. See [the runner](b32pair.md) for ordering and sample sizes.

For the [archive metadata release comparison](../../research/b32/reader/README.md#regular-release), build 3cd1829 with only [prime.diff](../../research/b32/reader/prime/prime.diff) in a scratch checkout. Omit the phases feature. Keep the unpatched regular release client. Set PRIME to the absolute patched release directory and run the following commands from the fixture checkout.

```powershell
python tools/lab/b32pair.py target/b32/primerelease/warm warm stamp "$OLD/examples/edits.exe" "$PRIME/catalog.exe" "$PRIME/catalog.exe"
python tools/lab/b32pair.py target/b32/primerelease/idle idle stamp "$OLD/examples/edits.exe" "$PRIME/catalog.exe" "$PRIME/catalog.exe"
python tools/lab/b32pair.py docs/research/b32/reader/release/warm
python tools/lab/b32pair.py docs/research/b32/reader/release/idle
```

## B32 parked preparation

Use the B32 fixtures and x86-64-v3 environment from above. Run one trial at a time from the repository root. The directories for new trials must be absent. The regular and instrumented builds use separate target directories.

```powershell
$m = "tools/catalog/Cargo.toml"
cargo build --manifest-path $m --release --offline --locked --bins --example edits --target-dir target/catalog
cargo build --manifest-path $m --release --offline --locked --bins --example edits --features phases --target-dir target/b32/gatephase
python tools/lab/b32gate.py target/b32/gate/burst target/b32/gatephase/release burst
python tools/lab/b32gate.py target/b32/gate/warm target/catalog/release warm
python tools/lab/b32gate.py target/b32/gate/phases target/b32/gatephase/release phases
python tools/lab/b32gate.py target/b32/gate/idle target/catalog/release idle
python tools/lab/b32gate.py target/b32/gate/reverse target/catalog/release reverse
python tools/lab/b32gate.py target/b32/gate
```

Regenerate the [archived summaries](../../research/b32/gate/README.md) without running either executable.

```powershell
foreach ($trial in 'burst','warm','phases','idle','reverse') {
    python tools/lab/b32gate.py "docs/research/b32/gate/$trial"
    if ($LASTEXITCODE) { throw $trial }
}
python tools/lab/b32gate.py docs/research/b32/gate
```

See [the runner notes](b32gate.md) for the clock definitions and ordering checks.

## B32 request timing

Use the B32 fixtures with the x86-64-v3 release flags. The catalog phases feature also enables IPC timing. The captures require empty destination paths.

```powershell
cargo build --manifest-path tools/catalog/Cargo.toml --release --offline --locked --bins --example edits --features phases --target-dir target/b32/gatephase
python tools/lab/b32gate.py target/b32/handoff/burst target/b32/gatephase/release burst
python tools/lab/b32gate.py target/b32/handoff/phases target/b32/gatephase/release phases
python tools/lab/b32handoff.py target/b32/handoff
```

To regenerate the [archived summaries](../../research/b32/handoff/README.md) use `python tools/lab/b32handoff.py docs/research/b32/handoff`. The [analysis](b32handoff.md) checks the client and host timeline before producing wait and timing reports.

## B32 independent hosts

Build the [research patch](../../research/b32/handoff/duet.diff) against 74ff553 in a separate checkout while keeping the working directory for measurements at the original repository with the B32 fixtures. Use a fresh scratch directory and regular release settings. Keep the phases feature off.

```powershell
$base = "target/b32/duet"
git archive --format=zip --output=target/b32/duet-base.zip 74ff553 Cargo.toml Cargo.lock crates tools/catalog tools/bench/Cargo.toml tools/lab/Cargo.toml
Expand-Archive -LiteralPath target/b32/duet-base.zip -DestinationPath $base
git apply --directory=$base docs/research/b32/handoff/duet.diff
cargo build --manifest-path "$base/tools/catalog/Cargo.toml" --release --offline --locked --bins --example edits --target-dir target/b32/duetbin
python tools/lab/b32duet.py target/b32/replica/warm target/b32/duetbin/release 0 120
python tools/lab/b32duet.py target/b32/replica/idle target/b32/duetbin/release 250 36
```

Regenerate the [race summaries](b32duet.md) independently with `python tools/lab/b32duet.py docs/research/b32/handoff/replica/warm` and the same command ending in `replica/idle`. Use `./tools/lab/b32cpu.ps1 -Destination target/b32/background.csv` after the timing runs for a separate [processor counter sample](b32cpu.md).

## B32 requests before submission

For the fixed-host comparison, build add3541 and the request storage change separately in regular and phases release configurations. Use the x86-64-v3 settings from the previous sections. Let OLD and NEW be the two regular release directories. Let OLDTRACE and NEWTRACE be the matching phases release directories. The host always comes from add3541 in this comparison.

```powershell
python tools/lab/b32pair.py target/b32/frame/warm warm client "$OLD/catalog.exe" "$OLD/examples/edits.exe" "$NEW/examples/edits.exe"
python tools/lab/b32pair.py target/b32/frame/idle idle client "$OLD/catalog.exe" "$OLD/examples/edits.exe" "$NEW/examples/edits.exe"
python tools/lab/b32frame.py target/b32/frame/warmstages warm "$OLDTRACE/catalog.exe" "$OLDTRACE/examples/edits.exe" "$NEWTRACE/examples/edits.exe"
python tools/lab/b32frame.py target/b32/frame/idlestages idle "$OLDTRACE/catalog.exe" "$OLDTRACE/examples/edits.exe" "$NEWTRACE/examples/edits.exe"
python tools/lab/b32pair.py target/b32/frame/reverse warm reverse "$OLD/catalog.exe" "$OLD/examples/edits.exe" "$NEW/examples/edits.exe"
```

To measure the current build by itself, rebuild the host and client together with the phases feature off. Choose a fresh output directory.

```powershell
cargo build --offline --locked --release --manifest-path tools/catalog/Cargo.toml --bins --examples --target-dir target/catalog
python tools/lab/b32frame.py target/b32/frameverify verify target/catalog/release
```

Regenerate the [archived results](../../research/b32/frame/README.md) from raw rows without any live searches.

```powershell
foreach ($trial in 'warm','idle','reverse') {
    python tools/lab/b32pair.py "docs/research/b32/frame/$trial"
    if ($LASTEXITCODE) { throw $trial }
}
foreach ($trial in 'warmstages','idlestages','verify') {
    python tools/lab/b32frame.py "docs/research/b32/frame/$trial"
    if ($LASTEXITCODE) { throw $trial }
}
```

## B32 duplicate notifications

Build the catalog with the lab release flags from 2b0aa8a and the [watcher change](../../research/b32/duplicate/README.md). Use distinct target directories. OLD and NEW point to their release directories built with --bins --examples. OLDTRACE and NEWTRACE point to equivalent builds with --features phases. Use the old edits client for both services within each experiment. Run these sequentially on the disposable trees.

```powershell
python tools/lab/b32frame.py target/b32/duplicate/warmstages warm-hosts "$OLDTRACE/examples/edits.exe" "$OLDTRACE/catalog.exe" "$NEWTRACE/catalog.exe"
python tools/lab/b32frame.py target/b32/duplicate/idlestages idle-hosts "$OLDTRACE/examples/edits.exe" "$OLDTRACE/catalog.exe" "$NEWTRACE/catalog.exe"
python tools/lab/b32pair.py target/b32/duplicate/warm warm prime "$OLD/examples/edits.exe" "$OLD/catalog.exe" "$NEW/catalog.exe"
python tools/lab/b32pair.py target/b32/duplicate/idle idle prime "$OLD/examples/edits.exe" "$OLD/catalog.exe" "$NEW/catalog.exe"
```

Recompute the archived distributions without running new searches.

```powershell
foreach ($trial in 'warm','idle') {
    python tools/lab/b32pair.py "docs/research/b32/duplicate/$trial"
    if ($LASTEXITCODE) { throw $trial }
    python tools/lab/b32frame.py "docs/research/b32/duplicate/${trial}stages"
    if ($LASTEXITCODE) { throw $trial }
}
```

## B32 client observation and thread cycles

Use a fresh output directory with all three disposable B32 trees prepared, the normal x86-64-v3 lab flags and an otherwise idle host. Build both programs with phases. The [runner](b32cycles.md) collects one warm pass and one 250 ms pass. The parked pass takes about ten minutes. No administrator rights are required.

```powershell
cargo build --offline --locked --release --manifest-path tools/catalog/Cargo.toml --features phases --bin catalog --example edits --target-dir target/catalog
python tools/lab/b32cycles.py target/b32/dispatch target/catalog/release
```

Recompute the [saved measurements](../../research/b32/cycles/README.md) offline.

```powershell
python tools/lab/b32cycles.py docs/research/b32/cycles/pilot
python tools/lab/b32cycles.py docs/research/b32/cycles/dispatch
```

For the pilot binaries use a separate copy of d29f9f2 and apply [pilot.diff](../../research/b32/cycles/pilot.diff) with git apply --unidiff-zero. The pilot records thread cycles only. Point the current runner at those release artifacts and choose a different destination. The on-disk program digests identify each capture.

## B32 write prefetch

Use separate source trees based on ed694f6. Keep one unchanged. In the other run git apply --unidiff-zero on [write.diff](../../research/b32/intent/write.diff). Build each with the usual x86-64-v3 flags. OLD and NEW refer to the two release directories. Only the control client is needed. The [analyzer](b32intent.md) expects a fresh root with two subdirectories created by the paired host runner.

```powershell
cargo build --offline --locked --release --manifest-path tools/catalog/Cargo.toml --features phases --bin catalog --example edits --target-dir target/catalog
llvm-objdump -d --no-show-raw-insn "$NEW/catalog.exe" | Select-String 'prefetchw\s' -Context 4,4
$root = "target/b32/intent-test"
python tools/lab/b32frame.py "$root/warm" warm-hosts "$OLD/examples/edits.exe" "$OLD/catalog.exe" "$NEW/catalog.exe"
python tools/lab/b32frame.py "$root/idle" idle-hosts "$OLD/examples/edits.exe" "$OLD/catalog.exe" "$NEW/catalog.exe"
$env:PYTHONPATH = "tools/lab"
python -c "from b32cores import capture, Path; capture(Path('$root/cpus.csv'))"
python tools/lab/b32intent.py $root
```

Regenerate reports from the [archived rows](../../research/b32/intent/README.md).

```powershell
python tools/lab/b32intent.py docs/research/b32/intent
```

## B32 source and scratch prefetch

Use separate copies of f829ee9 and git apply --unidiff-zero with [buffers.diff](../../research/b32/buffers/buffers.diff) or [order.diff](../../research/b32/buffers/order.diff), one patch per checkout. With x86-64-v3 release flags set, run this build command in each.

```powershell
cargo build --offline --locked --release --manifest-path tools/catalog/Cargo.toml --features phases --bin catalog --example edits --target-dir target/catalog
```

From the lab checkout with its three disposable trees run the [collector](b32buffers.md). INPUT_RELEASE and ORDER_RELEASE point to the respective target/catalog/release directories. Choose unused capture paths ending in inputs and order. Collection is serial and includes about 15 minutes of parked saves per build.

```powershell
python tools/lab/b32buffers.py target/b32/buffers/inputs $INPUT_RELEASE
python tools/lab/b32buffers.py target/b32/buffers/order $ORDER_RELEASE
```

The archived rows support a separate offline check.

```powershell
python tools/lab/b32buffers.py docs/research/b32/buffers/inputs
python tools/lab/b32buffers.py docs/research/b32/buffers/order
```

For the release check use a clean f829ee9 and a second copy with [reverse.diff](../../research/b32/buffers/reverse.diff) applied using git apply --unidiff-zero. Build --bins --examples in both with phases disabled. FORWARD and REVERSE are their release directories. Collect with the same unmodified client.

```powershell
foreach ($mode in 'warm','idle') {
    python tools/lab/b32pair.py "target/b32/buffers/release/$mode" $mode prime "$FORWARD/examples/edits.exe" "$FORWARD/catalog.exe" "$REVERSE/catalog.exe"
    if ($LASTEXITCODE) { throw $mode }
}
```

For existing runs call python tools/lab/b32pair.py with only the path to each archived release directory, warm or idle.

## B32 page order on wake

Prepare the disposable B32 trees and release flags as above. Use a clean ff155ff control and separate copies with [wake.diff](../../research/b32/wakerev/wake.diff) and [wake-trace.diff](../../research/b32/wakerev/wake-trace.diff) applied independently with `git apply --unidiff-zero`. The trace patch includes the policy. Build the ordinary control and wake variant with `cargo build --offline --locked --release --manifest-path tools/catalog/Cargo.toml --bin catalog --example edits`. Use separate release directories in the following commands. FORWARD and WAKE point to the ordinary binaries. PHASE and TRACE point to the control and diagnostic candidate built with the same command plus `--features phases`.

```powershell
foreach ($mode in 'warm','idle') {
    python tools/lab/b32pair.py "target/b32/wakerev/$mode" $mode prime-reverse "$FORWARD/examples/edits.exe" "$FORWARD/catalog.exe" "$WAKE/catalog.exe"
}
foreach ($mode in 'warm','idle') {
    python tools/lab/b32frame.py "target/b32/wakerev/phases/$mode" "$mode-hosts" "$PHASE/examples/edits.exe" "$PHASE/catalog.exe" "$TRACE/catalog.exe"
}
```

Use fresh output directories for collection. To regenerate the [published analysis](../../research/b32/wakerev/README.md) from existing data, run the following from the repository root with Python assertions enabled.

```powershell
$study = 'docs/research/b32/wakerev'
foreach ($mode in 'warm','idle') {
    python tools/lab/b32pair.py "$study/release/$mode"
    python tools/lab/b32frame.py "$study/phases/$mode"
}
python tools/lab/b32deadline.py $study
```

## B32 speculative and final stores

Prepare the same disposable trees and x86-64-v3 release environment used in preceding B32 trials. Start from 1c7c3ea for the control. Apply [stores.diff](../../research/b32/stores/stores.diff) with `git apply --unidiff-zero` to a separate checkout for the diagnostic client. Build the control using `cargo build --locked --offline --release --manifest-path tools/catalog/Cargo.toml --features phases --bin catalog --example edits`. Build the diagnostic client with the same command. CONTROL_PHASE and ROTATION point to the respective release directories. Only copy the client from the second build.

```powershell
$prefix = 'target/b32/stores'
New-Item -ItemType Directory "$prefix/trace/examples"
Copy-Item "$CONTROL_PHASE/catalog.exe" "$prefix/trace/catalog.exe"
Copy-Item "$ROTATION/examples/edits.exe" "$prefix/trace/examples/edits.exe"
python tools/lab/b32stores.py "$prefix/rotation" "$prefix/trace"
```

The [rotation](b32stores.md) includes four passes on each tree under both conditions. Run the [paired release comparison](b32pair.md) separately. Use the original 1c7c3ea control and a separate copy of 1c7c3ea with [client.diff](../../research/b32/stores/client.diff) applied via `git apply --unidiff-zero`, both built without the phases feature or diagnostic patch. CONTROL and CACHED point to those regular release directories. Use an empty destination for each collection.

```powershell
foreach ($mode in 'warm','idle') {
    python tools/lab/b32pair.py "$prefix/release/$mode" $mode client-long "$CONTROL/catalog.exe" "$CONTROL/examples/edits.exe" "$CACHED/examples/edits.exe"
}
```

Regenerate the [stored results](../../research/b32/stores/README.md) from the repository root with assertions enabled.

```powershell
$study = 'docs/research/b32/stores'
python tools/lab/b32stores.py "$study/rotation"
python tools/lab/b32stores.py "$study/release"
```

## B32 recent output buffers

Use the disposable trees and x86-64-v3 environment from the [store trial](#b32-speculative-and-final-stores). Run from the repository root. Prepare separate copies of the original 477ca34 client and host, the instrumented rotation client from 1c7c3ea with stores.diff and the adaptive client. For the original measured code, apply [policy.diff](../../research/b32/recency/policy.diff) with `git apply --unidiff-zero` to a clean 477ca34 checkout. Use the same compiler, options and paths for comparisons. Build with `cargo build --offline --locked --release --manifest-path tools/catalog/Cargo.toml --bin catalog --example edits`. Build diagnostics separately with `--features phases`. For the current adaptive client, add `--features experimental-staging` to its release build or use `--features phases,experimental-staging` for diagnostics. The feature is off by default. Keep all binaries for a capture unchanged. Use fresh output paths.

The original [store comparison](../../research/b32/stores/README.md) supplies the warm and 250 ms endpoints. For a fresh study use the same rotation client and diagnostic control host for the endpoints and the intermediate pauses. ROTATION points to the directory containing that pair. ADAPT_PHASE points to the diagnostic adaptive client in examples alongside the same diagnostic control host at its parent. CONTROL and ADAPT point to ordinary release directories without instrumentation.

```powershell
$p = 'target/b32/recency'
python tools/lab/b32stores.py "$p/endpoints" $ROTATION
python tools/lab/b32recency.py "$p/gaps" "$p/endpoints" $ROTATION
python tools/lab/b32recency.py "$p/mixed" $ADAPT_PHASE
foreach ($mode in 'warm','idle') {
    python tools/lab/b32pair.py "$p/release/$mode" $mode client-long "$CONTROL/catalog.exe" "$CONTROL/examples/edits.exe" "$ADAPT/examples/edits.exe"
}
python tools/lab/b32stores.py "$p/release"
python tools/lab/b32frame.py "$p/verify" verify $ADAPT
```

The [analysis](b32recency.md) uses the existing rotation endpoint files for the published [measurements](../../research/b32/recency/README.md). To regenerate them with assertions enabled, run the following.

```powershell
$p = 'docs/research/b32/recency'
python tools/lab/b32recency.py "$p/gaps" docs/research/b32/stores/rotation
python tools/lab/b32recency.py "$p/mixed"
python tools/lab/b32stores.py "$p/release"
python tools/lab/b32frame.py "$p/verify"
```
