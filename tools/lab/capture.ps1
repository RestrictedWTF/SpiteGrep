param([switch]$Tail,[switch]$Stacks)
if ($Stacks) { $Tail = $true }
$ErrorActionPreference = 'Stop'
$folder = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..\target\b5\trace'))
if ($Tail) { $folder = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..\target\b7\trace')) }
if ($Stacks) { $folder = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..\target\b7\stacks')) }
$tool = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Windows Kits\10\Windows Performance Toolkit\xperf.exe'
$file = Join-Path $folder 'kernel.etl'
if (-not (Test-Path -LiteralPath $tool -PathType Leaf)) { throw 'Missing xperf' }
if (Test-Path -LiteralPath $file) { throw 'Use a fresh trace directory' }
$flags = 'PROC_THREAD+LOADER+CSWITCH+DISPATCHER+PROFILE+FILE_IO+FILE_IO_INIT+DISK_IO+DISK_IO_INIT+HARD_FAULTS+ALL_FAULTS'
if ($Tail) { $flags = 'PROC_THREAD+LOADER+CSWITCH+DISPATCHER' }
$log = Join-Path $folder 'controller.txt'
$stack = if ($Stacks) { '-stackwalk','CSwitch' } elseif ($Tail) { @() } else { '-stackwalk','Profile' }
$limit = if ($Tail) { 25 } else { 12 }
& $tool -on $flags @stack -BufferSize 1024 -MinBuffers 96 -MaxBuffers 256 -ClockType PerfCounter -f $file *> $log
if ($LASTEXITCODE -ne 0) { exit 1 }
try {
    [IO.File]::WriteAllText((Join-Path $folder 'ready'), '1')
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt $limit -and -not [IO.File]::Exists((Join-Path $folder 'done'))) {
        Start-Sleep -Milliseconds 40
    }
} finally {
    & $tool -stop *>> $log
    if ($LASTEXITCODE -ne 0) { throw 'Could not stop kernel session' }
}
