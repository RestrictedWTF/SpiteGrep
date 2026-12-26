# Instrumented command

[Source](../../../../crates/cli/examples/entry.rs)

Link the library and invoke its [command runner](../src/command.md) directly from a separate example. Read QueryPerformanceCounter on entry to Rust main and immediately after the command returns. Write both ticks to stderr after taking the second timestamp. The [parent](../../../tools/lab/windows.md) samples the same counter. This adds diagnostics and changes binary layout, so uninstrumented launches are measured separately.

If `SPITE_MEASURE_MODULE` names a DLL, append a third field indicating whether GetModuleHandleW finds it in this process. Perform the lookup after the body timestamp. Its cost and marker formatting fall in the final interval. Without that variable the original two-field format remains available.
