#Requires -Version 7.2
param([string]$Module = "$PSScriptRoot/../../target/embed/SpiteGrep")
$ErrorActionPreference = 'Stop'
Import-Module $Module
$dir = [IO.Directory]::CreateTempSubdirectory('spitegrep-test-')
$root = $dir.FullName
$file = Join-Path $root 'λ.txt'
function Assert-Rejected([scriptblock]$Action) {
    try { & $Action } catch { return }
    throw 'Expected a failure'
}
try {
    [IO.File]::WriteAllText($file, "alpha λ`nbeta")
    Assert-Rejected { Open-SpiteGrep $file }
    foreach ($budget in 0,16MB) {
        $s = Open-SpiteGrep $root -CacheBytes $budget
        try {
            if ((Find-SpiteGrep $s 'λ') -cne "${file}:alpha λ") { throw 'text' }
            if ((Find-SpiteGrep $s 'beta' -Count) -ne 1) { throw 'unterminated' }
            if ((Find-SpiteGrep $s 'absent' -Bytes).Length -ne 0) { throw 'empty' }
            Assert-Rejected { Find-SpiteGrep $s '[' }
            Assert-Rejected { $s.Count("alpha`0beta") }
            $snapshot = Find-SpiteGrep $s 'beta' -Bytes
            $small = [byte[]]::new(1)
            if ($s.CopyLines('beta',$small) -ne -$snapshot.Length -or $small[0]) { throw 'capacity' }
            $large = [byte[]]::new($snapshot.Length)
            if ($s.CopyLines('beta',$large) -ne $snapshot.Length -or [Convert]::ToHexString($snapshot) -ne [Convert]::ToHexString($large)) { throw 'copy' }
            [IO.File]::WriteAllBytes($file, [byte[]](97,0,255,10))
            if ($s.Count('beta') -ne 0) { throw 'stale' }
            if (![Convert]::ToHexString($s.Bytes('a')).EndsWith('6100FF0A')) { throw 'raw' }
            $s.Refresh()
            if ($s.Count('^a') -ne 1) { throw 'refresh' }
            [IO.File]::WriteAllText($file, "alpha λ`nbeta")
            if ($s.Count('beta') -ne 1) { throw 'restore' }
        } finally { Close-SpiteGrep $s }
        Assert-Rejected { $s.Count('alpha') }
        Close-SpiteGrep $s
    }
} finally { $dir.Delete($true) }
'PowerShell session checks passed'
