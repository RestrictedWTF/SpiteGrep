# PowerShell module

[Source](../../../tools/pwsh/SpiteGrep.psm1) · [Examples](../../../tools/pwsh/README.md)

Open resolves a literal filesystem path in the shell. Find returns a total, one byte array or decoded lines. Close disposes the session. The module loads the packaged binding and native DLL in the calling process.

## B26

Invoke-SpiteGrep resolves a filesystem provider path in the caller's current PowerShell location. Convert switches to ABI flags. Call the static method in process and emit the entire byte array as a single object or decode it into UTF-8 lines.

## B27

Import the binary Invoke-SpiteGrep cmdlet from the binding assembly into the script module's scope and explicitly re-export it. The three existing session commands remain functions.
