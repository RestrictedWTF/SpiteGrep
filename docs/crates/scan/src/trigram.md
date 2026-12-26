# Three-byte probes

[Source](../../../../crates/scan/src/trigram.rs) · [Caller](../../engine/src/lib.md)

Rank consecutive triples in a required literal using a small byte-class heuristic and a bonus for unequal neighbors. Pass the selected offset into the query plan. The AVX2 kernel intersects equality masks for three 32-byte windows beginning one byte apart. Each bit names a candidate start. Visit in ascending order and check the last zero to 31 starts scalar. The caller bounds the windows to positions at which the complete literal could fit. No padding is required.

A callback error stops enumeration. The document signature builder also uses AVX2. Four staggered loads cover 32 overlapping triples in groups of eight. Mask away the fourth byte of each lane, multiply and shift to produce bit positions. Update words serially to preserve collisions. Require 35 readable bytes and use scalar hashing for the tail or when the CPU lacks the token. The coverage test compares every resulting word with a scalar reconstruction.
