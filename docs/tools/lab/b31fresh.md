# Packaged executables

[Source](../../../tools/lab/b31fresh.py) · [Original method](b28.md) · [Report](../../research/b31/README.md)

Use the B28 runner with the packaged B31 CLI in place of PGO and keep the ordinary B28 executable. Compare both with bgrep and two ripgrep builds in four passes. Report paired savings for B31 against each of the four alternatives. Each pass has 60 literal samples, 25 log regex samples with output discarded, 15 single-worker folder samples, 25 default folder samples and 20 for each remaining command. The regex command emits matching lines to NUL. The rotation is exactly balanced over complete ten-round cycles. Blocks of 15 and 25 have a final partial cycle, so some arms occur slightly more often in particular positions. Each observed position is recorded. Compare executable hashes with the host and B28 reports.
