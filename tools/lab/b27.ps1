param([string]$Module, [string]$Root, [int]$Rounds, [int]$Direct, [string]$Kind)
$ErrorActionPreference = 'Stop'
$clock = [Diagnostics.Stopwatch]::StartNew()
Import-Module $Module
$import = $clock.ElapsedTicks
$command = Get-Command Invoke-SpiteGrep
if ($command.CommandType.ToString() -ne $Kind) { throw 'wrong command type' }
$times = [long[]]::new($Rounds)
$file = Join-Path $Root 'live.txt'
$a = [IO.File]::ReadAllBytes((Join-Path $Root 'a.txt'))
$b = [IO.File]::ReadAllBytes((Join-Path $Root 'b.txt'))
[IO.File]::WriteAllBytes($file, $a)
for ($i = 0; $i -lt $Rounds; $i++) {
    if (($i % 20) -eq 0) {
        if (($i % 40) -eq 0) { $expected = [byte[]](49,10); [IO.File]::WriteAllBytes($file, $a) }
        else { $expected = [byte[]](50,10); [IO.File]::WriteAllBytes($file, $b) }
    }
    $clock.Restart()
    if ($Direct) { $result = [SpiteGrep.Session]::SearchPath($file, 'hit', '', 1, 1) }
    else { $result = Invoke-SpiteGrep hit $file -Count -Bytes -Workers 1 }
    $times[$i] = $clock.ElapsedTicks
    if ($result -isnot [byte[]] -or ![Linq.Enumerable]::SequenceEqual[byte]($result, $expected)) { throw 'stale or incorrect result' }
}
[long]($import * 1e9 / [Diagnostics.Stopwatch]::Frequency)
foreach ($ticks in $times) { [long]($ticks * 1e9 / [Diagnostics.Stopwatch]::Frequency) }
