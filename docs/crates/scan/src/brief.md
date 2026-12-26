# Short literal line counts

[Source](../../../../crates/scan/src/brief.rs) · [Decision](../../../decisions/0025-count.md)

Use Archmage x86-64-v3 to obtain 32 match-start bits and 32 newline bits. An exact pair compares two overlapping 32-byte windows whose starting addresses differ by one. The two-byte variant consumes only blocks with an available lookahead. The tail starts at the first unconsumed byte and includes the last possible newline. Passing a key containing LF yields zero.

For newline bits N, match bits M and the previous carry C, compute `u64(!N) + u64(M) + C` with the inversion performed at 32 bits. At a regular byte the inverted newline bit is one. A match or an incoming carry therefore produces an outgoing carry, even when both are set. At a newline the inverted bit and match bit are zero. The sum bit receives the previous carry and the outgoing carry clears. Population count of the sum masked by N counts completed matching lines. Bit 32 passes to the next block. Add any final carry once for an unterminated line.

This depends on disjoint newline and match bits. The folded comparison sets bit 5 only for ASCII letters in the key. Tests cover adjacent newlines, repeated matches, random offsets and incomplete tails.
