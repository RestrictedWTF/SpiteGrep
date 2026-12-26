# Candidate primitives

[Source](../../../../tools/lab/src/kernels.rs)

One kernel call processes a positive multiple of 32 byte positions. The host supplies a valid buffer and guarantees x86-64-v3 support for this entire binary. The raw intrinsics read exactly 32 bytes. Archmage uses a V3 context and reference loads. Fearless uses the compile-time AVX2 baseline. CPU selection is outside the timing question.

R counts uppercase R. F also counts LF in the high half of the return value. P counts an equals sign followed by 8 or 9. P requires one additional readable byte and never includes it as a start. M writes one 64-bit output for each 32 inputs. R occupies the low bits and LF the high bits. Bit zero represents the first byte in each half. The writable allocation must hold the entire output and must not overlap input. The host owns the tail.

The standard Rust loop and scalar object are distinct controls. The memchr control performs one or two full iterator counts. It does not support P or M. The control arm repeats the same Rust function pointer.

## Paired-slice experiment

For P only, the three extra zip entries build adjacent immutable views before the hot loop. One starts at offset zero and the other at offset one. Both expose complete 32-byte arrays. Zip the views and compare the two arrays at the same lane. The read-only views overlap. The ABI guarantees a positive multiple of 32 readable starts and one byte of lookahead. The final possible pair remains in the shared tail when it cannot form a complete block.

The new variants keep the original P entries as controls. The V3 specialization relies on the same fixed-target build as the rest of the binary.
