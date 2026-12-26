# Candidate primitives

[Source](../../../../tools/lab/src/kernels.rs)

One kernel call processes a positive multiple of 32 byte positions. The host supplies a valid buffer and guarantees x86-64-v3 support for this entire binary. The raw intrinsics read exactly 32 bytes. Archmage uses a V3 context and reference loads. Fearless uses the compile-time AVX2 baseline. CPU selection is outside the timing question.

R counts uppercase R. F also counts LF in the high half of the return value. P counts an equals sign followed by 8 or 9. P requires one additional readable byte and never includes it as a start. M writes one 64-bit output for each 32 inputs. R occupies the low bits and LF the high bits. Bit zero represents the first byte in each half. The writable allocation must hold the entire output and must not overlap input. The host owns the tail.

The standard Rust loop and scalar object are distinct controls. The memchr control performs one or two full iterator counts. It does not support P or M. The control arm repeats the same Rust function pointer.
