# Classifier parity

[Source](../../../../crates/scan/tests/masks.rs)

Compare every available vector backend with scalar words for both modes, 32 starting offsets, lengths 0 through 130 and the three tile-edge lengths. Include binary bytes, LF probes, duplicated key bytes and a nonzero initial output. Compare every mask bit including unused tail lanes.

B3 checks ordered direct start positions against a scalar iterator over every length through 256 bytes at 32 offsets. Include keys with equal bytes, NUL and 0xff.

B4 checks all offset pairs through position 31, including views shorter than the probe, partial and complete vectors, matching shared keys, distinct alternatives and binary bytes. Compare every emitted start against scalar evaluation. Assert that changes in input distribution can change the selected strategy and positions.
