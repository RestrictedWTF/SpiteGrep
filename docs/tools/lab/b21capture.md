# B21 · Sampling Windows kernel stacks

[Controller](../../../tools/lab/b21capture.ps1) · [Sample join](b21stacks.md) · [Commands](README.md#b21)

Use one new directory per capture. From a normal-class shell, launch a separate elevated xperf controller. The recording requests `PROFILE` and `-stackwalk Profile` with kernel process, thread, loader, file, disk and hard-fault events. It leaves the global sampling rate alone. A `finally` block stops the controller's successful session on completion or after 55 seconds. The application runs outside the controller. Do not run this with another kernel recording active.

Both runs use the archived B20 phase-enabled server, launcher, seed 2100, CPython resize and 12 warmups. `dense` requests 6,000 measured edits at 1 ms idle. `idle` requests 120 at 250 ms. The client verifies paged answers and separate vectors. The controller records zero-loss counters and xperf resolves the kernel stack symbols from the pre-existing B5 cache. Allow several GB of local disk space. Keep ETLs, raw CSV dumps, controller logs, client and service clocks and symbol caches private.

These diagnostics describe the B20 baseline and have different sampling densities. The nine-case B21 campaign runs separately with no ETW logger or phase instrumentation.
