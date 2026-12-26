# Adaptive literal probes

[Source](../../../../crates/scan/src/probe.rs)

Given two nonempty literals, sample the first 64 bytes of each of eight equally spaced spans in the current buffer. Initialize each byte frequency with one pseudocount. Buffers below 512 bytes and alternatives with fewer than two comparable positions use the first byte. Distinct first bytes whose combined smoothed count is at most six also stay on that path.

Consider positions i and j in the shorter literal, up to 32 bytes. Approximate the frequency of a pair by multiplying the two sampled frequencies. Sum both branches unless both require the same pair. Use the lowest-scoring pair if the estimated density is less than one quarter of the first-byte estimate. Otherwise use the original first-byte scan. These heuristic thresholds are fixed. Sampling never eliminates a match on its own.

The AVX2 loop compares two shifted slices at identical lane indices. Both slices contain exactly length minus j accessible positions. Require both bytes from one alternative, then combine alternatives. Matching probe bytes shared across alternatives need only two comparisons. Iterate the movemask from low to high and use scalar checks for the tail. The callback receives the proposed start of the entire literal. Every real match fits both required positions. The [engine](../../engine/src/lib.md) checks the complete literal and handles duplicates on a line.
