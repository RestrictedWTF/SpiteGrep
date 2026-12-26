# B20 · Kernel capture

[Controller and measurement](../../../tools/lab/b20capture.ps1) · [Join](b20trace.md) · [Commands](README.md#b20)

Invoke in a separate Windows PowerShell process from the repository root. Use a fresh `target/b20/trace` directory for B19 and `target/b20/updated` for B20. The script creates each directory. Keep other kernel recordings stopped. The controller alone uses elevation for xperf. The regular parent verifies the fixtures, waits for the controller to report success, then launches CPython resize through the same normal-class launcher for both builds. The `done` file requests shutdown. The controller stops the logger in a finally block and has a 55-second recording limit.

Capture kernel process and thread events, image loads, context switches, dispatcher events, DPCs, interrupts, file operations, disk operations and hard faults with the performance counter clock. Use 1 MiB buffers and 96 to 256 buffers. The raw ETL, merged ETL, clock readings, event dump, application phase logs and controller messages may expose local activity. Keep them in ignored storage. The published data contains relative times, CPU numbers, fixture properties and binary digests.
