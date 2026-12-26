param([switch]$Controller, [ValidateSet('dense','idle')][string]$Run='dense')
$ErrorActionPreference = 'Stop'
$folder = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot "..\..\target\b21\$Run"))
$tool = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Windows Kits\10\Windows Performance Toolkit\xperf.exe'
$file = Join-Path $folder 'kernel.etl'
$ready = Join-Path $folder 'ready'
$done = Join-Path $folder 'done'
if ($Controller) {
    if (Test-Path -LiteralPath $file) { throw 'Use a fresh trace directory' }
    $flags = 'PROC_THREAD+LOADER+PROFILE+FILE_IO+FILE_IO_INIT+DISK_IO+DISK_IO_INIT+HARD_FAULTS'
    $log = Join-Path $folder 'controller.txt'
    & $tool -on $flags -stackwalk Profile -BufferSize 1024 -MinBuffers 96 -MaxBuffers 256 -ClockType PerfCounter -f $file *> $log
    if ($LASTEXITCODE) { throw 'Kernel capture unavailable' }
    try {
        [IO.File]::WriteAllText($ready, '1')
        $timer = [Diagnostics.Stopwatch]::StartNew()
        while ($timer.Elapsed.TotalSeconds -lt 55 -and ![IO.File]::Exists($done)) {
            Start-Sleep -Milliseconds 100
        }
    } finally {
        & $tool -stop *>> $log
        if ($LASTEXITCODE) { throw 'Could not stop kernel logger' }
    }
    exit 0
}
python -c "import sys; sys.path.insert(0,'tools/lab'); import b19; b19.verify()"
if ($LASTEXITCODE) { throw 'Fixtures' }
New-Item -ItemType Directory -Path $folder | Out-Null
$shell = "$env:windir\System32\WindowsPowerShell\v1.0\powershell.exe"
$helper = Start-Process -FilePath $shell -WindowStyle Hidden -Verb RunAs -PassThru -ArgumentList "-NoProfile -NonInteractive -File ""$PSCommandPath"" -Controller -Run $Run"
try {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while (!(Test-Path -LiteralPath $ready)) {
        if ($helper.HasExited -or $timer.Elapsed.TotalSeconds -gt 20) { throw 'Kernel logger unavailable' }
        Start-Sleep -Milliseconds 50
    }
    Get-ChildItem Env:SPITE_* | ForEach-Object { Remove-Item -LiteralPath $_.PSPath }
    $env:SPITE_OBSERVE_PARK='1'
    $env:SPITE_NO_REPEAT='1'
    $env:SPITE_IDLE_ALL='1'
    $dense = $Run -eq 'dense'
    $env:SPITE_LARGE_IDLE_MS=if ($dense) { '1' } else { '250' }
    $rounds=if ($dense) { 6000 } else { 120 }
    $env:SPITE_PHASES=Join-Path $folder 'service.csv'
    & target/b20/launch.exe free $rounds 2100 delivery target/b20/b20trace.exe cpython idle-split-burst resize | Set-Content -Encoding ascii "$folder/client.csv"
    if ($LASTEXITCODE) { throw 'Benchmark failed' }
} finally {
    [IO.File]::WriteAllText($done,'1')
    if (!$helper.WaitForExit(30000) -or $helper.ExitCode) { throw 'Check trace controller' }
}
python -c "import sys; sys.path.insert(0,'tools/lab'); import b19; b19.verify()"
if ($LASTEXITCODE) { throw 'Fixture restoration' }
& $tool -i $file -o "$folder/stats.txt" -a tracestats
if ($LASTEXITCODE) { throw 'Trace stats' }
& $tool -merge $file "$folder/merged.etl"
if ($LASTEXITCODE) { throw 'Merge' }
$env:_NT_SYMCACHE_PATH = "$folder/cache"
$env:_NT_SYMBOL_PATH = (Resolve-Path target/b5/trace/symbols).Path
New-Item -ItemType Directory "$folder/cache" | Out-Null
& $tool -i "$folder/merged.etl" -symbols -o "$folder/dump.csv" -a dumper
if ($LASTEXITCODE) { throw 'Decode' }
