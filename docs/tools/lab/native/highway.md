# Highway classification

[Source](../../../../tools/lab/native/highway.cc)

Use a static 32-byte descriptor and require Highway AVX2 at compile time. StoreMaskBits maps each byte predicate to bits. Copy four bytes to a scalar word. The target is little endian. The compiler can remove temporary storage. Templates select the mode before the loop. The input and output contract matches the Rust entries.
