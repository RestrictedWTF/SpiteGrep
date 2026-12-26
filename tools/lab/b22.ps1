param([string]$Root,[string]$Oracle,[long]$MatchesExpected,[int]$Lines,[long]$Budget,[int]$Direct,[string]$Module = "$PSScriptRoot/../../target/embed/SpiteGrep")
$ErrorActionPreference = 'Stop'
$expected = [IO.File]::ReadAllBytes($Oracle)
$pattern = 'PyErr_SetString|PyErr_Format'
${buffer} = [byte[]]::new($expected.Length)
$times = [long[]]::new(35)
$clock = [Diagnostics.Stopwatch]::StartNew()
Import-Module $Module -ErrorAction Stop
$times[0] = $clock.ElapsedTicks
$clock.Restart()
$session = Open-SpiteGrep $Root -CacheBytes $Budget
$times[1] = $clock.ElapsedTicks
try {
    for ($i = 2; $i -lt 35; $i++) {
        $clock.Restart()
        if ($Lines) {
            if ($Direct -eq 2) { $size = $session.CopyLines($pattern, $buffer); $result = $buffer }
            elseif ($Direct) { $result = $session.Bytes($pattern) }
            else { $result = Find-SpiteGrep $session $pattern -Bytes }
        } else {
            if ($Direct) { $result = $session.Count($pattern) }
            else { $result = Find-SpiteGrep $session $pattern -Count }
        }
        $times[$i] = $clock.ElapsedTicks
        if ($Lines) {
            if ($Direct -eq 2 -and $size -ne $expected.Length) { throw "length" }
            if ($result -isnot [byte[]] -or ![Linq.Enumerable]::SequenceEqual[byte]($result, $expected)) { throw 'bad lines' }
        } elseif ($result -ne $MatchesExpected) { throw 'bad count' }
    }
} finally { Close-SpiteGrep $session }
foreach ($ticks in $times) { [long]($ticks * 1e9 / [Diagnostics.Stopwatch]::Frequency) }
