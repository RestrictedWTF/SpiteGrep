# Two-program literal replication

[Source](../../../tools/lab/b12literal.py) · [First comparison](b12.md)

Check executable and log digests against the first comparison. Run two opposite orders of 600 paired rounds with five excluded warmups each. Alternate first position each round. Verify stdout before and after each pass. Use the same launch timer, NUL output, CPU and `-j1 -c ERROR` command as the original literal series. Resample paired rounds 5,000 times, calculating the difference between the two p95s in each resample. The three rows report each pass and their pool. Keep this replication separate from the five-program series.
