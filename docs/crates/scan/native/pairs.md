# Highway classifier

[Source](../../../../crates/scan/native/pairs.cc)

A build assertion selects AVX2. The C entry selects one of two C++ templates for sparse or fused output. Each reads two unaligned shifted vectors, compares both keys and extracts mask bits through StoreMaskBits. The scratch array holds eight bytes and memcpy takes the low four on x86-64. The caller guarantees the final lookahead byte.
