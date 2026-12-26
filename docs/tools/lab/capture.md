# Kernel logger controller

[Source](../../../tools/lab/capture.ps1)

The [launcher](trace_run.md) asks Windows to elevate this PowerShell controller only. It starts the Windows Performance Toolkit kernel logger with a performance-counter clock, process, thread, image, scheduling, fault, file, disk and CPU sample events. Stack walks are requested for profile samples. Use a fresh target/b5/trace and leave existing traces undisturbed. A failed start exits without stopping an existing logger.

The controller signals readiness to the non-elevated launcher, waits up to 12 seconds for completion, then stops the logger in a finally block. Keep the trace, text dumps, symbol cache and process timestamps local. The trace covers the whole system and can contain unrelated process information and private paths.

For B7, `-Tail` selects target/b7/trace with process, thread, image, context-switch and dispatcher events. `-Stacks` selects target/b7/stacks and adds context-switch stacks. The controller waits at most 25 seconds in either case. [Tail procedure](tail.md).
