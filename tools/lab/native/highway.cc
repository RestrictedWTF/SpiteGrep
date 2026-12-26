#include "hwy/highway.h"
#include <cstdint>
#include <cstring>

namespace simd = hwy::HWY_NAMESPACE;
static_assert(HWY_TARGET == HWY_AVX2);

template <class D, class M>
inline uint32_t bits(D d, M m) {
    uint8_t raw[8];
    simd::StoreMaskBits(d, m, raw);
    uint32_t result;
    std::memcpy(&result, raw, 4);
    return result;
}

template <int Mode>
inline uint64_t scan(const uint8_t* data, int32_t n, uint64_t* out) {
    const simd::FixedTag<uint8_t, 32> d;
    uint64_t hits = 0, lines = 0;
    for (int32_t i = 0; i < n; i += 32) {
        auto v = simd::LoadU(d, data + i);
        auto x = simd::Eq(v, simd::Set(d, 'R'));
        if constexpr (Mode == 2) {
            auto next = simd::And(simd::LoadU(d, data + i + 1), simd::Set(d, 254));
            x = simd::And(simd::Eq(v, simd::Set(d, '=')), simd::Eq(next, simd::Set(d, '8')));
        }
        uint32_t a = bits(d, x);
        uint32_t b = bits(d, simd::Eq(v, simd::Set(d, 10)));
        if constexpr (Mode == 3) {
            out[i / 32] = a | (uint64_t{b} << 32);
        } else {
            hits += __builtin_popcount(a);
            if constexpr (Mode == 1) lines += __builtin_popcount(b);
        }
    }
    return hits | (lines << 32);
}

#define ENTRY(name, id) extern "C" uint64_t name(const uint8_t* data, int32_t n, uint64_t* out, uint32_t) { return scan<id>(data, n, out); }

ENTRY(highway_r, 0)
ENTRY(highway_f, 1)
ENTRY(highway_p, 2)
ENTRY(highway_m, 3)
