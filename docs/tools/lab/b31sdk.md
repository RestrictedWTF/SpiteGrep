# Windows SDK packaging

[Source](../../../tools/lab/b31sdk.py) · [Instructions](README.md#b31)

Supply the embed profile directory, CLI executable, catalog executable and a new output ZIP path. Collect the static library, DLL, import library, C header, two C examples, managed binding and PowerShell module. Verify the module and application copies of the native DLL agree. Embed the native, PowerShell and catalog guides with repository links for external files. Exclude corpora and archives. Store per-entry SHA-256 values, set a fixed ZIP timestamp and read back every file.

This packages existing build outputs. Keep a consistent build and toolchain. Rust hosts use the source checkout. The two C examples search the bundled header. Build each one with each link command and check the import table. Only the dynamically linked examples should import spitegrep_native.dll. B31 was tested with PowerShell 7.7. The archive has no installer or profile changes.
