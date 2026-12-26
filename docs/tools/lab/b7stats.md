# B7 statistics

[Source](../../../tools/lab/b7stats.py)

Validate arm and round coverage including five negative warmups. Drop warmups when aggregating. Use medians and inclusive percentiles. For mappings, sum open through first scan within a trial before summarizing. Check launcher QPC phase sums. In each trace, classify intervals over 5 ms from process-end event to launcher completion as slow. Summarize waits only within that subset.

Check all tree cases, worker counts, slots and the alternating first query. Report warm measurements separately from cumulative milestones and shutdown. The two-count one-shot comparison sums both count launches within each round. It includes both exits. Persistent totals stop at receipt of the response. Resource columns use MiB and handles. The per-pattern milestones use half the rounds. The combined rows include both starting orders.
