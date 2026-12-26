# PowerShell integration checks

[Script](../../../tools/pwsh/test.ps1)

Run in a fresh shell with and without caching. Exercise Unicode names and text, unterminated input, binary bytes, no matches, bad regexes, small destinations, invalid paths, watched edits, explicit reconciliation and use after disposal. The private temporary fixture is removed on exit.

B26 checks ignore overrides, per-file counts, numbered glob output, edits without refresh, empty byte arrays, raw bytes and invalid arguments. The test covers both the retained and fresh modes inside one process.
