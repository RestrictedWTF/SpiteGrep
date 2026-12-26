$ErrorActionPreference = 'Stop'
& "$PSScriptRoot/../pwsh/build.ps1"
cargo build --locked --profile embed -p spitegrep-native --example host
if ($LASTEXITCODE) { throw 'Rust host build failed' }
foreach ($name in 'static','dll') {
    $lib = if ($name -eq 'static') { 'spitegrep_native.lib' } else { 'spitegrep_native.dll.lib' }
    clang-cl /nologo /MD /O2 /W4 /WX /Icrates/native/include tools/lab/b22.c "/Fotarget/embed/$name.obj" "/Fetarget/embed/$name.exe" /link "target/embed/$lib" kernel32.lib ntdll.lib userenv.lib ws2_32.lib dbghelp.lib synchronization.lib
    if ($LASTEXITCODE) { throw "$name link failed" }
    $imports = llvm-readobj --coff-imports "target/embed/$name.exe"
    if ($LASTEXITCODE -or (($imports -match 'Name: spitegrep_native.dll').Count -ne [int]($name -eq 'dll'))) { throw "$name imports" }
}
