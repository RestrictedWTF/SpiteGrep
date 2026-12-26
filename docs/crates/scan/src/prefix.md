# Common byte prefix

[Source](../../../../crates/scan/src/prefix.rs) · [Changed line spans](../../../tools/catalog/src/patch.md)

`common_prefix(a, b)` returns the byte count before the first mismatch, or the shorter length if both sequences agree that far. The inputs need no padding, terminator or alignment. An empty input gives zero.

The Archmage x86-64-v3 path tests eight 32-byte pairs per iteration. XOR identifies differences and an OR reduction lets a single vector zero test skip a matching 256-byte group. At the first group with a difference, compare 32 bytes at a time and find the first zero equality bit. The last partial vector uses the same scalar loop as the portable fallback. All loads use complete chunks of initialized slices.

Tests cover misaligned inputs, either input ending at every prefix length and every first differing position including high-bit changes.
