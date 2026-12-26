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

## Retained readers

Set `options.retain_handles = true` before opening a `Searcher` to retain up to eight shared read handles and queue five directory reads. This can interfere with writers that need exclusive access. With compatible writers, query after closing the save. The default keeps no shared file handles between searches.

A host with an idle loop can call `search.rearm()?` after consuming a result. This submits replacement directory reads for consumed slots. It requires no edit information and does no searching. If you skip it, the next automatic query performs the refill. Both paths still drain notifications and reread changed files.

## Editor-owned buffers

Use `editor::Editor` when the host owns every edit to a fixed set of files. It snapshots the directory once. It never watches or writes files. Reopen it on external changes, file creation, deletion, rename or lost edits.

```no_run
use spitegrep::{Options, editor::{Editor, Edit}};
let mut view = Editor::open("src", Options::default())?;
let batch = [Edit { offset: 0, remove: 0, insert: b"TODO\n".to_vec() }];
let revision = view.apply(0, "lib.rs", &batch)?;
let mut output = Vec::new();
let matches = view.lines_into("TODO", &mut output)?;
assert_eq!(revision, 1);
# Ok::<(), std::io::Error>(())
```

Supply the exact relative file path and a nonempty sorted batch of nonoverlapping byte ranges in pre-edit coordinates. A successful batch advances one global revision. A stale revision, unknown path or invalid range leaves the snapshot untouched. The revision starts at zero on every open. Use one writer and resynchronize after a restart or an ambiguous failure.

## Search the current filesystem

```no_run
use spitegrep::PathOptions;
let mut options = PathOptions::default();
options.globs.push("*.rs".to_owned());
options.ignore_case = true;
options.numbered = true;
let mut bytes = Vec::new();
let matched = options.search("src", "todo|fixme", &mut bytes)?;
# Ok::<(), std::io::Error>(())
```

Each call searches a regular file or directory and returns whether any line matched. A directory walk reads current ignore files. Globs are relative to the search root. The output writer receives CLI-style records with LF terminators. For per-file counts set `count` to true. Set `workers` to zero for automatic selection or 1–64 for a fixed limit. Use [the disk options](../../docs/crates/cli/src/disk.md) for a fresh read, or keep a Searcher for watched queries.
