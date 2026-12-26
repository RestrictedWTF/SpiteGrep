# ASCII case-insensitive probes

[Source](../../../../crates/scan/src/fold.rs)

Build a lowercase copy and select two different positions by approximate byte rarity and distance. OR the letter bit at the chosen positions only when a lowercase ASCII letter is required. Compare both positions with AVX2 and visit candidate positions in order. The probes prove two-byte matches. For up to eight bytes a packed mask verifies candidates when eight source bytes are available. Longer patterns and tails use bytewise ASCII equality.

The callback returns the earliest useful next offset. Clear candidates before that offset, including in later blocks. This lets the engine skip redundant matches on a line already reported. Rejects clear just the lowest candidate bit. A scalar tail covers partial blocks. The caller is responsible for [Unicode eligibility](../../engine/src/case.md).
