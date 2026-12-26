# Build the fresh search hosts

[Script](../../../tools/lab/b26build.ps1)

Build the B22 SDK, then the separate Rust path example and two copies of the C driver. Verify import tables so only the dynamic host requires the Rust DLL. Run the PowerShell checks including the fresh file and directory commands. See [reproduction](README.md#b26).
