#include "hwy/highway.h"
#include <cstdint>
#include <cstring>

namespace h = hwy::HWY_NAMESPACE;
static_assert(HWY_TARGET == HWY_AVX2);

template<class D, class M>
inline uint32_t bits(D d, M m) {
    uint8_t b[8];
    h::StoreMaskBits(d, m, b);
    uint32_t x;
    std::memcpy(&x, b, 4);
    return x;
}

template<bool Fused>
void masks(const uint8_t* src, int32_t blocks, uint64_t* out, uint32_t key) {
    const h::FixedTag<uint8_t, 32> d;
    auto a = h::Set(d, uint8_t(key));
    auto b = h::Set(d, uint8_t(key >> 8));
    auto c = h::Set(d, uint8_t(key >> 16));
    auto e = h::Set(d, uint8_t(key >> 24));
    for (int i = 0; i < blocks; ++i) {
        auto x = h::LoadU(d, src + 32*i);
        auto y = h::LoadU(d, src + 32*i + 1);
        auto hit = h::Or(h::And(h::Eq(x,a),h::Eq(y,b)),h::And(h::Eq(x,c),h::Eq(y,e)));
        uint64_t mask = bits(d,hit);
        if constexpr (Fused) mask |= uint64_t(bits(d,h::Eq(x,h::Set(d,10)))) << 32;
        out[i] = mask;
    }
}

extern "C" void hwy_pairs(const uint8_t* src, int32_t n, uint64_t* out, uint32_t key, int32_t fused) {
    if (fused) masks<true>(src,n,out,key);
    else masks<false>(src,n,out,key);
}
