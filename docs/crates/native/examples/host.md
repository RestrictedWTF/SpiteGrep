# Rust benchmark host

[Example](../../../../crates/native/examples/host.rs)

Time construction separately, followed by one first call and 32 measurements. Check every total and compare each full result to the supplied bytes after timing. Warm cached counts use 1,024 checked calls per interval. See the [launcher](../../../tools/lab/b22.md).
