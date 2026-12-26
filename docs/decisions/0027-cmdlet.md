# 0027 · Compile Invoke-SpiteGrep into the managed binding

Accepted. Export a binary cmdlet from the assembly already loaded by the module. Keep the command name, provider path resolution, byte array and decoded line output. Keep the session lifecycle functions as script functions. Use the existing DLL contract. The module is built for the host PowerShell runtime, so restart the host before loading a different native build.

[Measured calls](../research/b27/README.md) show lower median, p95 and first-call costs than the script function with identical native code. The direct static method remains useful for applications with fully resolved paths. Import and JIT costs remain visible and make host reuse essential.
