# Catalog commands

[Source](../../../../tools/catalog/src/main.rs) · [Reproduction](../../lab/README.md#b29)

Build requires an existing directory and a new destination outside it. A snapshot operation searches the saved generation. A live operation reads the directory again and reconciles by exact bytes. Commands use the raw byte engine, omit dot names and Windows reparse points, and require UTF-8 paths. They do not inherit the main command's ignore, glob or formatting options. Count prints one total, including zero. Lines prints relative path, colon and the selected line. Errors return a failing status. No match is a successful empty result.

This lab command is deliberately separate from the normal CLI and the session API. A saved generation can become stale. Use live mode to obtain data from the filesystem again.

## B31

[Snapshot sessions](../../../../tools/catalog/README.md#keep-a-snapshot-open) keep one mapping open. Words builds an index before the ready line. Rows supplies the same protocol without postings. Flush each frame. Parse commands independently so an invalid pattern cannot reuse an old result. Input termination closes the mapping. There is no watcher or worker thread.

## B32

Use index to create an occurrence sidecar, mapped-session to open it with a source archive, and watch-session for a current root. The [user guide](../../../../tools/catalog/README.md) documents the optional handle policy and tracked commands. The old snapshot-session and live commands continue to work without a sidecar.

The serve command waits for a source archive, posting table, root and local endpoint name, then starts the [shared memory host](live.md#shared-memory-host). It accepts the same optional retain flag as watch-session.

The final serve argument accepts retain or signal. Omitting it reopens changed files. Signal selects [serve_signaled](live.md#optional-read-signals) and implies retained readers. Unsupported roots fail before ready. This setting applies only to the independent service.

The optional prime argument of serve passes the already validated source mapping to Watched::serve_primed. It has the same NTFS and writer restrictions as signal. Reopening remains the default. The prime option adds no wire protocol, service process or installation.
