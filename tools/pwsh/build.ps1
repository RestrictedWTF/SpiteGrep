$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '../..')
try {
    cargo build --locked --profile embed -p spitegrep-native
    if ($LASTEXITCODE) { throw 'Native build failed' }
    $output = New-Item -Force -ItemType Directory target/embed/SpiteGrep
    $binding = Join-Path $output.FullName 'SpiteGrep.Binding.dll'
    $temp = Join-Path $output.FullName ("binding-" + [guid]::NewGuid() + ".dll")
    Add-Type -LiteralPath (Resolve-Path tools/pwsh/Session.cs).Path -OutputAssembly $temp -ErrorAction Stop
    Move-Item -LiteralPath $temp -Destination $binding -Force
    Copy-Item -LiteralPath tools/pwsh/SpiteGrep.psm1, target/embed/spitegrep_native.dll -Destination $output
} finally { Pop-Location }
