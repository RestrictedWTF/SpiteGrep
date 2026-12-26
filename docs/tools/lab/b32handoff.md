# Request handoff analysis

[Source](../../../tools/lab/b32handoff.py) · [Reproduction](README.md#b32-request-timing) · [Results](../../research/b32/handoff/README.md)

First rerun the [parked probe checks](b32gate.md) and match the recorded programs across burst and phases. Verify client and host timestamp order, valid event waits, timeout brackets and a complete partition of close through client completion for each measured reply. The dispatch intervals add up to the shared-clock difference. The independent client timer full_ns decides whether the sample missed.

- Before spans close through the start of publication.
- Handoff spans the start of publication through validated readiness on the host. Lower starts at the end of publication and clamps a negative difference to zero. Swap and signal are supplementary overlapping client intervals.
- Decode ends at handler entry. Drain, file operations, other refresh work, registered answer update, host publication and client completion follow.
- First_ns and last_ns are the two file stamp queries. Other is reader time outside both checks and data transfer. Compare includes all remaining refresh work outside file loading and draining.
- Lead is the time from the end of path preparation to the start of submission. Negative values indicate that preparation ended after submission. Blanks indicate no path preparation timestamp.

Intervals.csv reports µs, including for the two stamp columns whose names match raw duration fields. Waits.csv counts requests including those where the lower or upper handoff duration reached 30 µs. A peek means the liveness timeout expired at least once. Active means the mailbox was outside its sleep state when the client published. It makes no claim about CPU residency. CPU groups refer to the processor sampled at host entry. Groupings overlap. Late.csv reports individual misses with times in ns and labels the longest non-overlapping stage of each request. This locates a delay on the timeline. Its cause needs separate evidence.

Peeks.csv records the final check duration and how far it finished ahead of close. Endpoints.csv combines the two modes within each campaign and groups by each sampled processor position. Client_intervals counts late replies where the longest interval was before submission, between host publication and block application, or during final copying. The publication-to-application interval can also include host work. A processor sampled at an endpoint need not have executed the whole interval.
