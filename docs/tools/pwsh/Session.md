# Managed binding

[Source](../../../tools/pwsh/Session.cs) · [Usage](../../../tools/pwsh/README.md)

Resolve the packaged library once and check its ABI. The SafeHandle subclass serializes disposal, searches, refresh and byte copies on the same lock. No native pointer escapes. Bytes creates a new array. CopyLines accepts reusable storage and reports insufficient capacity without partial writes.

## B26

SearchPath validates strings and passes a null glob when absent. A local error buffer avoids shared mutable state. Copy the result to a new managed byte array with checked size conversion and release native storage in finally.

## B27

The binding also implements InvokeSpiteGrepCommand, a PSCmdlet. PowerShell binds switches and validates the worker limit. ProcessRecord resolves the provider path, builds ABI flags and calls SearchPath. WriteObject sends a byte array as a single pipeline object or emits one UTF-8 string per LF-delimited record.
