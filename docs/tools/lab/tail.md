# ETW launch analysis

[Trace script](../../../tools/lab/tail.ps1) · [Parser](../../../tools/lab/tail.py) · [Controller](capture.md)

The script starts the elevated logger in a fresh folder, runs the ordinary Rust launcher, signals completion in a finally block and checks the controller result. Extract loss statistics, merge and dump with xperf. `-Stacks` adds context-switch stacks, reduces the run length, and requests symbol resolution.

Pair each launch with its process start and end in chronological order. Check the child PID and select exactly one [raw QPC process start](native/clock.md) inside that launch window. PID reuse is frequent. Use this anchor to position body and parent completion on the dump clock. Reject missing or mismatched process lifetimes.

Clip the launcher's main-thread switch-out intervals to the time from the child process-end event to parent completion. Use ReadyThread to split a wait into blocked and runnable time. Keep unmatched waits separate. Identify the longest interval and whether the child was the waking context. Independently find the longest child switch-out to readiness in that window. These intervals can overlap.

With `--driver NAME.sys`, match the child thread's next switch-in by thread ID, process lifetime and timestamp. Require the supplied module between KeWaitForSingleObject and PspCallProcessNotifyRoutines, followed by PspExitProcess, before labeling that wait `driver_wait`. Record only aggregate timings, classes and flags per launch. The trace cannot reveal the driver's internal reason for waiting.
