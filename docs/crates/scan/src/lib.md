# Pair classification

[Source](../../../../crates/scan/src/lib.rs)

The caller supplies two adjacent-byte pairs as four bytes, up to 32 KiB of input and optionally one lookahead byte for a full tile. Each u64 describes 32 start positions, least significant bit first. Either pair sets the corresponding low bit. Fused mode also sets the high bit at position 32 + lane for LF. The lookahead may complete the last pair but never starts a new pair in this tile.

Archmage checks the x64-v3 token once at selection. The AVX2 loop zips 32-byte blocks from two slices starting one byte apart. It combines four equality masks and extracts the result with movemask. The default falls back to scalar if the token is unavailable. Builds using global v3 flags require that target throughout.

Native calls receive at most 1,024 complete blocks, four little-endian key bytes and a fused flag. Rust requires one more readable byte than the number of vector start positions and one output word per block. Borrowing keeps input and output disjoint. Rust handles the final incomplete block for every backend.

## Direct candidate iteration

The Archmage starts function tests each 64-byte block for either of two byte values with two AVX2 loads. Combine two movemasks and visit the set bits from low to high. Process the remainder bytewise. Callback errors stop the scan. The engine can verify candidate offsets without a separate mask array.

The [adaptive probe module](probe.md) reuses starts for the first-byte strategy and implements comparisons at separated offsets for dense candidates.

The [trigram module](trigram.md) exports three-byte probes, a sampled single-byte alternative and selection helpers for required literals.

## B25

Export the [brief count kernel](brief.md) and [folded probe plan](fold.md). Both require an Archmage x86-64-v3 token.

The [common prefix scanner](prefix.md) locates an exact first difference between two byte slices for incremental catalog updates.
