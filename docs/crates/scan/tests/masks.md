# Classifier parity

[Source](../../../../crates/scan/tests/masks.rs)

Compare every available vector backend with scalar words for both modes, 32 starting offsets, lengths 0 through 130 and the three tile-edge lengths. Include binary bytes, LF probes, duplicated key bytes and a nonzero initial output. Compare every mask bit including unused tail lanes.
