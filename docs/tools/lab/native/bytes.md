# ISPC classification

[Source](../../../../tools/lab/native/bytes.ispc)

Compile four mode-specialized exports for the AVX2 i8x32 target. Each group reads 32 consecutive bytes. The comparison produces a varying boolean. Pack the active lanes into a uniform mask. Reduce with population count or store the two masks for M. The caller guarantees complete groups and one extra readable byte for P. No task runtime participates.
