export void spmd_pairs(uniform const uint8 src[], uniform int32 blocks, uniform uint64 out[], uniform uint32 key, uniform int32 fused) {
    uniform uint8 a = (uniform uint8)key;
    uniform uint8 b = (uniform uint8)(key >> 8);
    uniform uint8 c = (uniform uint8)(key >> 16);
    uniform uint8 d = (uniform uint8)(key >> 24);
    for (uniform int32 i = 0; i < blocks; ++i) {
        uint8 x = src[32*i + programIndex];
        uint8 y = src[32*i + programIndex + 1];
        uniform uint64 hit = packmask(((x == a) & (y == b)) | ((x == c) & (y == d)));
        if (fused != 0) hit |= packmask(x == (uint8)10) << 32;
        out[i] = hit;
    }
}
