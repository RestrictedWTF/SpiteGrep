# In-process automatic search

[Source](../../../../crates/cli/examples/local.rs) · [Replay driver](../../../tools/lab/b12local.md)

This lab example links the public [Rust library](../src/lib.md) and opens an owned, watched tree with eight query slots, line caching and the default 16 MiB budget. Load the edit variants, schedule and independent oracle before the first edit. The writer knows the edited path. The caller supplies only the pattern and a reusable result buffer to `Searcher::lines_into`. Start after the final write returns, run the normal notification and query paths and copy every output chunk into a reusable vector. Stop after the session returns. Validate all bytes and counts, check an immediate repeat and restore the inputs.

Use only the disposable B10 fixtures. The example measures a Rust caller in the writer process. The CLI still uses its ordinary IPC channel. This experiment excludes process launch, connection setup and writing the file.
