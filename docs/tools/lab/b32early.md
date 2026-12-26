# B32 · Early file reads

[Analyzer](../../../tools/lab/b32early.py) · [Trace join](b32trace.md) · [Trial and limits](../../research/b32/early/README.md)

Run `python tools/lab/b32early.py docs/research/b32/early` to validate the five CPython captures offline and rebuild results.csv and stages.csv. Each run contains 216 measured requests. The timed driver checks reply contents against the independent expected bytes. The analyzer checks the same dimensions, payload, inputs, masks and queries across runs. Candidate 0 means no surviving read, 1 a failed stamp check, 2 a byte-checked shadow and 3 reuse. Only the last case can have no post-dispatch transfer.

The grouped summary reports how many host entries ran on the lower Windows efficiency class, how many early transfers were attempted, how many copies matched the later full read, how many were consumed and how many callbacks ran after close. One request may try twice. A callback can run wholly after close. Spill is the intersection of preparation and dispatch. Transfer, preparation and dispatch clocks overlap in different modes. Do not add them together.
