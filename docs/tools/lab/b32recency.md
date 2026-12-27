# b32recency.py

[Results](../../research/b32/recency/README.md) · [Commands](README.md#b32-recent-output-buffers) · [Store controls](b32stores.md) · [Trace clocks](b32trace.md)

## Fixed gaps

Use the diagnostic client and service from the store rotation. The middle pauses are 2, 8, 32 and 64 ms. Supply the original rotation directory for 0 and 250 ms. Each tree gets four passes at each pause. The client verifies a sleeping listener before each nonzero pause's save.

The previous CSV row must be the preceding serial and round of the same seed and workload. Warmups supply the preceding row for round zero. The three searches that reset a trial are never used as predecessors here. Calculate the gap between successive send markers, measured in the client. It includes the preceding answer, validation, any requested pause and the new save. Record the previous query to separate changes from repetitions. Require all four policies to see the same transition, edit, hit count and output dimensions.

- intervals.csv counts send gaps shorter than 600 µs under recent. This is a proxy for the interval between policy decisions. It does not test pointer equality. The table includes all four policies by query and preceding query.
- pairs.csv compares staging with cached stores against streaming on the same edit. A negative signed difference favors cached staging. Both clients use streaming for eligible final appends.

## Mixed gaps

Use a diagnostic build with `phases,experimental-staging` and a fixed prime host. Each 12-save cycle contains seven unpaused saves and one each with 2, 8, 32, 64 and 250 ms pauses. A run covers all nine workloads and both seeds with 12 warmups and 36 measured saves per seed. Check the requested interval and elapsed pause, serial, complete phase order, true read and absence of rescans. A cached selection must be possible within the interval from the preceding stage end to current send. The trace flag records the branch choice. Small answers can return early without issuing any vector stores. coverage.csv counts policy selections and query transitions.

For the full release gate, use the [paired launcher](b32pair.md) with client-long and the [rebuilt pair](b32frame.md). Only the application timer from close to a complete private answer determines a post-close miss.
