# Fresh path searches

[Source](../../../../crates/cli/src/disk.rs) · [Example](../../../../crates/cli/README.md#search-the-current-filesystem) · [Design](../../../decisions/0026-disk.md)

PathOptions owns the worker limit, glob overrides and plain search flags. Each call verifies the path, derives an automatic budget if requested, compiles the query, builds filters and runs the same input job as a one-shot CLI invocation. The caller supplies a writer. The returned bool records any match. A failed call may already have written data. The function never treats a path as an option or reads stdin.

Directories include paths in output. An explicit regular file bypasses glob and ignore filters. Set numbered for one-based line numbers, count for per-file matching line counts, text to preserve NUL or ignore_case for Unicode folding. Counts take precedence over numbering. Relative glob anchors are based at the supplied search root. The user chooses a stable root, worker budget, and output lifetime. There is no cache and no automatic subscription to changes.
