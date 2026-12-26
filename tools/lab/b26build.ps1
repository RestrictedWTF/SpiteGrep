$ErrorActionPreference = 'Stop'
& "$PSScriptRoot/b22build.ps1"
cargo build --locked --profile embed -p spitegrep-native --example path
if ($LASTEXITCODE) { throw 'Rust path host build failed' }
foreach ($name in 'static','dll') {
    $lib = if ($name -eq 'static') { 'spitegrep_native.lib' } else { 'spitegrep_native.dll.lib' }
    clang-cl /nologo /MD /O2 /W4 /WX /Icrates/native/include tools/lab/b26.c "/Fotarget/embed/path-$name.obj" "/Fetarget/embed/path-$name.exe" /link "target/embed/$lib" kernel32.lib ntdll.lib userenv.lib ws2_32.lib dbghelp.lib synchronization.lib
    if ($LASTEXITCODE) { throw "$name link failed" }
    $imports = llvm-readobj --coff-imports "target/embed/path-$name.exe"
    if ($LASTEXITCODE -or (($imports -match 'Name: spitegrep_native.dll').Count -ne [int]($name -eq 'dll'))) { throw "$name imports" }
}
& "$PSScriptRoot/../pwsh/test.ps1"
