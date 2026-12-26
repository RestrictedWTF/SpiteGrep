# Incremental search statistics

[Source](../../../tools/lab/b8stats.py)

Validate arm and slot coverage, version, expected matched-line count and query order. Require refresh timestamps only for arms with a separate acknowledgment. Zero in raw data indicates an unavailable measurement. Drop negative warmups. Report median and inclusive p95 in milliseconds. Derive search time by subtracting the refresh timestamp from the total within a request. For the isolated service, add write time and first response within each trial.

Pair equal-round observations for selected ratios. A value above one favors the denominator. Use the [B4 bootstrap](b4stats.md) on paired ratios for 95% intervals. Intervals reflect within-run sampling variability. Treat the two four-worker shuffles as separate runs.
