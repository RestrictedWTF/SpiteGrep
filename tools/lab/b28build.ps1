param([string]$Directory = 'target/b28')
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PWD $Directory))
$triple = 'x86_64-pc-windows-msvc'
$raw = Join-Path $root 'counters'
$profile = Join-Path $root 'merged.profdata'
if (Test-Path $raw) { throw 'Select an unused output directory to keep training runs separate.' }
New-Item -ItemType Directory -Path $raw -Force | Out-Null
function Build-SpiteVariant([string]$Name, [string]$Flags) {
    $env:RUSTFLAGS = "-C target-cpu=x86-64-v3 $Flags".Trim()
    cargo build --locked --release --target $triple --target-dir "$root/build" -p spitegrep --features native
    if ($LASTEXITCODE) { throw "$Name build failed" }
    Copy-Item "$root/build/$triple/release/spitegrep.exe" "$root/$Name.exe"
}
$oldFlags = $env:RUSTFLAGS
$oldProfile = $env:LLVM_PROFILE_FILE
try {
    Build-SpiteVariant 'control' ''
    Build-SpiteVariant 'instrumented' "-Cprofile-generate=$raw"
    $env:LLVM_PROFILE_FILE = "$raw/%m.profraw"
    python tools/lab/b28train.py "$root/instrumented.exe" "$root/training"
    if ($LASTEXITCODE) { throw 'training failed' }
    $env:LLVM_PROFILE_FILE = $oldProfile
    llvm-profdata merge -o $profile $raw
    if ($LASTEXITCODE) { throw 'merge failed' }
    llvm-profdata show $profile
    if ($LASTEXITCODE) { throw 'invalid profile' }
    Build-SpiteVariant 'pgo' "-Cprofile-use=$profile"
} finally {
    $env:RUSTFLAGS = $oldFlags
    $env:LLVM_PROFILE_FILE = $oldProfile
}
