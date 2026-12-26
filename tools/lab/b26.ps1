param([string]$Root,[string]$Oracle,[string]$Pattern,[int]$Flags,[int]$Workers,[string]$Glob,[int]$Rounds,[int]$Direct)
$ErrorActionPreference = 'Stop'
$expected = [IO.File]::ReadAllBytes($Oracle)
if ($Glob -eq 'none') { $Glob = '' }
$invoke = @{
    Path = $Root
    Pattern = $Pattern
    Glob = $Glob
    Workers = $Workers
    Count = [bool]($Flags -band 1)
    IgnoreCase = [bool]($Flags -band 2)
    Bytes = $true
}
Import-Module "$PSScriptRoot/../../target/embed/SpiteGrep" -ErrorAction Stop
$clock = [Diagnostics.Stopwatch]::new()
for ($i = 0; $i -lt $Rounds; $i++) {
    $clock.Restart()
    if ($Direct) { $result = [SpiteGrep.Session]::SearchPath($Root, $Pattern, $Glob, $Flags, $Workers) }
    else { $result = Invoke-SpiteGrep @invoke }
    $elapsed = $clock.ElapsedTicks
    if ($result -isnot [byte[]] -or ![Linq.Enumerable]::SequenceEqual[byte]($result, $expected)) { throw 'bad bytes' }
    [long]($elapsed * 1e9 / [Diagnostics.Stopwatch]::Frequency)
}
