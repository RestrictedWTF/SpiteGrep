#Requires -Version 7.2
if (-not $IsWindows -or [System.Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture -ne 'X64') {
    throw 'SpiteGrep requires PowerShell on Windows x64.'
}
if (-not ('SpiteGrep.Session' -as [type])) {
    Add-Type -LiteralPath (Join-Path $PSScriptRoot 'SpiteGrep.Binding.dll') -ErrorAction Stop
}
[SpiteGrep.Session]::Load((Join-Path $PSScriptRoot 'spitegrep_native.dll'))

function Open-SpiteGrep {
    [CmdletBinding()]
    param(
        [Parameter(Position=0)][string]$Path = '.',
        [ValidateRange(1,64)][int]$Workers = 4,
        [uint64]$CacheBytes = 16MB
    )
    $root = Get-Item -LiteralPath $Path -Force -ErrorAction Stop
    if ($root -isnot [System.IO.DirectoryInfo]) { throw 'Expected a filesystem directory.' }
    [SpiteGrep.Session]::new($root.FullName, $Workers, $CacheBytes)
}

function Find-SpiteGrep {
    [CmdletBinding(DefaultParameterSetName='Text')]
    param(
        [Parameter(Mandatory,Position=0)][SpiteGrep.Session]$Session,
        [Parameter(Mandatory,Position=1)][AllowEmptyString()][string]$Pattern,
        [Parameter(ParameterSetName='Count')][switch]$Count,
        [Parameter(ParameterSetName='Bytes')][switch]$Bytes
    )
    if ($Count) { return $Session.Count($Pattern) }
    $data = $Session.Bytes($Pattern)
    if ($Bytes) { return ,$data }
    if ($data.Length) {
        [Text.Encoding]::UTF8.GetString($data, 0, $data.Length - 1).Split([char]10)
    }
}

function Close-SpiteGrep {
    [CmdletBinding()]
    param([Parameter(Mandatory,Position=0)][SpiteGrep.Session]$Session)
    $Session.Dispose()
}

function Invoke-SpiteGrep {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory,Position=0)][AllowEmptyString()][string]$Pattern,
        [Parameter(Position=1)][string]$Path = '.',
        [string]$Glob,
        [ValidateRange(0,64)][int]$Workers = 0,
        [switch]$Count,
        [switch]$IgnoreCase,
        [switch]$Fixed,
        [switch]$LineNumber,
        [switch]$Hidden,
        [switch]$NoIgnore,
        [switch]$Text,
        [switch]$Bytes
    )
    $provider = $null
    $drive = $null
    $root = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path, [ref]$provider, [ref]$drive)
    if ($provider.Name -ne 'FileSystem') { throw 'Expected a filesystem path.' }
    $flags = [int]$Count.IsPresent + 2*[int]$IgnoreCase.IsPresent + 4*[int]$Fixed.IsPresent + 8*[int]$LineNumber.IsPresent +
        16*[int]$Hidden.IsPresent + 32*[int]$NoIgnore.IsPresent + 64*[int]$Text.IsPresent
    $data = [SpiteGrep.Session]::SearchPath($root, $Pattern, $Glob, $flags, $Workers)
    if ($Bytes) { return ,$data }
    if ($data.Length) {
        [Text.Encoding]::UTF8.GetString($data, 0, $data.Length - 1).Split([char]10)
    }
}

Export-ModuleMember -Function Open-SpiteGrep, Find-SpiteGrep, Close-SpiteGrep, Invoke-SpiteGrep
