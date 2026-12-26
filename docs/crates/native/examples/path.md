# Rust disk benchmark host

[Source](../../../../crates/native/examples/path.rs) · [Harness](../../../tools/lab/b26.md)

Decode the fixed command arguments outside timing. Build one PathOptions value. Each timed call uses a new output vector, reads the path and returns all records. Assert hit status and byte equality before emitting each elapsed duration in nanoseconds.
