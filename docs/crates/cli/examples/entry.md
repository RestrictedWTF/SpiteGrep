# Instrumented command

[Source](../../../../crates/cli/examples/entry.rs)

Compile the CLI source into a separate example and invoke its argument parser and execution path. Read QueryPerformanceCounter on entry to Rust main and immediately after the command returns. Write both ticks to stderr after taking the second timestamp. The [parent](../../../tools/lab/windows.md) samples the same counter. This adds diagnostics and changes binary layout, so uninstrumented launches are measured separately.
