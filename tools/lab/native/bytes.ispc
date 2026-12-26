#define KERNEL(NAME, MODE) \
export uniform uint64 NAME(uniform const uint8 data[], uniform int32 n, uniform uint64 out[], uniform uint32 unused) { \
    uniform uint64 hits = 0; \
    uniform uint64 lines = 0; \
    for (uniform int32 i = 0; i < n; i += 32) { \
        uint8 x = data[i + programIndex]; \
        bool match = x == (uint8)82; \
        if (MODE == 2) { \
            uint8 next = data[i + programIndex + 1]; \
            match = (x == (uint8)61) & ((next & (uint8)254) == (uint8)56); \
        } \
        uniform uint32 a = (uniform uint32)packmask(match); \
        uniform uint32 b = (uniform uint32)packmask(x == (uint8)10); \
        if (MODE == 3) out[i / 32] = (uniform uint64)a | ((uniform uint64)b << 32); \
        else { \
            hits += popcnt((uniform int32)a); \
            if (MODE == 1) lines += popcnt((uniform int32)b); \
        } \
    } \
    return hits | (lines << 32); \
}

KERNEL(ispc_r, 0)
KERNEL(ispc_f, 1)
KERNEL(ispc_p, 2)
KERNEL(ispc_m, 3)
