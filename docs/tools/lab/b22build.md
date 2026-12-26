# Native benchmark builds

[Script](../../../tools/lab/b22build.ps1)

Build the PowerShell package and Rust host. Compile one C source with clang-cl and link with each library using /MD. Verify import tables with llvm-readobj. Keep assertions enabled.
