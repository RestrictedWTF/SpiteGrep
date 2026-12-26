param([switch]$Stacks)
$ErrorActionPreference = 'Stop'
$trace = if ($Stacks) { 'target/b7/stacks' } else { 'target/b7/trace' }
$mode = if ($Stacks) { '-Stacks' } else { '-Tail' }
$rounds = if ($Stacks) { 150 } else { 300 }
$seed = if ($Stacks) { 705 } else { 704 }
New-Item -ItemType Directory -Path $trace | Out-Null
$controller = (Resolve-Path 'tools/lab/capture.ps1').Path
$shell = "$env:windir\System32\WindowsPowerShell\v1.0\powershell.exe"
$helper = Start-Process -FilePath $shell -WindowStyle Hidden -Verb RunAs -PassThru -ArgumentList "-NoProfile -NonInteractive -File ""$controller"" $mode"
try {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while (!(Test-Path "$trace/ready")) {
        if ($helper.HasExited -or $timer.Elapsed.TotalSeconds -gt 10) { throw 'kernel logger unavailable' }
        Start-Sleep -Milliseconds 40
    }
    & target/release/launch.exe 8 $rounds $seed tail target/b7/entry.exe "$trace/runs.csv" | Set-Content -Encoding ascii "$trace/observed.csv"
    if ($LASTEXITCODE) { throw 'launch failed' }
} finally {
    New-Item -ItemType File -Path "$trace/done" | Out-Null
    if (!$helper.WaitForExit(40000) -or $helper.ExitCode) { throw 'check trace controller' }
}
xperf -i "$trace/kernel.etl" -o "$trace/stats.txt" -a tracestats
if ($LASTEXITCODE) { throw 'trace statistics' }
xperf -merge "$trace/kernel.etl" "$trace/merged.etl"
if ($LASTEXITCODE) { throw 'merge' }
[string[]]$resolve = if ($Stacks) { '-symbols' } else { @() }
xperf -i "$trace/merged.etl" @resolve -o "$trace/dump.csv" -a dumper
if ($LASTEXITCODE) { throw 'dump' }
