# SpiteGrep

A watched directory search library for x86-64-v3 Windows. Add `spitegrep = { path = "SpiteGrep/crates/cli" }` under dependencies and use a release build.

```no_run
use spitegrep::{Options, Searcher};
let mut options = Options::default();
options.workers = 4;
let mut search = Searcher::with_options("src", options)?;
let mut output = Vec::new();
let matches = search.lines_into("TODO|FIXME", &mut output)?;
let total = search.count("TODO")?;
# Ok::<(), std::io::Error>(())
```

`Searcher::open` uses four workers, eight compiled queries and a 16 MiB result cache. Workers and query capacity accept 1 through 64. Set `cache_bytes` to zero to disable result caching. Snapshot bytes and optional lazy trigram signatures use additional memory. Drop the searcher to stop its watcher and workers.

Calls drain pending notifications first. `refresh` requests a metadata reconciliation. Close edits before querying and retry transient sharing errors. This is a watched snapshot, with no atomicity across concurrent writes. Keep the working directory fixed for relative roots. Dot entries and reparse points are skipped. Patterns are UTF-8 regexes over LF-delimited bytes. Both operations return the number of matching lines. `lines_into` replaces its buffer with path-prefixed lines ending in LF, preserves raw content bytes and clears the buffer on error.
