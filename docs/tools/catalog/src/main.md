# Catalog commands

[Source](../../../../tools/catalog/src/main.rs) · [Reproduction](../../lab/README.md#b29)

Build requires an existing directory and a new destination outside it. A snapshot operation searches the saved generation. A live operation reads the directory again and reconciles by exact bytes. Commands use the raw byte engine, omit dot names and Windows reparse points, and require UTF-8 paths. They do not inherit the main command's ignore, glob or formatting options. Count prints one total, including zero. Lines prints relative path, colon and the selected line. Errors return a failing status. No match is a successful empty result.

This lab command is deliberately separate from the normal CLI and the session API. A saved generation can become stale. Use live mode to obtain data from the filesystem again.

## B31

[Snapshot sessions](../../../../tools/catalog/README.md#keep-a-snapshot-open) keep one mapping open. Words builds an index before the ready line. Rows supplies the same protocol without postings. Flush each frame. Parse commands independently so an invalid pattern cannot reuse an old result. Input termination closes the mapping. There is no watcher or worker thread.
