# B21 · Sampled profile join

[Source](../../../tools/lab/b21stacks.py) · [Recorded groups](../../research/b21/stacks.csv) · [B20 calibration method](b20trace.md)

Use the native clock reader to align process start events on the QPC and xperf timelines. Require the two origins to agree within 1 µs, zero lost events and buffers, the expected profile interval and the recorded job shape. Each row uses the launcher's close timestamp and the ordered service phases. Ignore warmups and trailing checks. Match each sampled profile event to stack frames by initial thread and whole-microsecond timestamp. Boundary-near samples can fall in a neighbouring phase due to timestamp rounding.

For the service, `send` includes sampled work from close until handler entry. End service attribution at handler return. For the client, `waiting` includes everything from close through private answer readiness, including local application. `copy` spans private readiness through the finished vector. Counts refer to sample hits in a phase. A sample can contain several named functions, and several samples can fall in one request. `late_pages` counts hits on transactions whose page timer reached 100 µs.

The public rows contain a filtered sequence of resolved Windows symbols, total stack depth, CPU number, workload fields and relative timing. Frame indicators use case-insensitive substring matches. The public summary checks the indicators against the visible symbol names. Stack depth includes frames omitted from the published list, such as application frames without public symbols. Presence on a stack measures inclusive association, without assigning exclusive cost to a particular layer or driver.

At a 1 ms sampling interval, many complete queries occur between samples. The dense capture provides more opportunities to observe the read path. The long-idle sample is too small to estimate a distribution. Use [B20 event timings](../../research/b20/README.md) for duration and dispatch evidence.
