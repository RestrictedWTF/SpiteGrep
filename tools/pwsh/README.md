# SpiteGrep in PowerShell

Run `./tools/pwsh/build.ps1` in Windows x64 PowerShell 7.2+ from a source checkout. Build and use with the same PowerShell runtime. The tested package uses PowerShell 7.7 on an x86-64-v3 processor. Import the packaged module directory instead of the source script. No profile edit or service installation is needed.

```powershell
Import-Module ./target/embed/SpiteGrep
$s = Open-SpiteGrep ./crates
try {
    Find-SpiteGrep $s 'TODO|FIXME'
    Find-SpiteGrep $s 'Searcher' -Count
    $raw = Find-SpiteGrep $s 'Searcher' -Bytes
    $s.Count('Searcher')
} finally {
    Close-SpiteGrep $s
}
```

Keep the session open across queries in the same shell. Each new session loads a directory snapshot. `-Workers 4` and `-CacheBytes 16777216` are the defaults. Zero bytes disables result reuse. Call `$s.Refresh()` to reconcile metadata explicitly. Dispose handles before leaving the host. The binding stays loaded for the process lifetime. Start a fresh shell to upgrade it.

Text output splits LF-delimited UTF-8 records and replaces malformed UTF-8. Use `-Bytes` for arbitrary content. To reuse a byte array, call `$written = $s.CopyLines($pattern, $buffer)`. Negative values give the required length with the sign reversed. Allocate a larger array and retry, checking the returned length again because files may have changed. Only the first `$written` bytes are current on success.

This searches one directory with SpiteGrep's [watched snapshot semantics](../../crates/cli/README.md). The binding requires UTF-8-compatible strings without embedded NULs. It preserves arbitrary bytes in raw results. It launches no CLI and has no shared daemon.

## Search a file or tree directly

```powershell
Invoke-SpiteGrep todo ./src -Glob '*.rs' -IgnoreCase -LineNumber
Invoke-SpiteGrep 'some literal' ./log.txt -Fixed -Count
[byte[]]$raw = Invoke-SpiteGrep 'error|warn' ./logs -Bytes -Workers 4
```

This compiled cmdlet resolves a filesystem path in the current PowerShell location and reads it again every time. It runs in the host using the native DLL. A search on a directory observes ignore rules unless `-NoIgnore` is specified. Use `-Hidden` to include hidden entries and `-Text` to treat binary input as text. Count mode returns CLI-style records for files with hits. Use `-Bytes` for the complete byte array. Without that switch the function emits decoded UTF-8 lines. Use the session commands to retain a snapshot between queries. The direct .NET equivalent for a one-worker count is `[SpiteGrep.Session]::SearchPath($absolutePath, 'error', '', 1, 1)`. It returns a byte array.
