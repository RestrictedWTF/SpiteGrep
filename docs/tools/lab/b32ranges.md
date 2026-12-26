# Comparing range construction

[Source](../../../tools/lab/b32ranges.py) · [Range replay](../catalog/examples/ranges.md) · [Results](../../research/b32/lines/README.md)

Use two release executables built with the same Rust flags and the identical replay source. Pass a fresh output directory, the 4 KiB control and the line-based example. Ten pairs alternate the process order. The analyzer validates 40 unique cases per pass and checks stable dimensions, patch counts and coverage. For each case divide each elapsed time by its inner iteration count and report the median across ten processes per implementation. Speedup divides the old median by the new median. The cohort summary gives the median of eight ratios. Recompute it without starting any executables by passing only the output directory.
