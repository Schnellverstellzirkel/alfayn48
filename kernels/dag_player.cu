// Alfayn-Omega Native CUDA BF16 SymNGP-v2 Inference Kernels
// Bit-faithful to alfayn2/sym_ngp_v2.py (D4-invariant 8x6 + Kronecker 2x4/2x3 + 4-layer SwiGLU MLP)

typedef unsigned char u8;
typedef unsigned short u16;
typedef unsigned int u32;
typedef unsigned long long u64;

__device__ __forceinline__ float bf16_to_f32(u16 h) {
    u32 u = ((u32)h) << 16;
    return __uint_as_float(u);
}

__device__ __forceinline__ u16 f32_to_bf16(float f) {
    u32 u = __float_as_uint(f);
    // Round to nearest even (IEEE-754 BF16)
    u32 lsb = (u >> 16) & 1u;
    u32 bias = 0x7FFFu + lsb;
    return (u16)((u + bias) >> 16);
}

__device__ __forceinline__ float silu_f32(float x) {
    return x / (1.0f + __expf(-x));
}

__device__ __forceinline__ float logsigmoid_clamped(float z) {
    float v = (z >= 0.0f) ? -log1pf(expf(-z)) : (z - log1pf(expf(z)));
    if (v < -30.0f) v = -30.0f;
    if (v > 0.0f) v = 0.0f;
    return v;
}

__device__ __forceinline__ float prob_to_log_s(float p) {
    float v;
    if (p >= 0.995f) {
        v = logf(0.995f + 0.004999f * tanhf((p - 0.995f) * 200.0f));
    } else if (p <= 0.005f) {
        v = -5.29831737f + (p - 0.005f) * 20.0f;
    } else {
        v = logf(p);
    }
    if (v < -30.0f) v = -30.0f;
    if (v > 0.0f) v = 0.0f;
    return v;
}

__device__ __constant__ u8 C_D4_PERMS[8][16] = {
    { 0,  1,  2,  3,  4,  5,  6,  7,  8,  9, 10, 11, 12, 13, 14, 15},
    { 3,  2,  1,  0,  7,  6,  5,  4, 11, 10,  9,  8, 15, 14, 13, 12},
    {12, 13, 14, 15,  8,  9, 10, 11,  4,  5,  6,  7,  0,  1,  2,  3},
    {15, 14, 13, 12, 11, 10,  9,  8,  7,  6,  5,  4,  3,  2,  1,  0},
    { 0,  4,  8, 12,  1,  5,  9, 13,  2,  6, 10, 14,  3,  7, 11, 15},
    {12,  8,  4,  0, 13,  9,  5,  1, 14, 10,  6,  2, 15, 11,  7,  3},
    { 3,  7, 11, 15,  2,  6, 10, 14,  1,  5,  9, 13,  0,  4,  8, 12},
    {15, 11,  7,  3, 14, 10,  6,  2, 13,  9,  5,  1, 12,  8,  4,  0},
};

__device__ __constant__ u8 C_TUPLE4X6[4][6] = {
    {0, 1, 2, 3, 4, 5},
    {4, 5, 6, 7, 8, 9},
    {0, 1, 2, 4, 5, 6},
    {4, 5, 6, 8, 9, 10},
};

__device__ __constant__ u8 C_TUPLE6[8][6] = {
    {0, 1, 2, 4, 5, 6},
    {4, 5, 6, 7, 8, 9},
    {0, 1, 2, 3, 4, 5},
    {2, 3, 4, 5, 6, 9},
    {0, 1, 2, 5, 9, 10},
    {3, 4, 5, 6, 7, 8},
    {1, 3, 4, 5, 6, 7},
    {0, 1, 4, 8, 9, 10},
};

__device__ __constant__ u8 C_TUPLE16X6[16][6] = {
    {0, 1, 2, 4, 5, 6},
    {4, 5, 6, 7, 8, 9},
    {0, 1, 2, 3, 4, 5},
    {2, 3, 4, 5, 6, 9},
    {0, 1, 2, 5, 9, 10},
    {3, 4, 5, 6, 7, 8},
    {1, 3, 4, 5, 6, 7},
    {0, 1, 4, 8, 9, 10},
    {0, 1, 2, 3, 4, 7},
    {0, 1, 2, 3, 5, 6},
    {0, 1, 2, 4, 5, 8},
    {4, 5, 6, 7, 9, 10},
    {0, 1, 2, 5, 6, 9},
    {0, 1, 2, 4, 8, 9},
    {0, 1, 5, 6, 9, 10},
    {1, 2, 5, 6, 9, 10},
};

__device__ __constant__ u64 C_PRIMES8[8] = {
    1654435761ULL,
    1246822519ULL,
    1166489917ULL,
    668265263ULL,
    374761393ULL,
    1597334677ULL,
    1971215073ULL,
    982451653ULL,
};

#define PRIME_R24 1794246731ULL

__device__ __constant__ u8 C_TMAP11[14] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 4, 5, 6, 7};
__device__ __constant__ u8 C_TMAP8[12]  = {1, 2, 3, 4, 5, 6, 7, 7, 8, 4, 5, 6};

__device__ __constant__ float C_CAL32_W[33] = {
    3.790f, 3.816f, 3.845f, 3.880f, 3.916f, 3.949f, 3.982f, 4.020f,
    4.072f, 4.119f, 4.153f, 4.192f, 4.236f, 4.277f, 4.320f, 4.391f,
    4.700f, 4.942f, 4.961f, 4.985f, 5.024f, 5.059f, 5.088f, 5.134f,
    5.204f, 5.256f, 5.281f, 5.321f, 5.387f, 5.463f, 5.580f, 5.755f, 6.260f,
};
__device__ __constant__ float C_CAL32_D[33] = {
    4.30f, 4.25f, 4.17f, 4.09f, 3.99f, 3.89f, 3.81f, 3.73f,
    3.60f, 3.48f, 3.40f, 3.32f, 3.24f, 3.14f, 3.07f, 3.03f,
    3.10f, 3.12f, 3.03f, 2.94f, 2.84f, 2.74f, 2.65f, 2.58f,
    2.48f, 2.36f, 2.27f, 2.19f, 2.12f, 2.06f, 2.07f, 2.15f, 2.55f,
};

__device__ __forceinline__ float cal32_wtot_to_prob(float w_tot, float tsum_c14) {
    // 100% merge-invariant, zero-horizon-effect, zero-saturation affine map for omega_wr_s13 (lin_bits=32)!
    float s = fminf(fmaxf(tsum_c14, 0.0f), 32768.0f);
    float v_adj = w_tot - 1.20e-4f * s;
    float p_raw = v_adj * (1.0f / 3.20f);
    if (p_raw > 0.92f) {
        return 0.92f + 0.06f * tanhf((p_raw - 0.92f) * (1.0f / 0.06f));
    }
    return p_raw;
}

__device__ __constant__ float C_CAL33_W[33] = {
    0.6267f, 0.6411f, 0.6761f, 0.7085f, 0.7467f, 0.7748f, 0.8117f, 0.8509f,
    0.9058f, 0.9391f, 0.9767f, 1.0144f, 1.0609f, 1.0965f, 1.1503f, 1.2065f,
    1.0130f, 0.6126f, 0.2804f, 0.3607f, 1.2103f, 1.2406f, 1.2768f, 1.3039f,
    1.4445f, 1.4738f, 1.5094f, 1.5347f, 1.6608f, 1.6968f, 1.8642f, 2.0839f, 2.7796f,
};
__device__ __constant__ float C_CAL33_D[33] = {
    4.6807f, 4.6254f, 4.5552f, 4.4569f, 4.2846f, 4.2367f, 4.1685f, 4.0784f,
    4.0326f, 3.7849f, 3.7176f, 3.6256f, 3.5695f, 3.4249f, 3.3778f, 3.3088f,
    2.4798f, 1.9296f, 1.4211f, 1.4065f, 2.2895f, 2.1420f, 2.0748f, 1.9725f,
    2.0303f, 1.7835f, 1.7157f, 1.6112f, 1.6517f, 1.5111f, 1.6014f, 1.7305f, 2.4602f,
};

#define LIN33_S0_SIZE  (1ULL << 22)
#define LIN33_S1_OFF   33554432ULL

// lin_bits == 35 (VAR2-S1-EXACT Zero-Collision Split, 129,739,472 BF16 = 247.46 MiB <= 256 MiB):
//   - Region 0 [0, 38,614,472):           8 * 13^6 exact S0_no13 (max_e < 14 && mx <= 12)
//   - Region 1 [38,614,472, 129,739,472): 8 * 15^6 100% EXACT untouched S1 (max_e >= 14, plus corner-king 13->14 on max_e==13)
#define LIN35_N13      4826809ULL
#define LIN35_N15      11390625ULL
#define LIN35_S1_OFF   38614472ULL  // 8 * 13^6

__device__ __forceinline__ u64 lin35_lookup_idx(int pat, int max_e, const u8 es[6]) {
    u8 mx = es[0];
    if (es[1] > mx) mx = es[1];
    if (es[2] > mx) mx = es[2];
    if (es[3] > mx) mx = es[3];
    if (es[4] > mx) mx = es[4];
    if (es[5] > mx) mx = es[5];
    if (max_e < 14 && mx <= 12u) {
        u64 k13 = (u64)es[0]
                + (u64)es[1] * 13ULL
                + (u64)es[2] * 169ULL
                + (u64)es[3] * 2197ULL
                + (u64)es[4] * 28561ULL
                + (u64)es[5] * 371293ULL;
        return (u64)pat * LIN35_N13 + k13;
    } else {
        bool seen13 = false;
        u64 e0 = (max_e == 13 && es[0] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[0];
        u64 e1 = (max_e == 13 && es[1] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[1];
        u64 e2 = (max_e == 13 && es[2] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[2];
        u64 e3 = (max_e == 13 && es[3] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[3];
        u64 e4 = (max_e == 13 && es[4] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[4];
        u64 e5 = (max_e == 13 && es[5] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[5];
        u64 k15 = e0
                + e1 * 15ULL
                + e2 * 225ULL
                + e3 * 3375ULL
                + e4 * 50625ULL
                + e5 * 759375ULL;
        return LIN35_S1_OFF + (u64)pat * LIN35_N15 + k15;
    }
}

__device__ __forceinline__ float cal33_wtot_to_prob(float w_tot, float tsum_c14, int is_late) {
    // V_adj = V(s) + (Phi(s) - Phi_typ(tsum)) = w_tot + 3.20 - 1.20e-4 * tsum_c14:
    //   100% merge-invariant, continuous with terminal p=0 at V=0, ZERO saturation on 16k..28k,
    //   and smoothly aligned right below VHT2 (0.855 < 0.875) at 32.5k!
    float s = fminf(fmaxf(tsum_c14, 0.0f), 32768.0f);
    float v_adj = w_tot + 3.20f - 1.20e-4f * s;
    float p_raw = v_adj * (is_late ? (1.0f / 2.60f) : (1.0f / 6.00f));
    if (p_raw > 0.90f) {
        return 0.90f + 0.06f * tanhf((p_raw - 0.90f) * (1.0f / 0.06f));
    }
    return p_raw;
}

// lin_bits == 36 (VAR2-S1-EXACT + S0_has13_H18, 131,836,624 BF16 = 251.46 MiB <= 256 MiB):
//   - Region 0 [0, 38,614,472):           8 * 13^6 exact S0_no13 (max_e < 14 && mx <= 12)
//   - Region 1 [38,614,472, 40,711,624):  8 * 2^18 hashed S0_has13 (max_e == 13 && mx == 13)
//   - Region 2 [40,711,624, 131,836,624): 8 * 15^6 100% EXACT S1 (max_e >= 14)
#define LIN36_H13_SIZE 262144ULL
#define LIN36_H13_OFF  38614472ULL  // 8 * 13^6
#define LIN36_S1_OFF   40711624ULL  // 8 * 13^6 + 8 * 2^18

__device__ __forceinline__ u64 lin36_lookup_idx(int pat, int max_e, const u8 es[6]) {
    if (max_e >= 14) {
        u64 k15 = (u64)es[0]
                + (u64)es[1] * 15ULL
                + (u64)es[2] * 225ULL
                + (u64)es[3] * 3375ULL
                + (u64)es[4] * 50625ULL
                + (u64)es[5] * 759375ULL;
        return LIN36_S1_OFF + (u64)pat * LIN35_N15 + k15;
    }
    u8 mx = es[0];
    if (es[1] > mx) mx = es[1];
    if (es[2] > mx) mx = es[2];
    if (es[3] > mx) mx = es[3];
    if (es[4] > mx) mx = es[4];
    if (es[5] > mx) mx = es[5];
    if (mx <= 12u) {
        u64 k13 = (u64)es[0]
                + (u64)es[1] * 13ULL
                + (u64)es[2] * 169ULL
                + (u64)es[3] * 2197ULL
                + (u64)es[4] * 28561ULL
                + (u64)es[5] * 371293ULL;
        return (u64)pat * LIN35_N13 + k13;
    }
    bool seen13 = false;
    u64 e0 = (es[0] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[0];
    u64 e1 = (es[1] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[1];
    u64 e2 = (es[2] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[2];
    u64 e3 = (es[3] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[3];
    u64 e4 = (es[4] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[4];
    u64 e5 = (es[5] == 13u && !seen13) ? (seen13 = true, 14ULL) : (u64)es[5];
    u64 k15 = e0 + e1 * 15ULL + e2 * 225ULL + e3 * 3375ULL + e4 * 50625ULL + e5 * 759375ULL;
    return LIN36_S1_OFF + (u64)pat * LIN35_N15 + k15;
}

__device__ __forceinline__ float cal36_wtot_to_prob(float w_tot, float tsum_c14) {
    // Zero-cliff, 100% merge-invariant calibration for combo_s1_vht2 (WINK=300000 + VHT2):
    //   v_est = w_tot - 1.20e-4 * s  (exact V(b) * 1e-5; at s=32512, V(b) = 365408 * P_vht2(b))
    //   At s=32512: p_raw = v_est / 3.65408 == P_vht2(b) with ZERO cliff!
    float s = fminf(fmaxf(tsum_c14, 0.0f), 32768.0f);
    float v_est = w_tot - 1.20e-4f * s;
    float v_scale;
    if (s <= 28672.0f) {
        v_scale = 4.40f - 7.32421875e-5f * s; // 4.40 -> 2.30
    } else if (s <= 32512.0f) {
        v_scale = 2.30f + 3.52625e-4f * (s - 28672.0f); // 2.30 -> 3.65408
    } else {
        v_scale = 3.65408f;
    }
    float p_raw = v_est / v_scale;
    if (p_raw > 0.96f) {
        return 0.96f + 0.035f * tanhf((p_raw - 0.96f) * (1.0f / 0.035f));
    }
    return p_raw;
}

__device__ __forceinline__ u32 unpack_u16_to_15(u16 u) {
    return (((u32)u & 0x8000u) >> 1) | ((u32)u & 0x3FFFu);
}

static constexpr u64 LIN38_N14 = 7529536ULL;
static constexpr u64 LIN38_N15 = 11390625ULL;
static constexpr u64 LIN38_S1_OFF = 36141774ULL;
static constexpr u64 LIN38_S2_OFF = 72283548ULL;

__device__ __forceinline__ float lin41_lookup_val(
    const u16 *__restrict__ lin6_w,
    int st41,
    int pat,
    const u8 es[6],
    float A41,
    float B41
) {
    u64 b41 = (st41 == 0) ? 14ULL : 15ULL;
    u64 c41 = b41 - 1ULL;
    u64 lsz41 = (st41 == 0) ? 7529536ULL : 11390625ULL;
    u64 pbase41 = (st41 == 0) ? 0ULL : ((st41 == 1) ? 30118144ULL : 75680644ULL);
    u64 idx = (u64)pat * lsz41;
    u64 p = 1ULL;
    #pragma unroll
    for (int j = 0; j < 6; j++) {
        u64 ej = (u64)es[j];
        if (ej > c41) ej = c41;
        idx += ej * p;
        p *= b41;
    }
    u16 raw = __ldg(&lin6_w[pbase41 + (idx >> 1)]);
    int u = (idx & 1ULL) ? ((raw >> 7) & 0x7F) : (raw & 0x7F);
    float q = (float)(u - 64);
    return 0.5f * A41 * (__expf(B41 * q) - __expf(-B41 * q));
}

__device__ __forceinline__ float lin38_lookup_val(
    const u16 *__restrict__ lin6_w,
    int st3,
    int pat,
    const u8 es[6]
) {
    if (st3 < 2) {
        u64 k = 0ULL;
        u64 p = 1ULL;
        #pragma unroll
        for (int j = 0; j < 6; j++) {
            u64 e = (u64)es[j];
            if (st3 == 1) { if (e >= 14ULL) e = 13ULL; }
            else if (e > 13ULL) { e = 13ULL; }
            k += e * p;
            p *= 14ULL;
        }
        u64 idx = (u64)pat * LIN38_N14 + k;
        u64 g = idx / 5ULL;
        u32 rem = (u32)(idx % 5ULL);
        const u16 *base = lin6_w + (st3 == 1 ? LIN38_S1_OFF : 0ULL);
        u64 w0 = (u64)unpack_u16_to_15(__ldg(&base[g * 3ULL + 0ULL]));
        u64 w1 = (u64)unpack_u16_to_15(__ldg(&base[g * 3ULL + 1ULL]));
        u64 w2 = (u64)unpack_u16_to_15(__ldg(&base[g * 3ULL + 2ULL]));
        u64 acc = w0 | (w1 << 15) | (w2 << 30);
        int q = (int)((acc >> (9u * rem)) & 0x1FFULL) - 255;
        if (q == 0) return 0.0f;
        float aq = (float)(q < 0 ? -q : q) * (1.0f / 42.0f);
        float v = 0.005779347933568f * (expf(aq) - 1.0f);
        return (q < 0) ? -v : v;
    } else {
        u64 k = 0ULL;
        u64 p = 1ULL;
        #pragma unroll
        for (int j = 0; j < 6; j++) {
            u64 e = (u64)es[j];
            if (e > 14ULL) e = 14ULL;
            k += e * p;
            p *= 15ULL;
        }
        u64 idx = (u64)pat * LIN38_N15 + k;
        u64 g = idx / 3ULL;
        u32 rem = (u32)(idx % 3ULL);
        const u16 *base = lin6_w + LIN38_S2_OFF;
        u32 w0 = unpack_u16_to_15(__ldg(&base[g * 2ULL + 0ULL]));
        u32 w1 = unpack_u16_to_15(__ldg(&base[g * 2ULL + 1ULL]));
        u32 acc = w0 | (w1 << 15);
        int q = (int)((acc >> (10u * rem)) & 0x3FFu) - 511;
        if (q == 0) return 0.0f;
        float aq = (float)(q < 0 ? -q : q) * (1.0f / 64.0f);
        float v = 0.003406650938606f * (expf(aq) - 1.0f);
        return (q < 0) ? -v : v;
    }
}

__device__ __forceinline__ float cal35_wtot_to_prob(float w_tot, float tsum_c14) {
    // Exact positive-affine merge-invariant mapping: p = (V(b) + Phi(b)) / 1,000,000.
    // ZERO s-dependent v_ref(s) distortion, ZERO tanh saturation -> mathematically exact Bellman expectimax!
    (void)tsum_c14;
    return fminf(0.999f, fmaxf(1e-5f, (w_tot + 3.20f) * 0.10f));
}

__device__ __forceinline__ int stage_of_11(int max_e, u32 tsum, int empty_cnt) {
    if (max_e < 14) return 0;
    if (max_e > 14) return 1;
    int k = (tsum >= 24576u) + (tsum >= 28672u) + (tsum >= 30720u)
          + (tsum >= 31744u) + (tsum >= 32256u) + (tsum >= 32512u);
    return (int)C_TMAP11[(empty_cnt <= 3 ? 7 : 0) + k];
}

__device__ __forceinline__ int stage_of_8late(int max_e, u32 tsum, int empty_cnt) {
    if (max_e < 14) return 0;
    if (max_e > 14) return 1;
    int k = (tsum >= 24576u) + (tsum >= 28672u) + (tsum >= 30720u)
          + (tsum >= 31744u) + (tsum >= 32256u);
    return (int)C_TMAP8[(empty_cnt <= 3 ? 6 : 0) + k];
}

// ---------------------------------------------------------------------------
// Kernel 1: Extract full D4-invariant SymNGP-v2 input features (BF16) + linear logit (FP32)
// Grid: (B + 127) / 128, Block: 128 (1 thread per board)
// ---------------------------------------------------------------------------
__device__ __constant__ u8 C_REL8_PATS[4][8] = {
    {0, 1, 2, 3, 4, 5, 6, 7},
    {0, 1, 2, 3, 4, 5, 6, 7},
    {4, 5, 6, 7, 8, 9, 10, 11},
    {0, 1, 2, 3, 4, 5, 8, 9}
};
__device__ __constant__ u8 C_REL8_SHIFTS[4] = {0, 3, 3, 0};

__device__ __forceinline__ float eval_rel8_49(
    const u8 cells[16],
    int max_e,
    int st43,
    const u16 *__restrict__ lin6_w
) {
    u32 mx = (max_e < 6) ? 6u : ((max_e > 14) ? 14u : (u32)max_e);
    u32 ref0 = mx;
    u32 ref3 = (mx > 3u) ? (mx - 3u) : 6u;
    if (ref3 < 6u) ref3 = 6u;
    u8 q0[16], q3[16];
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)cells[i];
        if (e > 14u) e = 14u;
        q0[i] = (u8)((e == 0u) ? 0u : ((e >= ref0) ? 7u : ((ref0 - e >= 6u) ? 1u : (7u - (ref0 - e)))));
        q3[i] = (u8)((e == 0u) ? 0u : ((e >= ref3) ? 7u : ((ref3 - e >= 6u) ? 1u : (7u - (ref3 - e)))));
    }
    u64 stage_base = 3705236288ULL + (u64)st43 * 67108864ULL; // 60236288 + 2*10*182250000 + st*4*2^24
    float acc = 0.0f;
    #pragma unroll
    for (int r = 0; r < 4; r++) {
        const u8 *qr = (r == 0 || r == 3) ? q0 : q3;
        u64 rbase = stage_base + ((u64)r << 24);
        #pragma unroll
        for (int s = 0; s < 8; s++) {
            u32 idx = ((u32)qr[C_D4_PERMS[s][C_REL8_PATS[r][0]]])
                    | ((u32)qr[C_D4_PERMS[s][C_REL8_PATS[r][1]]] << 3)
                    | ((u32)qr[C_D4_PERMS[s][C_REL8_PATS[r][2]]] << 6)
                    | ((u32)qr[C_D4_PERMS[s][C_REL8_PATS[r][3]]] << 9)
                    | ((u32)qr[C_D4_PERMS[s][C_REL8_PATS[r][4]]] << 12)
                    | ((u32)qr[C_D4_PERMS[s][C_REL8_PATS[r][5]]] << 15)
                    | ((u32)qr[C_D4_PERMS[s][C_REL8_PATS[r][6]]] << 18)
                    | ((u32)qr[C_D4_PERMS[s][C_REL8_PATS[r][7]]] << 21);
            acc += bf16_to_f32(__ldg(&lin6_w[rbase + (u64)idx]));
        }
    }
    return acc;
}

extern "C" __global__ void sngp_extract_features(
    const u64 *__restrict__ boards,
    int B,
    int lin_bits,
    int emb_bits,
    int r24_bits,
    int emb_dim,
    int kr_dim,
    int in_dim,
    const u16 *__restrict__ lin6_w,     // [8 * (1 << lin_bits)]
    const u16 *__restrict__ lin_r24_w,  // [1 << r24_bits]
    const u16 *__restrict__ emb6_w,     // [8 * (1 << emb_bits), emb_dim]
    const u16 *__restrict__ kr_r24_a,   // [65536, kr_dim]
    const u16 *__restrict__ kr_r24_b,   // [65536, kr_dim]
    const u16 *__restrict__ kr_c23_a,   // [4096, kr_dim]
    const u16 *__restrict__ kr_c23_b,   // [4096, kr_dim]
    const u16 *__restrict__ stage_emb,  // [32, 16]
    u16 *__restrict__ out_feats,        // [B, in_dim] BF16 row-major
    float *__restrict__ out_lin_logit   // [B] FP32
) {
    int bi = blockIdx.x * blockDim.x + threadIdx.x;
    if (bi >= B) return;

    u64 b = boards[bi];
    u8 cells[16];
    int empty_cnt = 0;
    int max_e = 0;
    float tsum = 0.0f;
    float tsum_c14 = 0.0f;
    float phi_sum = 0.0f;
    u32 seen_mask = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u8 e = (u8)((b >> (4 * i)) & 0xFULL);
        cells[i] = e;
        if (e == 0u) {
            empty_cnt++;
        } else {
            tsum += (float)(1u << e);
            u8 ep = ((lin_bits == 32 || lin_bits == 33 || lin_bits == 35 || lin_bits == 36 || lin_bits == 37 || lin_bits == 38 || lin_bits == 39 || lin_bits == 40 || lin_bits == 41 || lin_bits == 42 || lin_bits == 43 || lin_bits == 44 || lin_bits == 45 || lin_bits == 46 || lin_bits == 47 || lin_bits == 48 || lin_bits == 49) && e > 14u) ? 14u : e;
            tsum_c14 += (float)(1u << ep);
            if (ep >= 2u) phi_sum += (float)((int)(ep - 1u) * (int)(1u << ep));
            if ((int)e > max_e) max_e = (int)e;
            seen_mask |= (1u << e);
        }
    }

    int sum_band = (tsum >= 2048.0f) + (tsum >= 8192.0f) + (tsum >= 16384.0f)
                 + (tsum >= 24576.0f) + (tsum >= 28672.0f) + (tsum >= 30720.0f)
                 + (tsum >= 31744.0f);
    int emp_band = (empty_cnt <= 4) + (empty_cnt <= 2) + (empty_cnt <= 1);
    int stage_b = sum_band * 4 + emp_band;
    if (stage_b > 31) stage_b = 31;

    int use_var2_35 = (lin_bits == 35);
    int use_var2_36 = (lin_bits == 36);
    int use_s3_37 = (lin_bits == 37);
    int use_s3_38 = (lin_bits == 38);
    int use_3s_41 = (lin_bits == 41);
    int use_7s_42 = (lin_bits == 42);
    int use_6s_43 = (lin_bits == 43);
    int use_6s_44 = (lin_bits == 44 || lin_bits == 45 || lin_bits == 46);
    int use_16x6_47 = (lin_bits == 47 || lin_bits == 48 || lin_bits == 49);
    int use_s0_16x6_48 = (lin_bits == 48);
    int st42 = use_7s_42 ? ((max_e < 14) ? -1 : ((max_e > 14) ? 0 : (((u32)tsum >= 28672u) + ((u32)tsum >= 30720u) + ((u32)tsum >= 31744u)))) : 0;
    int st43 = (lin_bits == 46 || lin_bits == 47 || lin_bits == 48 || lin_bits == 49)
        ? ((max_e < 14) ? -1 : ((max_e > 14) ? 9 : ((empty_cnt <= 3 ? 5 : 0) + (((u32)tsum >= 24576u) + ((u32)tsum >= 28672u) + ((u32)tsum >= 30720u) + ((u32)tsum >= 31744u)))))
        : ((lin_bits == 45)
        ? ((max_e < 14) ? -1 : ((max_e > 14) ? 0 : ((empty_cnt <= 3 ? 3 : 0) + (((u32)tsum >= 28672u) + ((u32)tsum >= 30720u)))))
        : ((use_6s_43 || use_6s_44) ? ((max_e < 14) ? -1 : ((max_e > 14) ? 0 : (((u32)tsum >= 24576u) + ((u32)tsum >= 28672u) + ((u32)tsum >= 30720u) + ((u32)tsum >= 31744u)))) : 0));
    int st41 = use_3s_41 ? ((max_e < 14) ? 0 : ((tsum_c14 >= 28672.0f) ? 2 : 1)) : 0;
    float A41 = use_3s_41 ? bf16_to_f32(__ldg(&lin6_w[121243144ULL + (u64)(st41 * 4)])) : 0.0f;
    float B41 = use_3s_41 ? bf16_to_f32(__ldg(&lin6_w[121243144ULL + (u64)(st41 * 4 + 1)])) : 0.0f;
    int use_cal33 = (lin_bits == 33);
    int is_c33_early = ((use_cal33 && max_e < 14) || use_s3_37);
    int is_c33_late  = ((use_cal33 || use_var2_35 || use_var2_36) && max_e >= 14);
    int use_4x6_s3 = (lin_bits == 29 || lin_bits == 30);
    int use_z6_s14 = (lin_bits == 28 || lin_bits == 31);
    int use_hybrid = (lin_bits == 26 || lin_bits == 39 || lin_bits == 40);
    int use_11stage_h20 = (lin_bits == 25);
    int use_exact_2stage = (lin_bits == 24 || lin_bits == 27 || lin_bits == 32 || lin_bits == 34);
    int use_phi_fp32 = (lin_bits == 26 || lin_bits == 27 || lin_bits == 28 || lin_bits == 29 || lin_bits == 32 || lin_bits == 33 || lin_bits == 35 || lin_bits == 36 || lin_bits == 37 || lin_bits == 38 || (lin_bits == 39 && max_e < 14) || lin_bits == 40);
    int use_exact_base15 = (lin_bits == 23);
    int is_z6_early = (use_z6_s14 && max_e < 14);
    int is_z6_late  = (use_z6_s14 && max_e >= 14);
    int use_4x6_lin = (is_z6_early || use_4x6_s3);
    int is_hyb_late = (use_hybrid && max_e >= 14);
    int is_hyb_early = (use_hybrid && max_e < 14);
    int use_h20 = (use_11stage_h20 || is_hyb_late);
    int use_exact_base = (use_exact_2stage || use_exact_base15 || is_hyb_early || use_z6_s14 || use_4x6_s3 || is_c33_late);
    int is_s1 = (max_e >= 13);
    int st3  = (use_s3_37 || use_s3_38) ? ((max_e >= 14) ? (((seen_mask >> 13) & 1u) ? 2 : 1) : 0) : 0;
    int st11 = use_11stage_h20 ? stage_of_11(max_e, (u32)tsum, empty_cnt) : 0;
    int st8  = is_hyb_late ? stage_of_8late(max_e, (u32)tsum, empty_cnt) : 0;
    u64 lin_size = use_h20 ? (1ULL << 20)
                 : (is_c33_early ? LIN33_S0_SIZE
                 : ((is_hyb_early || is_z6_early) ? 7529536ULL
                 : ((is_z6_late || is_c33_late) ? 11390625ULL
                 : (use_exact_2stage ? (is_s1 ? 11390625ULL : 4826809ULL)
                 : (use_exact_base15 ? 11390625ULL : (1ULL << lin_bits))))));
    u64 lin_stage_base = use_s3_37 ? ((u64)st3 * (8ULL << 22))
                       : (use_11stage_h20 ? ((u64)st11 * (8ULL << 20))
                       : (is_hyb_late ? (60236288ULL + (u64)(st8 - 1) * (8ULL << 20))
                       : (is_c33_late ? LIN33_S1_OFF
                       : (is_z6_late ? 30118144ULL
                       : ((use_exact_2stage && is_s1) ? 38614472ULL : 0ULL)))));
    u64 lin_mask = lin_size - 1ULL;
    u64 emb_size = 1ULL << emb_bits;
    u64 emb_mask = emb_size - 1ULL;
    u64 r24_mask = (1ULL << r24_bits) - 1ULL;

    u16 *dst = out_feats + (u64)bi * (u64)in_dim;

    // 1. 8x6 D4-symmetric tuples: exact zero-collision lin6_sum + e6_pool[8 * emb_dim]
    float lin6_acc = 0.0f;
    if (use_4x6_lin) {
        u64 b4 = (max_e < 14) ? 14ULL : 15ULL;
        u64 c4 = b4 - 1ULL;
        u64 lsz4 = (max_e < 14) ? 7529536ULL : 11390625ULL;
        u64 sbase4 = (max_e < 14) ? 0ULL : ((max_e == 14 && (u32)tsum >= 28672u) ? 75680644ULL : 30118144ULL);
        for (int pat = 0; pat < 4; pat++) {
            u64 off_lin = sbase4 + (u64)pat * lsz4;
            #pragma unroll
            for (int s = 0; s < 8; s++) {
                u64 k_ex = 0ULL;
                u64 p_ex = 1ULL;
                #pragma unroll
                for (int j = 0; j < 6; j++) {
                    u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE4X6[pat][j]]];
                    if (ej > c4) ej = c4;
                    k_ex += ej * p_ex;
                    p_ex *= b4;
                }
                lin6_acc += bf16_to_f32(__ldg(&lin6_w[off_lin + k_ex]));
            }
        }
    }
    for (int pat = 0; pat < 8; pat++) {
        float eacc[16];
        for (int d = 0; d < emb_dim; d++) eacc[d] = 0.0f;
        u64 prime = C_PRIMES8[pat];
        u64 off_lin = lin_stage_base + (u64)pat * lin_size;
        u64 off_emb = (u64)pat * emb_size;
        #pragma unroll
        for (int s = 0; s < 8; s++) {
            u64 k = 0ULL;
            u64 k_ex = 0ULL;
            u64 p_ex = 1ULL;
            u64 base_ex = is_hyb_early ? 14ULL : ((use_exact_2stage && !is_s1) ? 13ULL : 15ULL);
            u64 cap_ex = base_ex - 1ULL;
            #pragma unroll
            for (int j = 0; j < 6; j++) {
                u8 cid = C_D4_PERMS[s][C_TUPLE6[pat][j]];
                u64 ej = (u64)cells[cid];
                k |= ej << (4 * j);
                u64 ejc = (ej > cap_ex) ? cap_ex : ej;
                k_ex += ejc * p_ex;
                p_ex *= base_ex;
            }
            u64 h = (k * prime) ^ (k >> 11);
            if (!use_4x6_lin) {
                if (use_16x6_47) {
                    if (st43 < 0) {
                        if (use_s0_16x6_48) {
                            u64 k14 = 0ULL, p14 = 1ULL;
                            #pragma unroll
                            for (int j = 0; j < 6; j++) { u64 ej = (k >> (4 * j)) & 0xFULL; if (ej > 13ULL) ej = 13ULL; k14 += ej * p14; p14 *= 14ULL; }
                            u64 pidx0 = 2ULL * ((u64)pat * 7529536ULL + k14);
                            lin6_acc += __uint_as_float((u32)__ldg(&lin6_w[pidx0]) | ((u32)__ldg(&lin6_w[pidx0 + 1ULL]) << 16));
                            u64 k14b = 0ULL, p14b = 1ULL;
                            #pragma unroll
                            for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE16X6[pat + 8][j]]]; if (ej > 13ULL) ej = 13ULL; k14b += ej * p14b; p14b *= 14ULL; }
                            u64 pidx0b = 2ULL * ((u64)(pat + 8) * 7529536ULL + k14b);
                            lin6_acc += __uint_as_float((u32)__ldg(&lin6_w[pidx0b]) | ((u32)__ldg(&lin6_w[pidx0b + 1ULL]) << 16));
                        } else {
                            u64 k14 = 0ULL, p14 = 1ULL;
                            #pragma unroll
                            for (int j = 0; j < 6; j++) { u64 ej = (k >> (4 * j)) & 0xFULL; if (ej > 13ULL) ej = 13ULL; k14 += ej * p14; p14 *= 14ULL; }
                            lin6_acc += bf16_to_f32(__ldg(&lin6_w[(u64)pat * 7529536ULL + k14]));
                        }
                    } else {
                        u64 s0_off47 = use_s0_16x6_48 ? 240945152ULL : 60236288ULL;
                        u64 k15 = 0ULL, p15 = 1ULL;
                        #pragma unroll
                        for (int j = 0; j < 6; j++) { u64 ej = (k >> (4 * j)) & 0xFULL; if (ej > 14ULL) ej = 14ULL; k15 += ej * p15; p15 *= 15ULL; }
                        u64 pidx = s0_off47 + 2ULL * (((u64)st43 * 182250000ULL) + ((u64)pat * 11390625ULL) + k15);
                        u32 lo = (u32)__ldg(&lin6_w[pidx]);
                        u32 hi = (u32)__ldg(&lin6_w[pidx + 1ULL]);
                        lin6_acc += __uint_as_float(lo | (hi << 16));
                        u64 k15b = 0ULL, p15b = 1ULL;
                        #pragma unroll
                        for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE16X6[pat + 8][j]]]; if (ej > 14ULL) ej = 14ULL; k15b += ej * p15b; p15b *= 15ULL; }
                        u64 pidxb = s0_off47 + 2ULL * (((u64)st43 * 182250000ULL) + ((u64)(pat + 8) * 11390625ULL) + k15b);
                        u32 lob = (u32)__ldg(&lin6_w[pidxb]);
                        u32 hib = (u32)__ldg(&lin6_w[pidxb + 1ULL]);
                        lin6_acc += __uint_as_float(lob | (hib << 16));
                    }
                } else if (use_6s_44) {
                    if (st43 < 0) {
                        u64 k14 = 0ULL, p14 = 1ULL;
                        #pragma unroll
                        for (int j = 0; j < 6; j++) { u64 ej = (k >> (4 * j)) & 0xFULL; if (ej > 13ULL) ej = 13ULL; k14 += ej * p14; p14 *= 14ULL; }
                        lin6_acc += bf16_to_f32(__ldg(&lin6_w[(u64)pat * 7529536ULL + k14]));
                    } else {
                        u64 k15 = 0ULL, p15 = 1ULL;
                        #pragma unroll
                        for (int j = 0; j < 6; j++) { u64 ej = (k >> (4 * j)) & 0xFULL; if (ej > 14ULL) ej = 14ULL; k15 += ej * p15; p15 *= 15ULL; }
                        u64 pidx = 60236288ULL + 2ULL * (((u64)st43 * 91125000ULL) + ((u64)pat * 11390625ULL) + k15);
                        u32 lo = (u32)__ldg(&lin6_w[pidx]);
                        u32 hi = (u32)__ldg(&lin6_w[pidx + 1ULL]);
                        lin6_acc += __uint_as_float(lo | (hi << 16));
                    }
                } else if (use_6s_43) {
                    u64 lidx43;
                    if (st43 < 0) {
                        u64 k14 = 0ULL, p14 = 1ULL;
                        #pragma unroll
                        for (int j = 0; j < 6; j++) { u64 ej = (k >> (4 * j)) & 0xFULL; if (ej > 13ULL) ej = 13ULL; k14 += ej * p14; p14 *= 14ULL; }
                        lidx43 = (u64)pat * 7529536ULL + k14;
                    } else {
                        u64 k15 = 0ULL, p15 = 1ULL;
                        #pragma unroll
                        for (int j = 0; j < 6; j++) { u64 ej = (k >> (4 * j)) & 0xFULL; if (ej > 14ULL) ej = 14ULL; k15 += ej * p15; p15 *= 15ULL; }
                        lidx43 = 60236288ULL + ((u64)st43 * 91125000ULL) + ((u64)pat * 11390625ULL) + k15;
                    }
                    lin6_acc += bf16_to_f32(__ldg(&lin6_w[lidx43]));
                } else if (use_7s_42) {
                    u64 lidx42;
                    if (st42 < 0) {
                        u64 k14 = 0ULL, p14 = 1ULL;
                        #pragma unroll
                        for (int j = 0; j < 6; j++) { u64 ej = (k >> (4 * j)) & 0xFULL; if (ej > 13ULL) ej = 13ULL; k14 += ej * p14; p14 *= 14ULL; }
                        lidx42 = (u64)pat * 7529536ULL + k14;
                    } else {
                        u32 h21 = (((u32)k * 2654435761u) ^ ((u32)k >> 11)) & ((1u << 21) - 1u);
                        lidx42 = 60236288ULL + ((u64)st42 * (8ULL << 21)) + ((u64)pat << 21) + (u64)h21;
                    }
                    lin6_acc += bf16_to_f32(__ldg(&lin6_w[lidx42]));
                } else if (use_3s_41) {
                    u8 es[6];
                    #pragma unroll
                    for (int j = 0; j < 6; j++) es[j] = (u8)((k >> (4 * j)) & 0xFu);
                    lin6_acc += lin41_lookup_val(lin6_w, st41, pat, es, A41, B41);
                } else if (use_s3_38) {
                    u8 es[6];
                    #pragma unroll
                    for (int j = 0; j < 6; j++) es[j] = (u8)((k >> (4 * j)) & 0xFu);
                    lin6_acc += lin38_lookup_val(lin6_w, st3, pat, es);
                } else {
                    u64 lidx;
                    if (use_var2_35 || use_var2_36) {
                        u8 es[6];
                        #pragma unroll
                        for (int j = 0; j < 6; j++) {
                            u8 e = (u8)((k >> (4 * j)) & 0xFu);
                            es[j] = (e > 14u) ? 14u : e;
                        }
                        lidx = use_var2_36 ? lin36_lookup_idx(pat, max_e, es) : lin35_lookup_idx(pat, max_e, es);
                    } else if (use_h20) {
                        u32 h20 = (((u32)k * 2654435761u) ^ ((u32)k >> 11)) & 0xFFFFFu;
                        lidx = off_lin + (u64)h20;
                    } else if (is_c33_early) {
                        u32 h22 = (((u32)k * 2654435761u) ^ ((u32)k >> 11)) & 0x3FFFFFu;
                        lidx = off_lin + (u64)h22;
                    } else if (use_exact_base) {
                        lidx = off_lin + k_ex;
                    } else {
                        lidx = off_lin + (h & lin_mask);
                    }
                    lin6_acc += bf16_to_f32(__ldg(&lin6_w[lidx]));
                }
            }
            const u16 *erow = emb6_w + (off_emb + (h & emb_mask)) * (u64)emb_dim;
            for (int d = 0; d < emb_dim; d++) {
                eacc[d] += bf16_to_f32(__ldg(&erow[d]));
            }
        }
        int base_d = pat * emb_dim;
        for (int d = 0; d < emb_dim; d++) {
            dst[base_d + d] = f32_to_bf16(eacc[d] * 0.125f);
        }
    }

    // 2. 2x4 Row-Pair (lin_r24 + Kronecker) & 2x3 Corner-Block (Kronecker) across 8 D4 orientations
    float lin_r24_acc = 0.0f;
    float kr24_acc[32];
    float kr23_acc[32];
    for (int d = 0; d < kr_dim; d++) {
        kr24_acc[d] = 0.0f;
        kr23_acc[d] = 0.0f;
    }

    #pragma unroll
    for (int s = 0; s < 8; s++) {
        u32 r0 = (u32)cells[C_D4_PERMS[s][0]]
               | ((u32)cells[C_D4_PERMS[s][1]] << 4)
               | ((u32)cells[C_D4_PERMS[s][2]] << 8)
               | ((u32)cells[C_D4_PERMS[s][3]] << 12);
        u32 r1 = (u32)cells[C_D4_PERMS[s][4]]
               | ((u32)cells[C_D4_PERMS[s][5]] << 4)
               | ((u32)cells[C_D4_PERMS[s][6]] << 8)
               | ((u32)cells[C_D4_PERMS[s][7]] << 12);
        u64 k_r24 = (u64)r0 | ((u64)r1 << 16);
        u64 h_r24 = (k_r24 * PRIME_R24) ^ (k_r24 >> 13);
        lin_r24_acc += bf16_to_f32(__ldg(&lin_r24_w[h_r24 & r24_mask]));

        const u16 *ra = kr_r24_a + (u64)r0 * (u64)kr_dim;
        const u16 *rb = kr_r24_b + (u64)r1 * (u64)kr_dim;
        for (int d = 0; d < kr_dim; d++) {
            kr24_acc[d] += bf16_to_f32(__ldg(&ra[d])) * bf16_to_f32(__ldg(&rb[d]));
        }

        u32 ctop = r0 & 0xFFFu;
        u32 cbot = r1 & 0xFFFu;
        const u16 *ca = kr_c23_a + (u64)ctop * (u64)kr_dim;
        const u16 *cb = kr_c23_b + (u64)cbot * (u64)kr_dim;
        for (int d = 0; d < kr_dim; d++) {
            kr23_acc[d] += bf16_to_f32(__ldg(&ca[d])) * bf16_to_f32(__ldg(&cb[d]));
        }
    }

    int off = 8 * emb_dim;
    for (int d = 0; d < kr_dim; d++) dst[off + d] = f32_to_bf16(kr24_acc[d] * 0.125f);
    off += kr_dim;
    for (int d = 0; d < kr_dim; d++) dst[off + d] = f32_to_bf16(kr23_acc[d] * 0.125f);
    off += kr_dim;

    // 3. Stage embedding (16 dims)
    const u16 *se = stage_emb + (u64)stage_b * 16ULL;
    #pragma unroll
    for (int d = 0; d < 16; d++) dst[off + d] = __ldg(&se[d]);
    off += 16;

    // 4. 12 D4-invariant global scalar features
    int h_pairs = 0, v_pairs = 0;
    float dh = 0.0f, dv = 0.0f;
    #pragma unroll
    for (int r = 0; r < 4; r++) {
        #pragma unroll
        for (int c = 0; c < 3; c++) {
            int a = (int)cells[4 * r + c];
            int bb = (int)cells[4 * r + c + 1];
            if (a == bb && a > 0 && a < 15) h_pairs++;
            dh += fabsf((float)(a - bb));
        }
    }
    #pragma unroll
    for (int r = 0; r < 3; r++) {
        #pragma unroll
        for (int c = 0; c < 4; c++) {
            int a = (int)cells[4 * r + c];
            int bb = (int)cells[4 * (r + 1) + c];
            if (a == bb && a > 0 && a < 15) v_pairs++;
            dv += fabsf((float)(a - bb));
        }
    }
    int cmax = (int)cells[0];
    if ((int)cells[3] > cmax) cmax = (int)cells[3];
    if ((int)cells[12] > cmax) cmax = (int)cells[12];
    if ((int)cells[15] > cmax) cmax = (int)cells[15];

    dst[off + 0]  = f32_to_bf16((float)empty_cnt * (1.0f / 16.0f));
    dst[off + 1]  = f32_to_bf16(tsum * (1.0f / 32768.0f));
    dst[off + 2]  = f32_to_bf16((float)max_e * (1.0f / 15.0f));
    dst[off + 3]  = f32_to_bf16((float)(h_pairs + v_pairs) * (1.0f / 24.0f));
    dst[off + 4]  = f32_to_bf16((float)__popc(seen_mask >> 1) * (1.0f / 15.0f));
    dst[off + 5]  = f32_to_bf16((cmax == max_e) ? 1.0f : 0.0f);
    dst[off + 6]  = f32_to_bf16((empty_cnt <= 3) ? 1.0f : 0.0f);
    dst[off + 7]  = f32_to_bf16((empty_cnt == 0) ? 1.0f : 0.0f);
    dst[off + 8]  = f32_to_bf16((empty_cnt == 1) ? 1.0f : 0.0f);
    dst[off + 9]  = f32_to_bf16((empty_cnt <= 2) ? 1.0f : 0.0f);
    dst[off + 10] = f32_to_bf16(0.5f * ((dh / 12.0f) + (dv / 12.0f)) * (1.0f / 15.0f));
    dst[off + 11] = f32_to_bf16((tsum >= 28672.0f) ? 1.0f : 0.0f);

    if (lin_bits == 49 && st43 >= 0) {
        lin6_acc += eval_rel8_49(cells, max_e, st43, lin6_w);
    }
    float phi_scale = (lin_bits == 28 || lin_bits == 29) ? 2.0e-5f : (use_phi_fp32 ? 1.0e-5f : 0.0f);
    float base_lin = ((use_h20 || use_exact_base || is_c33_early || use_var2_35 || use_var2_36 || use_s3_38 || use_3s_41 || use_7s_42 || use_6s_43 || use_6s_44 || use_16x6_47) ? lin6_acc : (lin6_acc * 0.125f))
                   + (phi_sum * phi_scale);
    if (lin_bits == 32) {
        base_lin = cal32_wtot_to_prob(base_lin, tsum_c14);
    } else if (lin_bits == 33) {
        base_lin = cal33_wtot_to_prob(base_lin, tsum_c14, is_c33_late);
    } else if (lin_bits == 35) {
        base_lin = cal35_wtot_to_prob(base_lin, tsum_c14);
    } else if (lin_bits == 36) {
        base_lin = cal36_wtot_to_prob(base_lin, tsum_c14);
    } else if (lin_bits == 37) {
        base_lin = fminf(0.999f, fmaxf(1e-5f, base_lin * 0.10f));
    } else if (lin_bits == 38) {
        base_lin = fminf(0.999f, fmaxf(1e-5f, (base_lin + 3.20f) * 0.10f));
    } else if (lin_bits == 39) {
        base_lin = (max_e < 14)
            ? fminf(0.49f, fmaxf(1e-5f, (base_lin + 3.20f) * 0.10f))
            : fminf(0.9999f, fmaxf(1e-5f, base_lin));
    } else if (lin_bits == 40) {
        base_lin = (max_e < 14)
            ? fminf(0.25f, fmaxf(1e-5f, (base_lin + 3.20f) * 0.05f))
            : fminf(0.999f, fmaxf(1e-5f, base_lin * 0.10f));
    } else if (lin_bits == 41) {
        float phi_m = bf16_to_f32(__ldg(&lin6_w[121243144ULL + 12ULL + (u64)st41]));
        float sc41  = bf16_to_f32(__ldg(&lin6_w[121243144ULL + (u64)(st41 * 4 + 2)]));
        float bi41  = bf16_to_f32(__ldg(&lin6_w[121243144ULL + (u64)(st41 * 4 + 3)]));
        float pmax  = (st41 == 0) ? 0.35f : ((st41 == 1) ? 0.999f : 0.9999f);
        base_lin = fminf(pmax, fmaxf(1e-5f, (base_lin + phi_sum * 1.0e-5f * phi_m) * sc41 + bi41));
    } else if (lin_bits == 42) {
        base_lin = (max_e < 14)
            ? fminf(0.25f, fmaxf(1e-5f, (base_lin + phi_sum * 1.0e-5f + 3.20f) * 0.05f))
            : fminf(0.9999f, fmaxf(1e-5f, base_lin * 0.33333334f));
    } else if (lin_bits == 43 || lin_bits == 44 || lin_bits == 45 || lin_bits == 46 || lin_bits == 47 || lin_bits == 49) {
        base_lin = (max_e < 14)
            ? fminf(0.25f, fmaxf(1e-5f, (base_lin + phi_sum * 1.0e-5f + 3.20f) * 0.05f))
            : fminf(0.9999f, fmaxf(1e-5f, base_lin));
    } else if (lin_bits == 48) {
        base_lin = fminf(0.9999f, fmaxf(1e-5f, base_lin));
    }
    out_lin_logit[bi] = base_lin + (lin_r24_acc * 0.125f);
}

// ---------------------------------------------------------------------------
// Kernel 2: Bias + SiLU in-place on BF16 tensor [B, D]
// ---------------------------------------------------------------------------
extern "C" __global__ void bf16_bias_silu(
    u16 *__restrict__ x,
    const u16 *__restrict__ bias,
    int B, int D
) {
    int idx = blockIdx.x * blockDim.x + threadIdx.x;
    int total = B * D;
    if (idx >= total) return;
    int col = idx % D;
    float v = bf16_to_f32(x[idx]) + bf16_to_f32(__ldg(&bias[col]));
    x[idx] = f32_to_bf16(silu_f32(v));
}

// ---------------------------------------------------------------------------
// Kernel 3: LayerNorm [B, D] (1 block = 1 row, blockDim.x = 256, works for any D <= 1024)
// ---------------------------------------------------------------------------
extern "C" __global__ void bf16_layernorm(
    const u16 *__restrict__ x,
    const u16 *__restrict__ gamma,
    const u16 *__restrict__ beta,
    u16 *__restrict__ y,
    int B, int D
) {
    int row = blockIdx.x;
    if (row >= B) return;
    int tid = threadIdx.x;

    const u16 *xr = x + (u64)row * (u64)D;
    u16 *yr = y + (u64)row * (u64)D;

    __shared__ float s_sum[256];
    __shared__ float s_sq[256];

    float lsum = 0.0f;
    float lsq = 0.0f;
    for (int d = tid; d < D; d += blockDim.x) {
        float v = bf16_to_f32(xr[d]);
        lsum += v;
        lsq += v * v;
    }
    s_sum[tid] = lsum;
    s_sq[tid] = lsq;
    __syncthreads();

    for (int s = 128; s > 0; s >>= 1) {
        if (tid < s) {
            s_sum[tid] += s_sum[tid + s];
            s_sq[tid] += s_sq[tid + s];
        }
        __syncthreads();
    }
    float mean = s_sum[0] / (float)D;
    float var = s_sq[0] / (float)D - mean * mean;
    if (var < 0.0f) var = 0.0f;
    float inv_std = rsqrtf(var + 1e-5f);

    for (int d = tid; d < D; d += blockDim.x) {
        float v = (bf16_to_f32(xr[d]) - mean) * inv_std;
        float out = v * bf16_to_f32(__ldg(&gamma[d])) + bf16_to_f32(__ldg(&beta[d]));
        yr[d] = f32_to_bf16(out);
    }
}

// ---------------------------------------------------------------------------
// Kernel 4: SwiGLU activation on fused [B, 2*F] -> [B, F] BF16
// ---------------------------------------------------------------------------
extern "C" __global__ void bf16_swiglu(
    const u16 *__restrict__ gu,       // [B, 2 * F]
    const u16 *__restrict__ gate_b,   // [F]
    const u16 *__restrict__ up_b,     // [F]
    u16 *__restrict__ out,            // [B, F]
    int B, int F
) {
    int idx = blockIdx.x * blockDim.x + threadIdx.x;
    int total = B * F;
    if (idx >= total) return;
    int row = idx / F;
    int col = idx - row * F;
    const u16 *r = gu + (u64)row * (u64)(2 * F);
    float g = bf16_to_f32(r[col]) + bf16_to_f32(__ldg(&gate_b[col]));
    float u = bf16_to_f32(r[F + col]) + bf16_to_f32(__ldg(&up_b[col]));
    out[idx] = f32_to_bf16(silu_f32(g) * u);
}

// ---------------------------------------------------------------------------
// Kernel 5: Residual add + bias in-place: x[i] += y[i] + bias[i % D]
// ---------------------------------------------------------------------------
extern "C" __global__ void bf16_residual_add_bias(
    u16 *__restrict__ x,
    const u16 *__restrict__ y,
    const u16 *__restrict__ bias,
    int B, int D
) {
    int idx = blockIdx.x * blockDim.x + threadIdx.x;
    int total = B * D;
    if (idx >= total) return;
    int col = idx % D;
    float v = bf16_to_f32(x[idx]) + bf16_to_f32(y[idx]) + bf16_to_f32(__ldg(&bias[col]));
    x[idx] = f32_to_bf16(v);
}

// ---------------------------------------------------------------------------
// Kernel 6: Fused final LayerNorm + out_head(D -> 2) + lin_logit + log_sigmoid
// Grid: B, Block: 256 (1 block per board)
// ---------------------------------------------------------------------------
extern "C" __global__ void sngp_out_head(
    const u16 *__restrict__ x,          // [B, D]
    const u16 *__restrict__ norm_w,     // [D]
    const u16 *__restrict__ norm_b,     // [D]
    const u16 *__restrict__ head_w,     // [2, D]
    const u16 *__restrict__ head_b,     // [2]
    const float *__restrict__ lin_logit,// [B]
    float *__restrict__ out_l,          // [B]
    float *__restrict__ out_s,          // [B]
    int B, int D, int lin_bits
) {
    int row = blockIdx.x;
    if (row >= B) return;
    int tid = threadIdx.x;

    const u16 *xr = x + (u64)row * (u64)D;

    __shared__ float s_sum[256];
    __shared__ float s_sq[256];
    __shared__ float s_h0[256];
    __shared__ float s_h1[256];

    float lsum = 0.0f, lsq = 0.0f;
    for (int d = tid; d < D; d += blockDim.x) {
        float v = bf16_to_f32(xr[d]);
        lsum += v;
        lsq += v * v;
    }
    s_sum[tid] = lsum;
    s_sq[tid] = lsq;
    __syncthreads();
    for (int s = 128; s > 0; s >>= 1) {
        if (tid < s) {
            s_sum[tid] += s_sum[tid + s];
            s_sq[tid] += s_sq[tid + s];
        }
        __syncthreads();
    }
    float mean = s_sum[0] / (float)D;
    float var = s_sq[0] / (float)D - mean * mean;
    if (var < 0.0f) var = 0.0f;
    float inv_std = rsqrtf(var + 1e-5f);

    float h0 = 0.0f, h1 = 0.0f;
    const u16 *w0 = head_w;
    const u16 *w1 = head_w + D;
    for (int d = tid; d < D; d += blockDim.x) {
        float nv = (bf16_to_f32(xr[d]) - mean) * inv_std * bf16_to_f32(__ldg(&norm_w[d]))
                 + bf16_to_f32(__ldg(&norm_b[d]));
        h0 += nv * bf16_to_f32(__ldg(&w0[d]));
        h1 += nv * bf16_to_f32(__ldg(&w1[d]));
    }
    s_h0[tid] = h0;
    s_h1[tid] = h1;
    __syncthreads();
    for (int s = 128; s > 0; s >>= 1) {
        if (tid < s) {
            s_h0[tid] += s_h0[tid + s];
            s_h1[tid] += s_h1[tid + s];
        }
        __syncthreads();
    }
    if (tid == 0) {
        float logit = s_h0[0] + bf16_to_f32(__ldg(&head_b[0])) + lin_logit[row];
        float aux   = s_h1[0] + bf16_to_f32(__ldg(&head_b[1]));
        out_l[row] = (lin_bits >= 30 && lin_bits <= 49) ? prob_to_log_s(logit) : logsigmoid_clamped(logit);
        out_s[row] = aux;
    }
}

// ---------------------------------------------------------------------------
// Kernel 7: Pure-CUDA Tiled GEMM fallback: C[M, N] = A[M, K] * B[N, K]^T (all BF16, FP32 acc)
// Used only if libcublas.so is unavailable; 16x16 shared tiles
// ---------------------------------------------------------------------------
extern "C" __global__ void bf16_gemm_nt_fallback(
    const u16 *__restrict__ A,  // [M, K] row-major
    const u16 *__restrict__ B,  // [N, K] row-major (transposed)
    u16 *__restrict__ C,        // [M, N] row-major
    int M, int N, int K
) {
    __shared__ float As[16][16];
    __shared__ float Bs[16][16];

    int gx = (N + 15) / 16;
    int bx = blockIdx.x % gx;
    int by = blockIdx.x / gx;
    int tx = threadIdx.x & 15;
    int ty = threadIdx.x >> 4;

    int row = by * 16 + ty;
    int col = bx * 16 + tx;
    float acc = 0.0f;

    for (int k0 = 0; k0 < K; k0 += 16) {
        int ka = k0 + tx;
        int kb = k0 + ty;
        As[ty][tx] = (row < M && ka < K) ? bf16_to_f32(A[(u64)row * K + ka]) : 0.0f;
        Bs[ty][tx] = (col < N && kb < K) ? bf16_to_f32(B[(u64)col * K + kb]) : 0.0f;
        __syncthreads();
        #pragma unroll
        for (int t = 0; t < 16; t++) {
            acc += As[ty][t] * Bs[t][tx];
        }
        __syncthreads();
    }
    if (row < M && col < N) {
        C[(u64)row * N + col] = f32_to_bf16(acc);
    }
}

// ---------------------------------------------------------------------------
// Kernel 8: GPU-Resident cprob-Pruned Cole-Hopf Expectimax (1.5 -> 5.5-ply)
// Evaluates d_lin6 (zero-collision 2-stage BF16) + d_lin_r24 + exact VHT2 + G_hi Gauge!
// 1 thread per (game, root_dir, root_spawn) -> 20,000+ concurrent threads saturating GPU!
// ---------------------------------------------------------------------------

struct SearchTask {
    u64 board;      // depth-1 spawned board (max_e <= 15)
    u32 root_rank;  // gauge_rank16(b_root)
    u32 max_depth;  // remaining chance plies: 0=1.5ply, 1=2.5ply, 2=3.5ply, 3=4.5ply, 4=5.5ply
    float init_prob;
    float min_prob;
};

__device__ __forceinline__ u64 transpose_u64(u64 x) {
    u64 a1 = x & 0xF0F00F0FF0F00F0FULL;
    u64 a2 = x & 0x0000F0F00000F0F0ULL;
    u64 a3 = x & 0x0F0F00000F0F0000ULL;
    u64 a  = a1 | (a2 << 12) | (a3 >> 12);
    u64 b1 = a & 0xFF00FF0000FF00FFULL;
    u64 b2 = a & 0x00FF00FF00000000ULL;
    u64 b3 = a & 0x00000000FF00FF00ULL;
    return b1 | (b2 >> 24) | (b3 << 24);
}

__device__ __forceinline__ u64 flip_h_u64(u64 b) {
    return ((b & 0x000F000F000F000FULL) << 12) | ((b & 0x00F000F000F000F0ULL) << 4)
         | ((b & 0x0F000F000F000F00ULL) >> 4)  | ((b & 0xF000F000F000F000ULL) >> 12);
}

__device__ __forceinline__ u64 flip_v_u64(u64 b) {
    return (b << 48) | ((b << 16) & 0x0000FFFF00000000ULL)
         | ((b >> 16) & 0x00000000FFFF0000ULL) | (b >> 48);
}

__device__ __forceinline__ u64 vht_mix64(u64 x) {
    x ^= x >> 30; x *= 0xBF58476D1CE4E5B9ULL;
    x ^= x >> 27; x *= 0x94D049BB133111EBULL;
    x ^= x >> 31;
    return x;
}

__device__ __forceinline__ bool row_merges_15(u32 row) {
    u32 prev = 0u;
    #pragma unroll
    for (int i = 0; i < 4; i++) {
        u32 e = (row >> (4 * i)) & 0xFu;
        if (e == 0u) continue;
        if (e == 15u && prev == 15u) return true;
        prev = e;
    }
    return false;
}

__device__ __forceinline__ u64 move_u64_fast(
    u64 b, int dir, const u16 *__restrict__ tl, const u16 *__restrict__ tr, bool &made_65k
) {
    made_65k = false;
    u64 t = (dir >= 2) ? transpose_u64(b) : b;
    // Fast check if >= 2 tiles with e==15 exist (rare: only at 65,536 merge!)
    u64 m15 = t & (t >> 1) & (t >> 2) & (t >> 3) & 0x1111111111111111ULL;
    if (__popcll(m15) >= 2) {
        #pragma unroll
        for (int i = 0; i < 4; i++) {
            if (row_merges_15((u32)((t >> (16 * i)) & 0xFFFFu))) {
                made_65k = true;
                return b ^ 1ULL; // distinct non-equal marker
            }
        }
    }
    const u16 *tbl = (dir & 1) ? tr : tl;
    u64 r = 0ULL;
    #pragma unroll
    for (int i = 0; i < 4; i++) {
        u32 row = (u32)((t >> (16 * i)) & 0xFFFFu);
        u32 nr = row ^ (u32)__ldg(&tbl[row]);
        r |= ((u64)nr << (16 * i));
    }
    return (dir >= 2) ? transpose_u64(r) : r;
}

// Exact bit-identical Highest-Gap Gauge Isomorphism G_hi (matching play_omega.rs)
__device__ __forceinline__ u64 apply_ghi_u64(u64 b) {
    u32 max_e = 0u, cnt15 = 0u, present = 0u, dup = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu);
        if (e > max_e) max_e = e;
        if (e == 15u) cnt15++;
        if (e >= 1u && e <= 15u) {
            u32 bit = 1u << e;
            if (present & bit) dup |= bit;
            present |= bit;
        }
    }
    if (max_e != 15u || cnt15 != 1u) return b;
    int gap = -1;
    // Full algebraic gap search down to e=1: unlocks exact G_hi projection on K=9 Boss (65,408..65,535)
    // so K=9 boards project cleanly to max_e=14 (S10 tight specialist & post32k_home.vht2) instead of S1!
    for (int e = 14; e >= 1; e--) {
        if (((present >> e) & 1u) == 0u) { gap = e; break; }
    }
    if (gap < 0) return b;
    if ((dup >> (gap + 1)) != 0u) return b; // immediate giant merge above gap
    u64 out = 0ULL;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu);
        if ((int)e > gap) e -= 1u;
        out |= ((u64)e << (4 * i));
    }
    return out;
}

// Exact bit-identical gauge_rank16 (matching play_omega.rs)
__device__ __forceinline__ u32 gauge_rank_u64(u64 b) {
    u32 max_e = 0u, cnt15 = 0u, present = 0u, gsum7 = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu);
        if (e > max_e) max_e = e;
        if (e == 15u) cnt15++;
        if (e >= 7u && e <= 15u) {
            present |= (1u << e);
            gsum7 += (1u << e);
        }
    }
    if (max_e < 15u) return 0u;
    if (cnt15 >= 2u) return 30u;
    if (gsum7 >= 65536u) return 9u;
    for (int e = 14; e >= 7; e--) {
        if (((present >> e) & 1u) == 0u) return (u32)(15 - e);
    }
    return 9u;
}

__device__ __forceinline__ bool vht2_probe_u64(
    const u32 *__restrict__ vht_slots,
    u64 vht_mask,
    u64 vht_min_sum,
    u64 b_eff,
    float &log_s_out
) {
    if (vht_mask == 0ULL) return false;
    u32 mx = 0u, ts = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b_eff >> (4 * i)) & 0xFu);
        if (e > mx) mx = e;
        if (e) ts += (1u << e);
    }
    if (mx > 14u || (u64)ts < vht_min_sum || ts > 33280u) return false;

    u64 t = transpose_u64(b_eff);
    u64 fv = flip_v_u64(b_eff);
    u64 ftv = flip_v_u64(t);
    u64 cb = b_eff;
    u64 s1 = flip_h_u64(b_eff); if (s1 < cb) cb = s1;
    if (fv < cb) cb = fv;
    u64 s3 = flip_h_u64(fv);    if (s3 < cb) cb = s3;
    if (t < cb) cb = t;
    u64 s5 = flip_h_u64(t);     if (s5 < cb) cb = s5;
    if (ftv < cb) cb = ftv;
    u64 s7 = flip_h_u64(ftv);   if (s7 < cb) cb = s7;

    u64 h = vht_mix64(cb);
    u32 tag = (u32)((h >> 44) & 0xFFFFFu);
    if (tag == 0u) tag = 1u;
    u64 base = h & vht_mask;
    #pragma unroll
    for (int pr = 0; pr < 4; pr++) {
        u32 raw = __ldg(&vht_slots[(base + (u64)pr) & vht_mask]);
        if (raw == 0u) return false;
        if ((raw & 0xFu) != 0u && ((raw >> 12) & 0xFFFFFu) == tag) {
            u32 q = (raw >> 4) & 0xFFu;
            if (q == 255u) { log_s_out = 0.0f; }
            else if (q == 0u) { log_s_out = -30.0f; }
            else {
                float d = (255.0f - (float)q) * (1.0f / 255.0f);
                float p = 1.0f - d * d;
                log_s_out = (p > 1e-13f) ? fmaxf(-30.0f, __logf(p)) : -30.0f;
            }
            return true;
        }
    }
    return false;
}

__device__ __forceinline__ u64 canon_u64(u64 b) {
    u64 t = transpose_u64(b);
    u64 fv = flip_v_u64(b);
    u64 ftv = flip_v_u64(t);
    u64 cb = b;
    u64 s1 = flip_h_u64(b);   if (s1 < cb) cb = s1;
    if (fv < cb) cb = fv;
    u64 s3 = flip_h_u64(fv);  if (s3 < cb) cb = s3;
    if (t < cb) cb = t;
    u64 s5 = flip_h_u64(t);   if (s5 < cb) cb = s5;
    if (ftv < cb) cb = ftv;
    u64 s7 = flip_h_u64(ftv); if (s7 < cb) cb = s7;
    return cb;
}

__device__ __forceinline__ u64 ld_u64_cg(const u64 *ptr) {
    u64 v;
    asm volatile("ld.global.cg.u64 %0, [%1];" : "=l"(v) : "l"(ptr));
    return v;
}

__device__ __forceinline__ void st_u64_cg(u64 *ptr, u64 v) {
    asm volatile("st.global.cg.u64 [%0], %1;" :: "l"(ptr), "l"(v));
}

__device__ __forceinline__ u32 pack8x3_u32_dp(u32 x) {
    x = (x & 0x07070707u) | ((x & 0x70707070u) >> 1);
    x = (x & 0x003F003Fu) | ((x & 0x3F003F00u) >> 2);
    return (x & 0x00000FFFu) | ((x & 0x0FFF0000u) >> 4);
}

__device__ __forceinline__ float eval_rel8_49_u64(
    u64 b14,
    int max_e,
    int st43,
    const u16 *__restrict__ lin6_w
) {
    u32 mx = (max_e < 6) ? 6u : ((max_e > 14) ? 14u : (u32)max_e);
    u32 ref0 = mx;
    u32 ref3 = (mx > 3u) ? (mx - 3u) : 6u;
    if (ref3 < 6u) ref3 = 6u;
    u64 bq0 = 0ULL, bq3 = 0ULL;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b14 >> (4 * i)) & 0xFu);
        u32 r0 = (e == 0u) ? 0u : ((e >= ref0) ? 7u : ((ref0 - e >= 6u) ? 1u : (7u - (ref0 - e))));
        u32 r3 = (e == 0u) ? 0u : ((e >= ref3) ? 7u : ((ref3 - e >= 6u) ? 1u : (7u - (ref3 - e))));
        bq0 |= ((u64)r0) << (4 * i);
        bq3 |= ((u64)r3) << (4 * i);
    }
    u64 b0 = 3705236288ULL + (u64)st43 * 67108864ULL;
    u64 b1 = b0 + (1ULL << 24);
    u64 b2 = b0 + (2ULL << 24);
    u64 b3 = b0 + (3ULL << 24);
    float acc = 0.0f;
    #define ACC_REL8_SYM(q0v, q3v) do { \
        acc += bf16_to_f32(__ldg(&lin6_w[b0 + (u64)pack8x3_u32_dp((u32)(q0v))])); \
        acc += bf16_to_f32(__ldg(&lin6_w[b1 + (u64)pack8x3_u32_dp((u32)(q3v))])); \
        acc += bf16_to_f32(__ldg(&lin6_w[b2 + (u64)pack8x3_u32_dp((u32)((q3v) >> 16))])); \
        acc += bf16_to_f32(__ldg(&lin6_w[b3 + (u64)pack8x3_u32_dp((u32)((q0v) & 0x00FFFFFFULL) | ((u32)(((q0v) >> 32) & 0xFFULL) << 24))])); \
    } while (0)
    u64 q0_fv = flip_v_u64(bq0), q3_fv = flip_v_u64(bq3);
    ACC_REL8_SYM(bq0, bq3);
    ACC_REL8_SYM(flip_h_u64(bq0), flip_h_u64(bq3));
    ACC_REL8_SYM(q0_fv, q3_fv);
    ACC_REL8_SYM(flip_h_u64(q0_fv), flip_h_u64(q3_fv));
    u64 q0_t = transpose_u64(bq0), q3_t = transpose_u64(bq3);
    u64 q0_tv = flip_v_u64(q0_t), q3_tv = flip_v_u64(q3_t);
    ACC_REL8_SYM(q0_t, q3_t);
    ACC_REL8_SYM(flip_h_u64(q0_t), flip_h_u64(q3_t));
    ACC_REL8_SYM(q0_tv, q3_tv);
    ACC_REL8_SYM(flip_h_u64(q0_tv), flip_h_u64(q3_tv));
    #undef ACC_REL8_SYM
    return acc;
}

__device__ __noinline__ float eval_lin49_core(
    u64 b_eff,
    int lin_bits,
    const u16 *__restrict__ lin6_w,
    float head_b0
) {
    // Zero-spill register-only evaluation: NO local byte arrays (0 LDL stack spills!).
    // Clamp every 0xF nibble to 0xE in 4 bitwise ops (15 ^ 1 = 14).
    u64 is15 = b_eff & (b_eff >> 1) & (b_eff >> 2) & (b_eff >> 3) & 0x1111111111111111ULL;
    u64 b14 = b_eff ^ is15;
    int max_e = 0;
    int empty_cnt = 0;
    u32 tsum = 0u;
    float phi_sum = 0.0f;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b_eff >> (4 * i)) & 0xFu);
        if (e == 0u) {
            empty_cnt++;
        } else {
            tsum += (1u << e);
            u32 ep = (e > 14u) ? 14u : e;
            if (ep >= 2u) phi_sum += (float)((int)(ep - 1u) * (int)(1u << ep));
            if ((int)e > max_e) max_e = (int)e;
        }
    }

    // Precompute all 8 D4 orientations of b14 in scalar registers (0 stack spills, 16x fewer const reads!)
    u64 s0 = b14;
    u64 s1 = flip_h_u64(b14);
    u64 s2 = flip_v_u64(b14);
    u64 s3 = flip_h_u64(s2);
    u64 s4 = transpose_u64(b14);
    u64 s5 = flip_h_u64(s4);
    u64 s6 = flip_v_u64(s4);
    u64 s7 = flip_h_u64(s6);

    float lin6_acc = 0.0f;
    if (max_e < 14) {
        #define HORNER14(sv) \
            (((((((u32)(((sv) >> c5) & 0xFu) * 14u + (u32)(((sv) >> c4) & 0xFu)) * 14u \
                + (u32)(((sv) >> c3) & 0xFu)) * 14u + (u32)(((sv) >> c2) & 0xFu)) * 14u \
                + (u32)(((sv) >> c1) & 0xFu)) * 14u + (u32)(((sv) >> c0) & 0xFu)))
        for (int pat = 0; pat < 8; pat++) {
            u64 pbase = (u64)pat * 7529536ULL;
            int c0 = 4 * (int)C_TUPLE6[pat][0];
            int c1 = 4 * (int)C_TUPLE6[pat][1];
            int c2 = 4 * (int)C_TUPLE6[pat][2];
            int c3 = 4 * (int)C_TUPLE6[pat][3];
            int c4 = 4 * (int)C_TUPLE6[pat][4];
            int c5 = 4 * (int)C_TUPLE6[pat][5];
            lin6_acc += bf16_to_f32(__ldg(&lin6_w[pbase + (u64)HORNER14(s0)]));
            lin6_acc += bf16_to_f32(__ldg(&lin6_w[pbase + (u64)HORNER14(s1)]));
            lin6_acc += bf16_to_f32(__ldg(&lin6_w[pbase + (u64)HORNER14(s2)]));
            lin6_acc += bf16_to_f32(__ldg(&lin6_w[pbase + (u64)HORNER14(s3)]));
            lin6_acc += bf16_to_f32(__ldg(&lin6_w[pbase + (u64)HORNER14(s4)]));
            lin6_acc += bf16_to_f32(__ldg(&lin6_w[pbase + (u64)HORNER14(s5)]));
            lin6_acc += bf16_to_f32(__ldg(&lin6_w[pbase + (u64)HORNER14(s6)]));
            lin6_acc += bf16_to_f32(__ldg(&lin6_w[pbase + (u64)HORNER14(s7)]));
        }
        #undef HORNER14
        float base_lin = fminf(0.25f, fmaxf(1e-5f, (lin6_acc + phi_sum * 1.0e-5f + 3.20f) * 0.05f));
        return prob_to_log_s(base_lin + head_b0);
    }

    int st43 = (lin_bits == 44)
        ? ((max_e > 14) ? 0 : (((u32)tsum >= 24576u) + ((u32)tsum >= 28672u) + ((u32)tsum >= 30720u) + ((u32)tsum >= 31744u)))
        : ((lin_bits == 45)
        ? ((max_e > 14) ? 0 : ((empty_cnt <= 3 ? 3 : 0) + (((u32)tsum >= 28672u) + ((u32)tsum >= 30720u))))
        : ((max_e > 14)
        ? 9
        : ((empty_cnt <= 3 ? 5 : 0)
            + (((u32)tsum >= 24576u) + ((u32)tsum >= 28672u) + ((u32)tsum >= 30720u) + ((u32)tsum >= 31744u)))));
    // s0_off47 = 60,236,288 u16 = 120,472,576 bytes (64-byte aligned on 256B-aligned cudaMalloc)
    const float *__restrict__ lin6_f32 = (const float *)(lin6_w + 60236288ULL);
    int npats = (lin_bits == 44 || lin_bits == 45 || lin_bits == 46) ? 8 : 16;
    u64 st_base = (u64)st43 * ((u64)npats * 11390625ULL);
    #define HORNER15(sv) \
        (((((((u32)(((sv) >> c5) & 0xFu) * 15u + (u32)(((sv) >> c4) & 0xFu)) * 15u \
            + (u32)(((sv) >> c3) & 0xFu)) * 15u + (u32)(((sv) >> c2) & 0xFu)) * 15u \
            + (u32)(((sv) >> c1) & 0xFu)) * 15u + (u32)(((sv) >> c0) & 0xFu)))
    for (int pat = 0; pat < npats; pat++) {
        u64 pbase = st_base + (u64)pat * 11390625ULL;
        int c0 = 4 * (int)C_TUPLE16X6[pat][0];
        int c1 = 4 * (int)C_TUPLE16X6[pat][1];
        int c2 = 4 * (int)C_TUPLE16X6[pat][2];
        int c3 = 4 * (int)C_TUPLE16X6[pat][3];
        int c4 = 4 * (int)C_TUPLE16X6[pat][4];
        int c5 = 4 * (int)C_TUPLE16X6[pat][5];
        lin6_acc += __ldg(&lin6_f32[pbase + (u64)HORNER15(s0)]);
        lin6_acc += __ldg(&lin6_f32[pbase + (u64)HORNER15(s1)]);
        lin6_acc += __ldg(&lin6_f32[pbase + (u64)HORNER15(s2)]);
        lin6_acc += __ldg(&lin6_f32[pbase + (u64)HORNER15(s3)]);
        lin6_acc += __ldg(&lin6_f32[pbase + (u64)HORNER15(s4)]);
        lin6_acc += __ldg(&lin6_f32[pbase + (u64)HORNER15(s5)]);
        lin6_acc += __ldg(&lin6_f32[pbase + (u64)HORNER15(s6)]);
        lin6_acc += __ldg(&lin6_f32[pbase + (u64)HORNER15(s7)]);
    }
    #undef HORNER15
    if (lin_bits == 49) {
        lin6_acc += eval_rel8_49_u64(b14, max_e, st43, lin6_w);
    }
    float base_lin = fminf(0.9999f, fmaxf(1e-5f, lin6_acc));
    return prob_to_log_s(base_lin + head_b0);
}

__device__ __noinline__ float eval_lin6_legacy(
    u64 b_eff,
    int lin_bits,
    int r24_bits,
    const u16 *__restrict__ lin6_w,
    const u16 *__restrict__ lin_r24_w,
    float head_b0
) {
    u8 cells[16];
    int max_e = 0;
    int has13 = 0;
    int empty_cnt = 0;
    u32 tsum = 0u;
    u32 tsum_c14 = 0u;
    float phi_sum = 0.0f;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u8 e = (u8)((b_eff >> (4 * i)) & 0xFu);
        cells[i] = e;
        if (e == 0u) {
            empty_cnt++;
        } else {
            tsum += (1u << e);
            u8 ep = ((lin_bits == 32 || lin_bits == 33 || lin_bits == 35 || lin_bits == 36 || lin_bits == 37 || lin_bits == 38 || lin_bits == 39 || lin_bits == 40 || lin_bits == 41 || lin_bits == 42 || lin_bits == 43 || lin_bits == 44 || lin_bits == 45 || lin_bits == 46 || lin_bits == 47 || lin_bits == 48 || lin_bits == 49) && e > 14u) ? 14u : e;
            tsum_c14 += (1u << ep);
            if (ep >= 2u) phi_sum += (float)((int)(ep - 1u) * (int)(1u << ep));
            if (e == 13u) has13 = 1;
            if ((int)e > max_e) max_e = (int)e;
        }
    }

    int use_var2_35 = (lin_bits == 35);
    int use_var2_36 = (lin_bits == 36);
    int use_s3_37 = (lin_bits == 37);
    int use_s3_38 = (lin_bits == 38);
    int use_3s_41 = (lin_bits == 41);
    int use_7s_42 = (lin_bits == 42);
    int use_6s_43 = (lin_bits == 43);
    int use_6s_44 = (lin_bits == 44 || lin_bits == 45 || lin_bits == 46);
    int use_16x6_47 = (lin_bits == 47 || lin_bits == 48 || lin_bits == 49);
    int use_s0_16x6_48 = (lin_bits == 48);
    int st42 = use_7s_42 ? ((max_e < 14) ? -1 : ((max_e > 14) ? 0 : (((u32)tsum >= 28672u) + ((u32)tsum >= 30720u) + ((u32)tsum >= 31744u)))) : 0;
    int st43 = (lin_bits == 46 || lin_bits == 47 || lin_bits == 48 || lin_bits == 49)
        ? ((max_e < 14) ? -1 : ((max_e > 14) ? 9 : ((empty_cnt <= 3 ? 5 : 0) + (((u32)tsum >= 24576u) + ((u32)tsum >= 28672u) + ((u32)tsum >= 30720u) + ((u32)tsum >= 31744u)))))
        : ((lin_bits == 45)
        ? ((max_e < 14) ? -1 : ((max_e > 14) ? 0 : ((empty_cnt <= 3 ? 3 : 0) + (((u32)tsum >= 28672u) + ((u32)tsum >= 30720u)))))
        : ((use_6s_43 || use_6s_44) ? ((max_e < 14) ? -1 : ((max_e > 14) ? 0 : (((u32)tsum >= 24576u) + ((u32)tsum >= 28672u) + ((u32)tsum >= 30720u) + ((u32)tsum >= 31744u)))) : 0));
    int st41 = use_3s_41 ? ((max_e < 14) ? 0 : ((tsum_c14 >= 28672.0f) ? 2 : 1)) : 0;
    float A41 = use_3s_41 ? bf16_to_f32(__ldg(&lin6_w[121243144ULL + (u64)(st41 * 4)])) : 0.0f;
    float B41 = use_3s_41 ? bf16_to_f32(__ldg(&lin6_w[121243144ULL + (u64)(st41 * 4 + 1)])) : 0.0f;
    int use_cal33 = (lin_bits == 33);
    int is_c33_early = ((use_cal33 && max_e < 14) || use_s3_37);
    int is_c33_late  = ((use_cal33 || use_var2_35 || use_var2_36) && max_e >= 14);
    int use_4x6_s3 = (lin_bits == 29 || lin_bits == 30);
    int use_z6_s14 = (lin_bits == 28 || lin_bits == 31);
    int use_hybrid = (lin_bits == 26 || lin_bits == 39 || lin_bits == 40);
    int use_11stage_h20 = (lin_bits == 25);
    int use_exact_2stage = (lin_bits == 24 || lin_bits == 27 || lin_bits == 32 || lin_bits == 34);
    int use_phi_fp32 = (lin_bits == 26 || lin_bits == 27 || lin_bits == 28 || lin_bits == 29 || lin_bits == 32 || lin_bits == 33 || lin_bits == 35 || lin_bits == 36 || lin_bits == 37 || lin_bits == 38 || (lin_bits == 39 && max_e < 14) || lin_bits == 40);
    int use_exact_base15 = (lin_bits == 23);
    int is_z6_early = (use_z6_s14 && max_e < 14);
    int is_z6_late  = (use_z6_s14 && max_e >= 14);
    int use_4x6_lin = (is_z6_early || use_4x6_s3);
    int is_hyb_late = (use_hybrid && max_e >= 14);
    int is_hyb_early = (use_hybrid && max_e < 14);
    int use_h20 = (use_11stage_h20 || is_hyb_late);
    int use_exact_base = (use_exact_2stage || use_exact_base15 || is_hyb_early || use_z6_s14 || use_4x6_s3 || is_c33_late);
    int is_s1 = (max_e >= 13);
    int st3  = (use_s3_37 || use_s3_38) ? ((max_e >= 14) ? (has13 ? 2 : 1) : 0) : 0;
    int st11 = use_11stage_h20 ? stage_of_11(max_e, tsum, empty_cnt) : 0;
    int st8  = is_hyb_late ? stage_of_8late(max_e, tsum, empty_cnt) : 0;
    u64 lin_size = use_h20 ? (1ULL << 20)
                 : (is_c33_early ? LIN33_S0_SIZE
                 : ((is_hyb_early || is_z6_early) ? 7529536ULL
                 : ((is_z6_late || is_c33_late) ? 11390625ULL
                 : (use_exact_2stage ? (is_s1 ? 11390625ULL : 4826809ULL)
                 : (use_exact_base15 ? 11390625ULL : (1ULL << lin_bits))))));
    u64 lin_stage_base = use_s3_37 ? ((u64)st3 * (8ULL << 22))
                       : (use_11stage_h20 ? ((u64)st11 * (8ULL << 20))
                       : (is_hyb_late ? (60236288ULL + (u64)(st8 - 1) * (8ULL << 20))
                       : (is_c33_late ? LIN33_S1_OFF
                       : (is_z6_late ? 30118144ULL
                       : ((use_exact_2stage && is_s1) ? 38614472ULL : 0ULL)))));
    u64 lin_mask = lin_size - 1ULL;
    u64 base_ex = (is_hyb_early || is_z6_early) ? 14ULL : ((use_exact_2stage && !is_s1) ? 13ULL : 15ULL);
    u64 cap_ex = base_ex - 1ULL;

    float lin6_acc = 0.0f;
    if (use_4x6_lin) {
        u64 b4 = (max_e < 14) ? 14ULL : 15ULL;
        u64 c4 = b4 - 1ULL;
        u64 lsz4 = (max_e < 14) ? 7529536ULL : 11390625ULL;
        u64 sbase4 = (max_e < 14) ? 0ULL : ((max_e == 14 && tsum >= 28672u) ? 75680644ULL : 30118144ULL);
        for (int pat = 0; pat < 4; pat++) {
            u64 off_lin = sbase4 + (u64)pat * lsz4;
            #pragma unroll
            for (int s = 0; s < 8; s++) {
                u64 k_ex = 0ULL;
                u64 p_ex = 1ULL;
                #pragma unroll
                for (int j = 0; j < 6; j++) {
                    u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE4X6[pat][j]]];
                    if (ej > c4) ej = c4;
                    k_ex += ej * p_ex;
                    p_ex *= b4;
                }
                lin6_acc += bf16_to_f32(__ldg(&lin6_w[off_lin + k_ex]));
            }
        }
    } else {
    for (int pat = 0; pat < 8; pat++) {
        u64 prime = C_PRIMES8[pat];
        u64 off_lin = lin_stage_base + (u64)pat * lin_size;
        #pragma unroll
        for (int s = 0; s < 8; s++) {
            if (use_16x6_47) {
                if (st43 < 0) {
                    if (use_s0_16x6_48) {
                        u64 k14 = 0ULL, p14 = 1ULL;
                        #pragma unroll
                        for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE16X6[pat][j]]]; if (ej > 13ULL) ej = 13ULL; k14 += ej * p14; p14 *= 14ULL; }
                        u64 pidx0 = 2ULL * ((u64)pat * 7529536ULL + k14);
                        lin6_acc += __uint_as_float((u32)__ldg(&lin6_w[pidx0]) | ((u32)__ldg(&lin6_w[pidx0 + 1ULL]) << 16));
                        u64 k14b = 0ULL, p14b = 1ULL;
                        #pragma unroll
                        for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE16X6[pat + 8][j]]]; if (ej > 13ULL) ej = 13ULL; k14b += ej * p14b; p14b *= 14ULL; }
                        u64 pidx0b = 2ULL * ((u64)(pat + 8) * 7529536ULL + k14b);
                        lin6_acc += __uint_as_float((u32)__ldg(&lin6_w[pidx0b]) | ((u32)__ldg(&lin6_w[pidx0b + 1ULL]) << 16));
                    } else {
                        u64 k14 = 0ULL, p14 = 1ULL;
                        #pragma unroll
                        for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]]; if (ej > 13ULL) ej = 13ULL; k14 += ej * p14; p14 *= 14ULL; }
                        lin6_acc += bf16_to_f32(__ldg(&lin6_w[(u64)pat * 7529536ULL + k14]));
                    }
                } else {
                    u64 s0_off47 = use_s0_16x6_48 ? 240945152ULL : 60236288ULL;
                    u64 k15 = 0ULL, p15 = 1ULL;
                    #pragma unroll
                    for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE16X6[pat][j]]]; if (ej > 14ULL) ej = 14ULL; k15 += ej * p15; p15 *= 15ULL; }
                    u64 pidx = s0_off47 + 2ULL * (((u64)st43 * 182250000ULL) + ((u64)pat * 11390625ULL) + k15);
                    u32 lo = (u32)__ldg(&lin6_w[pidx]);
                    u32 hi = (u32)__ldg(&lin6_w[pidx + 1ULL]);
                    lin6_acc += __uint_as_float(lo | (hi << 16));
                    u64 k15b = 0ULL, p15b = 1ULL;
                    #pragma unroll
                    for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE16X6[pat + 8][j]]]; if (ej > 14ULL) ej = 14ULL; k15b += ej * p15b; p15b *= 15ULL; }
                    u64 pidxb = s0_off47 + 2ULL * (((u64)st43 * 182250000ULL) + ((u64)(pat + 8) * 11390625ULL) + k15b);
                    u32 lob = (u32)__ldg(&lin6_w[pidxb]);
                    u32 hib = (u32)__ldg(&lin6_w[pidxb + 1ULL]);
                    lin6_acc += __uint_as_float(lob | (hib << 16));
                }
                continue;
            }
            if (use_6s_44) {
                if (st43 < 0) {
                    u64 k14 = 0ULL, p14 = 1ULL;
                    #pragma unroll
                    for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]]; if (ej > 13ULL) ej = 13ULL; k14 += ej * p14; p14 *= 14ULL; }
                    lin6_acc += bf16_to_f32(__ldg(&lin6_w[(u64)pat * 7529536ULL + k14]));
                } else {
                    u64 k15 = 0ULL, p15 = 1ULL;
                    #pragma unroll
                    for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]]; if (ej > 14ULL) ej = 14ULL; k15 += ej * p15; p15 *= 15ULL; }
                    u64 pidx = 60236288ULL + 2ULL * (((u64)st43 * 91125000ULL) + ((u64)pat * 11390625ULL) + k15);
                    u32 lo = (u32)__ldg(&lin6_w[pidx]);
                    u32 hi = (u32)__ldg(&lin6_w[pidx + 1ULL]);
                    lin6_acc += __uint_as_float(lo | (hi << 16));
                }
                continue;
            }
            if (use_6s_43) {
                u64 lidx43;
                if (st43 < 0) {
                    u64 k14 = 0ULL, p14 = 1ULL;
                    #pragma unroll
                    for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]]; if (ej > 13ULL) ej = 13ULL; k14 += ej * p14; p14 *= 14ULL; }
                    lidx43 = (u64)pat * 7529536ULL + k14;
                } else {
                    u64 k15 = 0ULL, p15 = 1ULL;
                    #pragma unroll
                    for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]]; if (ej > 14ULL) ej = 14ULL; k15 += ej * p15; p15 *= 15ULL; }
                    lidx43 = 60236288ULL + ((u64)st43 * 91125000ULL) + ((u64)pat * 11390625ULL) + k15;
                }
                lin6_acc += bf16_to_f32(__ldg(&lin6_w[lidx43]));
                continue;
            }
            if (use_7s_42) {
                u64 lidx42;
                if (st42 < 0) {
                    u64 k14 = 0ULL, p14 = 1ULL;
                    #pragma unroll
                    for (int j = 0; j < 6; j++) { u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]]; if (ej > 13ULL) ej = 13ULL; k14 += ej * p14; p14 *= 14ULL; }
                    lidx42 = (u64)pat * 7529536ULL + k14;
                } else {
                    u32 k32 = 0u;
                    #pragma unroll
                    for (int j = 0; j < 6; j++) k32 |= ((u32)cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]]) << (4 * j);
                    u32 h21 = ((k32 * 2654435761u) ^ (k32 >> 11)) & ((1u << 21) - 1u);
                    lidx42 = 60236288ULL + ((u64)st42 * (8ULL << 21)) + ((u64)pat << 21) + (u64)h21;
                }
                lin6_acc += bf16_to_f32(__ldg(&lin6_w[lidx42]));
                continue;
            }
            if (use_3s_41) {
                u8 es[6];
                #pragma unroll
                for (int j = 0; j < 6; j++) es[j] = cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]];
                lin6_acc += lin41_lookup_val(lin6_w, st41, pat, es, A41, B41);
                continue;
            }
            if (use_s3_38) {
                u8 es[6];
                #pragma unroll
                for (int j = 0; j < 6; j++) es[j] = cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]];
                lin6_acc += lin38_lookup_val(lin6_w, st3, pat, es);
                continue;
            }
            u64 lidx;
            if (use_var2_35 || use_var2_36) {
                u8 es[6];
                #pragma unroll
                for (int j = 0; j < 6; j++) {
                    u8 e = cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]];
                    es[j] = (e > 14u) ? 14u : e;
                }
                lidx = use_var2_36 ? lin36_lookup_idx(pat, max_e, es) : lin35_lookup_idx(pat, max_e, es);
            } else if (use_h20 || is_c33_early) {
                u32 k = 0u;
                #pragma unroll
                for (int j = 0; j < 6; j++) {
                    k |= ((u32)cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]]) << (4 * j);
                }
                u32 hm = ((k * 2654435761u) ^ (k >> 11)) & (is_c33_early ? 0x3FFFFFu : 0xFFFFFu);
                lidx = off_lin + (u64)hm;
            } else if (use_exact_base) {
                u64 k_ex = 0ULL;
                u64 p_ex = 1ULL;
                #pragma unroll
                for (int j = 0; j < 6; j++) {
                    u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]];
                    if (ej > cap_ex) ej = cap_ex;
                    k_ex += ej * p_ex;
                    p_ex *= base_ex;
                }
                lidx = off_lin + k_ex;
            } else {
                u64 k = 0ULL;
                #pragma unroll
                for (int j = 0; j < 6; j++) {
                    u64 ej = (u64)cells[C_D4_PERMS[s][C_TUPLE6[pat][j]]];
                    k |= ej << (4 * j);
                }
                u64 h = (k * prime) ^ (k >> 11);
                lidx = off_lin + (h & lin_mask);
            }
            lin6_acc += bf16_to_f32(__ldg(&lin6_w[lidx]));
        }
    }
    }

    float lin_r24_acc = 0.0f;
    if (lin_r24_w != nullptr && r24_bits > 0) {
        u64 r24_mask = (1ULL << r24_bits) - 1ULL;
        #pragma unroll
        for (int s = 0; s < 8; s++) {
            u32 r0 = (u32)cells[C_D4_PERMS[s][0]]
                   | ((u32)cells[C_D4_PERMS[s][1]] << 4)
                   | ((u32)cells[C_D4_PERMS[s][2]] << 8)
                   | ((u32)cells[C_D4_PERMS[s][3]] << 12);
            u32 r1 = (u32)cells[C_D4_PERMS[s][4]]
                   | ((u32)cells[C_D4_PERMS[s][5]] << 4)
                   | ((u32)cells[C_D4_PERMS[s][6]] << 8)
                   | ((u32)cells[C_D4_PERMS[s][7]] << 12);
            u64 k_r24 = (u64)r0 | ((u64)r1 << 16);
            u64 h_r24 = (k_r24 * PRIME_R24) ^ (k_r24 >> 13);
            lin_r24_acc += bf16_to_f32(__ldg(&lin_r24_w[h_r24 & r24_mask]));
        }
    }

    if (lin_bits == 49 && st43 >= 0) {
        lin6_acc += eval_rel8_49(cells, max_e, st43, lin6_w);
    }
    float phi_scale = (lin_bits == 28 || lin_bits == 29) ? 2.0e-5f : (use_phi_fp32 ? 1.0e-5f : 0.0f);
    float base_lin = ((use_h20 || use_exact_base || is_c33_early || use_var2_35 || use_var2_36 || use_s3_38 || use_3s_41 || use_7s_42 || use_6s_43 || use_6s_44 || use_16x6_47) ? lin6_acc : (lin6_acc * 0.125f))
                   + (phi_sum * phi_scale);
    if (lin_bits == 32) {
        base_lin = cal32_wtot_to_prob(base_lin, (float)tsum_c14);
    } else if (lin_bits == 33) {
        base_lin = cal33_wtot_to_prob(base_lin, (float)tsum_c14, is_c33_late);
    } else if (lin_bits == 35) {
        base_lin = cal35_wtot_to_prob(base_lin, (float)tsum_c14);
    } else if (lin_bits == 36) {
        base_lin = cal36_wtot_to_prob(base_lin, (float)tsum_c14);
    } else if (lin_bits == 37) {
        base_lin = fminf(0.999f, fmaxf(1e-5f, base_lin * 0.10f));
    } else if (lin_bits == 38) {
        base_lin = fminf(0.999f, fmaxf(1e-5f, (base_lin + 3.20f) * 0.10f));
    } else if (lin_bits == 39) {
        base_lin = (max_e < 14)
            ? fminf(0.49f, fmaxf(1e-5f, (base_lin + 3.20f) * 0.10f))
            : fminf(0.9999f, fmaxf(1e-5f, base_lin));
    } else if (lin_bits == 40) {
        base_lin = (max_e < 14)
            ? fminf(0.25f, fmaxf(1e-5f, (base_lin + 3.20f) * 0.05f))
            : fminf(0.999f, fmaxf(1e-5f, base_lin * 0.10f));
    } else if (lin_bits == 41) {
        float phi_m = bf16_to_f32(__ldg(&lin6_w[121243144ULL + 12ULL + (u64)st41]));
        float sc41  = bf16_to_f32(__ldg(&lin6_w[121243144ULL + (u64)(st41 * 4 + 2)]));
        float bi41  = bf16_to_f32(__ldg(&lin6_w[121243144ULL + (u64)(st41 * 4 + 3)]));
        float pmax  = (st41 == 0) ? 0.35f : ((st41 == 1) ? 0.999f : 0.9999f);
        base_lin = fminf(pmax, fmaxf(1e-5f, (base_lin + phi_sum * 1.0e-5f * phi_m) * sc41 + bi41));
    } else if (lin_bits == 42) {
        base_lin = (max_e < 14)
            ? fminf(0.25f, fmaxf(1e-5f, (base_lin + phi_sum * 1.0e-5f + 3.20f) * 0.05f))
            : fminf(0.9999f, fmaxf(1e-5f, base_lin * 0.33333334f));
    } else if (lin_bits == 43 || lin_bits == 44 || lin_bits == 45 || lin_bits == 46 || lin_bits == 47 || lin_bits == 49) {
        base_lin = (max_e < 14)
            ? fminf(0.25f, fmaxf(1e-5f, (base_lin + phi_sum * 1.0e-5f + 3.20f) * 0.05f))
            : fminf(0.9999f, fmaxf(1e-5f, base_lin));
    } else if (lin_bits == 48) {
        base_lin = fminf(0.9999f, fmaxf(1e-5f, base_lin));
    }
    float logit = base_lin + (lin_r24_acc * 0.125f) + head_b0;
    return (lin_bits >= 30 && lin_bits <= 49) ? prob_to_log_s(logit) : logsigmoid_clamped(logit);
}

__device__ __forceinline__ float eval_lin6_log_s(
    u64 b_eff,
    int lin_bits,
    int r24_bits,
    const u16 *__restrict__ lin6_w,
    const u16 *__restrict__ lin_r24_w,
    float head_b0,
    u64 *leaf_cache,
    u64 leaf_cache_mask
) {
    u64 cb_eff = canon_u64(b_eff);
    u64 lc_idx = 0ULL;
    u32 lc_tag = 0u;
    if (leaf_cache_mask != 0ULL) {
        u64 h = vht_mix64(cb_eff);
        lc_idx = h & leaf_cache_mask;
        lc_tag = (u32)(h >> 32);
        if (lc_tag == 0u) lc_tag = 1u;
        u64 slot = ld_u64_cg(&leaf_cache[lc_idx]);
        if ((u32)(slot >> 32) == lc_tag) {
            return __uint_as_float((u32)slot);
        }
    }
    float out_val = ((lin_bits == 44 || lin_bits == 45 || lin_bits == 46 || lin_bits == 47 || lin_bits == 49) && (lin_r24_w == nullptr || r24_bits == 0))
        ? eval_lin49_core(cb_eff, lin_bits, lin6_w, head_b0)
        : eval_lin6_legacy(cb_eff, lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0);
    if (leaf_cache_mask != 0ULL) {
        st_u64_cg(&leaf_cache[lc_idx], ((u64)lc_tag << 32) | (u64)__float_as_uint(out_val));
    }
    return out_val;
}

__device__ __forceinline__ bool giant_chain_clean_u64(u64 b, u32 rank) {
    if (rank == 0u) return true;
    static const u8 EDGES[8][4] = {
        {0, 1, 2, 3}, {0, 4, 8, 12},
        {3, 2, 1, 0}, {3, 7, 11, 15},
        {12, 13, 14, 15}, {12, 8, 4, 0},
        {15, 14, 13, 12}, {15, 11, 7, 3}
    };
    u32 k = (rank < 4u) ? rank : 4u;
    #pragma unroll
    for (int li = 0; li < 8; li++) {
        bool ok = true;
        #pragma unroll
        for (u32 j = 0; j < 4u; j++) {
            if (j < k) {
                u32 e = (u32)((b >> (4 * EDGES[li][j])) & 0xFu);
                if (e != (15u - j)) { ok = false; break; }
            }
        }
        if (ok) return true;
    }
    return false;
}

__device__ __forceinline__ float post32k_wall_penalty_u64(u64 b, u32 rank) {
    if (rank == 0u) return 0.0f;
    if (giant_chain_clean_u64(b, rank)) return 0.0f;
    if (rank == 1u) return 0.18f;                                      // 32k left corner during 32K->48K build
    if (rank >= 4u && giant_chain_clean_u64(b, 3u)) return 0.06f;      // 32k-16k-8k clean on Row 0 (preserves #1 J-Hook Cave!)
    if (giant_chain_clean_u64(b, 2u)) return 0.22f;                    // 8k detached from 32k-16k (-21.8pp L3 collapse!)
    if (giant_chain_clean_u64(b, 1u)) return 0.35f;                    // 32k in corner, 16k detached (G059/G065)
    return 0.65f;                                                      // 32k left corner! (G049/G050/G051/G010)
}

__device__ __forceinline__ bool has_orth_adj_u64(u64 b, u32 e1, u32 e2) {
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if (((u32)((b >> (4 * i)) & 0xFu)) == e1) {
            int r = i >> 2, c = i & 3;
            if ((c < 3 && ((u32)((b >> (4 * (i + 1))) & 0xFu)) == e2)
                || (c > 0 && ((u32)((b >> (4 * (i - 1))) & 0xFu)) == e2)
                || (r < 3 && ((u32)((b >> (4 * (i + 4))) & 0xFu)) == e2)
                || (r > 0 && ((u32)((b >> (4 * (i - 4))) & 0xFu)) == e2)) {
                return true;
            }
        }
    }
    return false;
}

__device__ __forceinline__ u32 giant_chain_tier_u64(u64 b, u32 rank) {
    if (giant_chain_clean_u64(b, rank)) return 3u;
    if (rank >= 4u && giant_chain_clean_u64(b, 3u) && has_orth_adj_u64(b, 13u, 12u)) return 2u; // True F-E-D edge + orth-adj L-shape 4K (J-Hook Cave!); detached 4K drops to tier 1!
    if (rank >= 3u && giant_chain_clean_u64(b, 2u)) return 1u; // F-E edge, 8K or 4K detached
    if (rank == 2u && giant_chain_clean_u64(b, 1u)) return 1u; // 32K in corner, 16K detached
    return 0u; // Truly shattered 32K off corner (G020/G066/G074/G114 0% cliff!)
}

__device__ __forceinline__ float eval_carry_win_u64(
    u64 b,
    u32 root_rank,
    int lin_bits,
    int r24_bits,
    const u16 *__restrict__ lin6_w,
    const u16 *__restrict__ lin_r24_w,
    float head_b0,
    u64 *leaf_cache,
    u64 leaf_cache_mask
) {
    u32 new_rank = gauge_rank_u64(b);
    u32 tier = giant_chain_tier_u64(b, new_rank);
    u64 b_eff = apply_ghi_u64(b);
    float pl = eval_lin6_log_s(b_eff, lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
    float p_carry = __expf(fminf(0.0f, fmaxf(-20.0f, pl)));
    if (root_rank == 0u) {
        // Making 32,768: NEVER sacrifice P(32768), while gently preferring corner-locked 32768!
        return __logf((tier >= 3u ? 0.990f : 0.988f) + 0.009f * p_carry);
    }
    if (root_rank == 1u) {
        // Making 16,384 next to 32,768: strongly prefer clean F-E corner lock, penalize center-board 32K (G020/G066/G074/G114)!
        if (tier >= 3u) return __logf(0.970f + 0.028f * p_carry);
        if (tier >= 1u) return __logf(0.850f + 0.100f * p_carry);
        return __logf(0.550f + 0.250f * p_carry);
    }
    // Empirically calibrated Rank >= 2 Carry Gate (256-game VRS1 law: straight 4K/8K = 81.2% survival,
    // L-shape 4K birth = 0/5 [0%], detached 8K/4K = 0/13 [0%], p = 3.5e-8!):
    if (tier >= 3u) return __logf(0.965f + 0.033f * p_carry);
    if (tier == 2u) return __logf(0.680f + 0.100f * p_carry);
    if (tier == 1u) return __logf(0.550f + 0.120f * p_carry);
    return __logf(0.200f + 0.250f * p_carry);
}

__device__ __forceinline__ void lse_accum(float &max_l, float &exp_sum, float p, float lv) {
    if (lv <= -29.999f) return;
    if (exp_sum == 0.0f) {
        max_l = lv;
        exp_sum = p;
    } else if (lv > max_l) {
        exp_sum = exp_sum * __expf(max_l - lv) + p;
        max_l = lv;
    } else {
        float diff = lv - max_l;
        if (diff > -30.0f) exp_sum += p * __expf(diff);
    }
}

// Compact 32-byte ChanceFrame (down from 64B: cuts st[4] local stack spill in half & removes duplicate lse_accum!)
// flags bit layout:
//   bits  0..1 : pass (1=tile-2 0.9, 2=tile-4 0.1)
//   bit   2    : phase (0=pick spawn, 1=eval 4 moves)
//   bits  3..5 : dir (0..4)
//   bit   6    : any_legal
//   bit   7    : exact (1 iff no child received parent-tightened p_alpha)
//   bits  8..11: cur_cell (0..15)
//   bits 12..19: ord[0..3] (2 bits each; default 0,1,2,3 = 0xE4)
struct ChanceFrame {
    u64 a;          // 8B: afterstate at this chance node
    float prob;     // 4B: cumulative probability reaching this chance node
    float acc_p;    // 4B: exact survival expectation sum(w_p * exp(v)) (used for both exact return & Star1 UB!)
    float alpha_p;  // 4B: parent MAX node's exact lower bound (P in [0,1]) for Star1 cutoff
    float best_q;   // 4B: best move log_s for current spawned board
    u16 emp_orig;   // 2B: original empty cells
    u16 emp_mask;   // 2B: remaining empty cells in current pass
    u32 flags;      // 4B: packed state + 4-move order
};

__device__ __forceinline__ u32 cf_pass(u32 fl) { return fl & 3u; }
__device__ __forceinline__ u32 cf_phase(u32 fl) { return (fl >> 2) & 1u; }
__device__ __forceinline__ u32 cf_dir(u32 fl) { return (fl >> 3) & 7u; }
__device__ __forceinline__ u32 cf_any(u32 fl) { return (fl >> 6) & 1u; }
__device__ __forceinline__ u32 cf_exact(u32 fl) { return (fl >> 7) & 1u; }
__device__ __forceinline__ u32 cf_cell(u32 fl) { return (fl >> 8) & 15u; }
__device__ __forceinline__ u32 cf_ord(u32 fl, u32 idx) { return (fl >> (12u + 2u * idx)) & 3u; }
__device__ __forceinline__ u32 cf_init_flags() { return 1u | (1u << 7) | (0xE4u << 12); }

__device__ __forceinline__ u64 interior_tt_hash(u64 a, u32 root_rank, int rem_depth) {
    u64 cb = canon_u64(a);
    u64 salt = (rem_depth == 1) ? 0x517CC1B727220A95ULL : 0xD6E8FEB86659FD93ULL;
    return vht_mix64(cb ^ salt ^ ((u64)(root_rank + 1u) * 0x9E3779B97F4A7C15ULL));
}

__device__ __forceinline__ bool interior_tt_probe(
    u64 a, u32 root_rank, int rem_depth, u64 *leaf_cache, u64 leaf_cache_mask, float &out_val
) {
    if (leaf_cache_mask == 0ULL) return false;
    u64 h = interior_tt_hash(a, root_rank, rem_depth);
    u32 tag = (u32)(h >> 32);
    if (tag == 0u) tag = 1u;
    u64 slot = ld_u64_cg(&leaf_cache[h & leaf_cache_mask]);
    if ((u32)(slot >> 32) == tag) {
        out_val = __uint_as_float((u32)slot);
        return true;
    }
    return false;
}

__device__ __forceinline__ void interior_tt_store(
    u64 a, u32 root_rank, int rem_depth, float val, u64 *leaf_cache, u64 leaf_cache_mask
) {
    if (leaf_cache_mask == 0ULL) return;
    u64 h = interior_tt_hash(a, root_rank, rem_depth);
    u32 tag = (u32)(h >> 32);
    if (tag == 0u) tag = 1u;
    st_u64_cg(&leaf_cache[h & leaf_cache_mask], ((u64)tag << 32) | (u64)__float_as_uint(val));
}

__device__ __noinline__ float eval_chance_subtree(
    u64 a0,
    u32 root_rank,
    int max_depth,
    float prob0,
    float min_prob,
    float alpha_p0,
    int lin_bits,
    int r24_bits,
    const u16 *__restrict__ lin6_w,
    const u16 *__restrict__ lin_r24_w,
    float head_b0,
    const u32 *__restrict__ vht_slots,
    u64 vht_mask,
    const u32 *__restrict__ vht_post_slots,
    u64 vht_post_mask,
    const Gdr1GpuMeta *__restrict__ gdr_pre,
    const Gdr1GpuMeta *__restrict__ gdr_pre2,
    const Gdr1GpuMeta *__restrict__ gdr_post,
    u64 vht_min_sum,
    u64 *leaf_cache,
    u64 leaf_cache_mask,
    const u16 *__restrict__ tl,
    const u16 *__restrict__ tr,
    unsigned long long &leaf_cnt
) {
    u16 em0 = 0u;
    int ne0 = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if (((a0 >> (4 * i)) & 0xFu) == 0u) { em0 |= (u16)(1u << i); ne0++; }
    }
    if (ne0 == 0) return -30.0f;
    // Exact 56-bit lock-free interior TT probe for sp=0 (rem_depth=1 always exact; rem_depth=2 exact iff no 4-spawn truncates!)
    {
        int rd0 = (max_depth <= 1) ? 1 : ((max_depth == 2 && (prob0 * (0.1f / (float)ne0) >= min_prob)) ? 2 : 0);
        float tt_v = 0.0f;
        if (rd0 > 0 && interior_tt_probe(a0, root_rank, rd0, leaf_cache, leaf_cache_mask, tt_v)) {
            return tt_v;
        }
    }

    ChanceFrame st[4];
    int sp = 0;
    st[0].a = a0;
    st[0].prob = prob0;
    st[0].acc_p = 0.0f;
    st[0].alpha_p = alpha_p0;
    st[0].best_q = -30.0f;
    st[0].emp_orig = em0;
    st[0].emp_mask = em0;
    st[0].flags = cf_init_flags();

    float ret_val = -30.0f;
    bool has_ret = false;

    while (sp >= 0) {
        ChanceFrame &f = st[sp];
        if (has_ret) {
            if (ret_val > f.best_q) f.best_q = ret_val;
            has_ret = false;
        }

        u32 fl = f.flags;
        float inv_ne = __frcp_rn((float)__popc((u32)f.emp_orig));
        if (cf_phase(fl) == 0u) {
            if (f.emp_mask == 0u) {
                if (cf_pass(fl) == 1u) {
                    // Heavy-Spawn-First Star1: finished all 2-spawns (90% mass); now run 4-spawns (10% mass)
                    f.flags = (fl & ~3u) | 2u;
                    f.emp_mask = f.emp_orig;
                    continue;
                }
                ret_val = (f.acc_p > 0.0f)
                    ? fminf(0.0f, fmaxf(-30.0f, __logf(f.acc_p)))
                    : -30.0f;
                // Store 100% exact non-Star1-cutoff chance value into 56-bit lock-free interior TT!
                if (sp + 1 >= max_depth || sp >= 3) {
                    interior_tt_store(f.a, root_rank, 1, ret_val, leaf_cache, leaf_cache_mask);
                } else if (cf_exact(fl) && sp + 2 == max_depth && (f.prob * inv_ne * 0.1f >= min_prob)) {
                    interior_tt_store(f.a, root_rank, 2, ret_val, leaf_cache, leaf_cache_mask);
                }
                has_ret = true;
                sp--;
                continue;
            }
            u32 c = (u32)(__ffs((int)f.emp_mask) - 1);
            f.emp_mask &= (u16)(f.emp_mask - 1u);
            u32 cur_pass = cf_pass(fl);
            u64 cur_b = f.a | (((cur_pass == 1u) ? 1ULL : 2ULL) << (4u * c));
            fl = (fl & 0x00000083u) | (1u << 2) | (c << 8) | (0xE4u << 12); // phase=1, dir=0, any=0, cell=c, ord=0,1,2,3
            f.best_q = -30.0f;

            // Unified immediate CarryWin / Dual-VHT2 hit check on spawned board cur_b
            if (gauge_rank_u64(cur_b) > root_rank) {
                leaf_cnt++;
                f.best_q = eval_carry_win_u64(cur_b, root_rank, lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
                fl |= (1u << 6) | (4u << 3); // any_legal=1, dir=4
            } else if (root_rank <= 1u || ((vht_min_sum >> 63) != 0ULL)) {
                u64 b_eff = apply_ghi_u64(cur_b);
                float vht_l = -30.0f;
                if ((gdr_pre != nullptr && gdr1_probe_log_s_u64(*gdr_pre, b_eff, vht_l))
                    || (gdr_pre2 != nullptr && gdr1_probe_log_s_u64(*gdr_pre2, b_eff, vht_l))
                    || vht2_probe_u64(vht_slots, vht_mask, vht_min_sum & 0x7FFFFFFFFFFFFFFFULL, b_eff, vht_l)) {
                    if (root_rank >= 1u) vht_l -= post32k_wall_penalty_u64(cur_b, gauge_rank_u64(cur_b));
                    f.best_q = vht_l;
                    fl |= (1u << 6) | (4u << 3);
                }
            } else if (gdr_post != nullptr || vht_post_mask != 0ULL) {
                u64 b_eff = apply_ghi_u64(cur_b);
                float vht_l = -30.0f;
                if ((gdr_post != nullptr && gdr1_probe_log_s_u64(*gdr_post, b_eff, vht_l))
                    || (vht_post_mask != 0ULL && vht2_probe_u64(vht_post_slots, vht_post_mask, vht_min_sum & 0x7FFFFFFFFFFFFFFFULL, b_eff, vht_l))) {
                    vht_l -= post32k_wall_penalty_u64(cur_b, gauge_rank_u64(cur_b));
                    f.best_q = vht_l;
                    fl |= (1u << 6) | (4u << 3);
                }
            }

            // Interior-Node 1-Ply Move Ordering for 4.5/5.5/6.5-ply exact Star1 pruning:
            if (cf_dir(fl) == 0u && sp + 1 < max_depth && sp < 3) {
                float cp_ord = f.prob * inv_ne * ((cur_pass == 1u) ? 0.9f : 0.1f);
                if (cp_ord >= min_prob) {
                    u64 nb_ord[4];
                    bool mk_ord[4];
                    bool leg_ord[4];
                    int nleg_ord = 0;
                    #pragma unroll
                    for (int md = 0; md < 4; md++) {
                        bool mk_o = false;
                        u64 nb_o = move_u64_fast(cur_b, md, tl, tr, mk_o);
                        nb_ord[md] = nb_o;
                        mk_ord[md] = mk_o;
                        leg_ord[md] = (nb_o != cur_b);
                        if (leg_ord[md]) nleg_ord++;
                    }
                    if (nleg_ord >= 2) {
                        float est[4];
                        #pragma unroll
                        for (int md = 0; md < 4; md++) {
                            if (!leg_ord[md]) {
                                est[md] = -1e30f;
                            } else if (mk_ord[md]) {
                                est[md] = 10.0f;
                            } else if (gauge_rank_u64(nb_ord[md]) > root_rank) {
                                est[md] = 5.0f;
                            } else {
                                float ev_o = eval_lin6_log_s(apply_ghi_u64(nb_ord[md]), lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
                                if (root_rank >= 1u) ev_o -= post32k_wall_penalty_u64(nb_ord[md], gauge_rank_u64(nb_ord[md]));
                                est[md] = ev_o;
                            }
                        }
                        u8 ord_tmp[4] = {0, 1, 2, 3};
                        for (int oi = 1; oi < 4; oi++) {
                            u8 key = ord_tmp[oi];
                            float kv = est[key];
                            int oj = oi - 1;
                            while (oj >= 0 && est[ord_tmp[oj]] < kv) { ord_tmp[oj + 1] = ord_tmp[oj]; oj--; }
                            ord_tmp[oj + 1] = key;
                        }
                        u32 opack = (u32)ord_tmp[0] | ((u32)ord_tmp[1] << 2) | ((u32)ord_tmp[2] << 4) | ((u32)ord_tmp[3] << 6);
                        fl = (fl & ~(0xFFu << 12)) | (opack << 12);
                    }
                }
            }
            f.flags = fl;
        }

        u32 cur_pass = cf_pass(fl);
        u64 cur_b = f.a | (((cur_pass == 1u) ? 1ULL : 2ULL) << (4u * cf_cell(fl)));
        bool pushed = false;
        u32 dir_i = cf_dir(fl);
        while (dir_i < 4u) {
            int d = (int)cf_ord(fl, dir_i++);
            bool made_65k = false;
            u64 nb = move_u64_fast(cur_b, d, tl, tr, made_65k);
            if (nb == cur_b) continue;
            fl |= (1u << 6); // any_legal = 1

            if (made_65k) {
                if (-0.0005f > f.best_q) f.best_q = -0.0005f;
                continue;
            }
            if (gauge_rank_u64(nb) > root_rank) {
                leaf_cnt++;
                float cv = eval_carry_win_u64(nb, root_rank, lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
                if (cv > f.best_q) f.best_q = cv;
                continue;
            }

            float child_prob = f.prob * inv_ne * ((cur_pass == 1u) ? 0.9f : 0.1f);
            if (sp + 1 >= max_depth || child_prob < min_prob || sp >= 3) {
                leaf_cnt++;
                float lv = eval_lin6_log_s(apply_ghi_u64(nb), lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
                if (root_rank >= 1u) lv -= post32k_wall_penalty_u64(nb, gauge_rank_u64(nb));
                if (lv > f.best_q) f.best_q = lv;
            } else {
                u16 em = 0u;
                int ne = 0;
                #pragma unroll
                for (int i = 0; i < 16; i++) {
                    if (((nb >> (4 * i)) & 0xFu) == 0u) { em |= (u16)(1u << i); ne++; }
                }
                if (ne == 0) {
                    continue;
                }
                // Exact 56-bit lock-free interior TT probe before pushing child frame sp+1!
                {
                    int nsp = sp + 1;
                    int nrd = (nsp + 1 >= max_depth || nsp >= 3)
                        ? 1
                        : ((nsp + 2 == max_depth && (child_prob * (0.1f / (float)ne) >= min_prob)) ? 2 : 0);
                    float tt_v = 0.0f;
                    if (nrd > 0 && interior_tt_probe(nb, root_rank, nrd, leaf_cache, leaf_cache_mask, tt_v)) {
                        if (tt_v > f.best_q) f.best_q = tt_v;
                        continue;
                    }
                }
                float child_alpha = (f.best_q > -29.0f) ? __expf(f.best_q) : 0.0f;
                if (f.alpha_p > 0.0f) {
                    float w_cur = inv_ne * ((cur_pass == 1u) ? 0.9f : 0.1f);
                    float rem_after = ((cur_pass == 1u) ? 0.1f : 0.0f)
                        + ((cur_pass == 1u) ? 0.9f : 0.1f) * (float)__popc((u32)f.emp_mask) * inv_ne;
                    float p_alpha = (f.alpha_p - f.acc_p - rem_after - 2e-5f) / w_cur;
                    if (p_alpha > child_alpha) {
                        child_alpha = fminf(1.0f, p_alpha);
                        fl &= ~(1u << 7); // exact = 0
                    }
                }
                f.flags = (fl & ~(7u << 3)) | (dir_i << 3);
                sp++;
                st[sp].a = nb;
                st[sp].prob = child_prob;
                st[sp].acc_p = 0.0f;
                st[sp].alpha_p = child_alpha;
                st[sp].best_q = -30.0f;
                st[sp].emp_orig = em;
                st[sp].emp_mask = em;
                st[sp].flags = cf_init_flags();
                pushed = true;
                break;
            }
        }
        if (pushed) continue;

        float v = cf_any(fl) ? f.best_q : -30.0f;
        float w_p = inv_ne * ((cur_pass == 1u) ? 0.9f : 0.1f);
        if (v > -29.999f) f.acc_p += w_p * __expf(v);
        // Exact Probability-Space Heavy-Spawn-First Star1 Cutoff: every leaf P in [0,1], so final P <= acc_p + rem_after!
        if (f.alpha_p > 0.0f) {
            float rem_after = ((cur_pass == 1u) ? 0.1f : 0.0f)
                + ((cur_pass == 1u) ? 0.9f : 0.1f) * (float)__popc((u32)f.emp_mask) * inv_ne;
            float ub_p = f.acc_p + rem_after;
            if (ub_p < f.alpha_p - 1e-5f) {
                ret_val = __logf(fmaxf(1e-13f, ub_p));
                has_ret = true;
                sp--;
                continue;
            }
        }
        f.flags = (fl & ~((7u << 3) | (1u << 2))); // phase=0, dir=0
    }
    return ret_val;
}

extern "C" __global__ void sngp_cprob_search(
    const SearchTask *__restrict__ tasks,
    int n_tasks,
    int lin_bits,
    int r24_bits,
    const u16 *__restrict__ lin6_w,
    const u16 *__restrict__ lin_r24_w,
    const u16 *__restrict__ out_head_b,
    const u32 *__restrict__ vht_slots,
    u64 vht_mask,
    const u32 *__restrict__ vht_post_slots,
    u64 vht_post_mask,
    const Gdr1GpuMeta *__restrict__ gdr_pre,
    const Gdr1GpuMeta *__restrict__ gdr_pre2,
    const Gdr1GpuMeta *__restrict__ gdr_post,
    u64 vht_min_sum,
    u64 *leaf_cache,
    u64 leaf_cache_mask,
    const u16 *__restrict__ tl,
    const u16 *__restrict__ tr,
    float *__restrict__ out_l,
    unsigned long long *__restrict__ out_evals
) {
    int tid = blockIdx.x * blockDim.x + threadIdx.x;
    if (tid >= n_tasks) return;

    SearchTask tk = tasks[tid];
    float head_b0 = bf16_to_f32(__ldg(&out_head_b[0]));
    unsigned long long lc = 0ULL;

    // 1. Check immediate CarryWin or VHT2 hit on depth-1 spawned board
    if (gauge_rank_u64(tk.board) > tk.root_rank) {
        lc++;
        out_l[tid] = eval_carry_win_u64(tk.board, tk.root_rank, lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
        atomicAdd(out_evals, lc);
        return;
    }
    float vht_l = -30.0f;
    u64 tk_eff = apply_ghi_u64(tk.board);
    if ((tk.root_rank <= 1u || ((vht_min_sum >> 63) != 0ULL))
        && ((gdr_pre != nullptr && gdr1_probe_log_s_u64(*gdr_pre, tk_eff, vht_l))
            || (gdr_pre2 != nullptr && gdr1_probe_log_s_u64(*gdr_pre2, tk_eff, vht_l))
            || vht2_probe_u64(vht_slots, vht_mask, vht_min_sum & 0x7FFFFFFFFFFFFFFFULL, tk_eff, vht_l))) {
        if (tk.root_rank >= 1u) vht_l -= post32k_wall_penalty_u64(tk.board, gauge_rank_u64(tk.board));
        out_l[tid] = vht_l;
        return;
    } else if (tk.root_rank >= 2u && (gdr_post != nullptr || vht_post_mask != 0ULL)
        && ((gdr_post != nullptr && gdr1_probe_log_s_u64(*gdr_post, tk_eff, vht_l))
            || (vht_post_mask != 0ULL && vht2_probe_u64(vht_post_slots, vht_post_mask, vht_min_sum & 0x7FFFFFFFFFFFFFFFULL, tk_eff, vht_l)))) {
        vht_l -= post32k_wall_penalty_u64(tk.board, gauge_rank_u64(tk.board));
        out_l[tid] = vht_l;
        return;
    }

    // 2. Maximize over 4 legal moves on tk.board with 1-ply move ordering for exact Star1 pruning!
    // Per-depth cprob threshold: at max_depth >= 2 (4.5/5.5-ply), NEVER amputate 3.5-ply on 4-spawns!
    float entry_min_prob = (tk.max_depth >= 2u) ? fminf(tk.min_prob, 0.002f) : tk.min_prob;
    int ord[4] = {0, 1, 2, 3};
    u64 nbs[4];
    bool leg[4];
    bool m65[4];
    float est[4];
    int nleg = 0;
    for (int d = 0; d < 4; d++) {
        bool mk = false;
        u64 nb = move_u64_fast(tk.board, d, tl, tr, mk);
        nbs[d] = nb;
        m65[d] = mk;
        leg[d] = (nb != tk.board);
        est[d] = -1e30f;
        if (leg[d]) nleg++;
    }
    if (nleg >= 2 && tk.max_depth >= 2u && tk.init_prob >= entry_min_prob) {
        for (int d = 0; d < 4; d++) {
            if (!leg[d]) continue;
            if (m65[d]) {
                est[d] = 10.0f;
            } else if (gauge_rank_u64(nbs[d]) > tk.root_rank) {
                est[d] = 5.0f;
            } else {
                float ev = eval_lin6_log_s(apply_ghi_u64(nbs[d]), lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
                if (tk.root_rank >= 1u) ev -= post32k_wall_penalty_u64(nbs[d], gauge_rank_u64(nbs[d]));
                est[d] = ev;
            }
        }
        // Insertion sort 4 elements descending by est[] so strongest move sets tight Star1 alpha_p first!
        for (int i = 1; i < 4; i++) {
            int key = ord[i];
            float kv = est[key];
            int j = i - 1;
            while (j >= 0 && est[ord[j]] < kv) { ord[j + 1] = ord[j]; j--; }
            ord[j + 1] = key;
        }
    }
    float best_q = -30.0f;
    bool any_legal = (nleg > 0);
    for (int oi = 0; oi < 4; oi++) {
        int d = ord[oi];
        if (!leg[d]) continue;
        u64 nb = nbs[d];
        bool made_65k = m65[d];

        float qv;
        if (made_65k) {
            qv = -0.0005f;
        } else if (gauge_rank_u64(nb) > tk.root_rank) {
            lc++;
            qv = eval_carry_win_u64(nb, tk.root_rank, lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
        } else if (tk.max_depth == 0u || tk.init_prob < entry_min_prob) {
            lc++;
            qv = eval_lin6_log_s(apply_ghi_u64(nb), lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
            if (tk.root_rank >= 1u) qv -= post32k_wall_penalty_u64(nb, gauge_rank_u64(nb));
        } else {
            float alpha_p0 = (best_q > -29.0f) ? __expf(best_q) : 0.0f;
            qv = eval_chance_subtree(
                nb, tk.root_rank, (int)tk.max_depth, tk.init_prob, tk.min_prob, alpha_p0,
                lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0,
                vht_slots, vht_mask, vht_post_slots, vht_post_mask, gdr_pre, gdr_pre2, gdr_post, vht_min_sum, leaf_cache, leaf_cache_mask, tl, tr, lc
            );
        }
        if (qv > best_q) best_q = qv;
    }

    out_l[tid] = any_legal ? best_q : -30.0f;
    if (lc) atomicAdd(out_evals, lc);
}

extern "C" __global__ void sngp_eval_lin6_only(
    const u64 *__restrict__ boards,
    int B,
    int lin_bits,
    int r24_bits,
    const u16 *__restrict__ lin6_w,
    const u16 *__restrict__ lin_r24_w,
    const u16 *__restrict__ out_head_b,
    float *__restrict__ out_l
) {
    int bi = blockIdx.x * blockDim.x + threadIdx.x;
    if (bi >= B) return;
    float head_b0 = bf16_to_f32(__ldg(&out_head_b[0]));
    out_l[bi] = eval_lin6_log_s(boards[bi], lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, nullptr, 0ULL);
}

__device__ __forceinline__ u64 sym_u64(u64 x, int s) {
    if (s & 4) x = transpose_u64(x);
    if (s & 2) x = flip_v_u64(x);
    if (s & 1) x = flip_h_u64(x);
    return x;
}

// Evaluate up to 4 boards concurrently in one 32-lane warp (8 lanes per board, lane%8 = D4 symmetry).
// ALL 32 lanes MUST execute this function uniformly (no divergent early returns inside).
__device__ __forceinline__ float eval_4boards_warp_sub8(
    u64 b_eff_lane,
    bool do_eval_lane,
    int lin_bits,
    const u16 *__restrict__ lin6_w,
    float head_b0,
    u64 *leaf_cache,
    u64 leaf_cache_mask
) {
    int my_s = (int)(threadIdx.x & 7);
    u64 cb_eff = do_eval_lane ? canon_u64(b_eff_lane) : 0ULL;

    u64 lc_idx = 0ULL;
    u32 lc_tag = 0u;
    bool lc_hit = false;
    float lc_val = 0.0f;
    if (do_eval_lane && leaf_cache_mask != 0ULL && my_s == 0) {
        u64 h = vht_mix64(cb_eff);
        lc_idx = h & leaf_cache_mask;
        lc_tag = (u32)(h >> 32);
        if (lc_tag == 0u) lc_tag = 1u;
        u64 slot = ld_u64_cg(&leaf_cache[lc_idx]);
        if ((u32)(slot >> 32) == lc_tag) {
            lc_hit = true;
            lc_val = __uint_as_float((u32)slot);
        }
    }
    int leader = (int)(threadIdx.x & ~7u);
    lc_hit = (__shfl_sync(0xFFFFFFFFu, lc_hit ? 1 : 0, leader) != 0);
    lc_val = __shfl_sync(0xFFFFFFFFu, lc_val, leader);

    float my_acc = 0.0f;
    int max_e = 0;
    int empty_cnt = 0;
    u32 tsum = 0u;
    float phi_sum = 0.0f;
    u64 b14 = 0ULL;
    bool compute = (do_eval_lane && !lc_hit);
    if (compute) {
        u64 is15 = cb_eff & (cb_eff >> 1) & (cb_eff >> 2) & (cb_eff >> 3) & 0x1111111111111111ULL;
        b14 = cb_eff ^ is15;
        #pragma unroll
        for (int i = 0; i < 16; i++) {
            u32 e = (u32)((cb_eff >> (4 * i)) & 0xFu);
            if (e == 0u) {
                empty_cnt++;
            } else {
                tsum += (1u << e);
                u32 ep = (e > 14u) ? 14u : e;
                if (ep >= 2u) phi_sum += (float)((int)(ep - 1u) * (int)(1u << ep));
                if ((int)e > max_e) max_e = (int)e;
            }
        }
        u64 bs = sym_u64(b14, my_s);
        if (max_e < 14) {
            #define HORNER14_W(sv) \
                (((((((u32)(((sv) >> c5) & 0xFu) * 14u + (u32)(((sv) >> c4) & 0xFu)) * 14u \
                    + (u32)(((sv) >> c3) & 0xFu)) * 14u + (u32)(((sv) >> c2) & 0xFu)) * 14u \
                    + (u32)(((sv) >> c1) & 0xFu)) * 14u + (u32)(((sv) >> c0) & 0xFu)))
            for (int pat = 0; pat < 8; pat++) {
                u64 pbase = (u64)pat * 7529536ULL;
                int c0 = 4 * (int)C_TUPLE6[pat][0];
                int c1 = 4 * (int)C_TUPLE6[pat][1];
                int c2 = 4 * (int)C_TUPLE6[pat][2];
                int c3 = 4 * (int)C_TUPLE6[pat][3];
                int c4 = 4 * (int)C_TUPLE6[pat][4];
                int c5 = 4 * (int)C_TUPLE6[pat][5];
                my_acc += bf16_to_f32(__ldg(&lin6_w[pbase + (u64)HORNER14_W(bs)]));
            }
            #undef HORNER14_W
        } else {
            int st43 = (lin_bits == 44)
                ? ((max_e > 14) ? 0 : (((u32)tsum >= 24576u) + ((u32)tsum >= 28672u) + ((u32)tsum >= 30720u) + ((u32)tsum >= 31744u)))
                : ((lin_bits == 45)
                ? ((max_e > 14) ? 0 : ((empty_cnt <= 3 ? 3 : 0) + (((u32)tsum >= 28672u) + ((u32)tsum >= 30720u))))
                : ((max_e > 14)
                ? 9
                : ((empty_cnt <= 3 ? 5 : 0)
                    + (((u32)tsum >= 24576u) + ((u32)tsum >= 28672u) + ((u32)tsum >= 30720u) + ((u32)tsum >= 31744u)))));
            const float *__restrict__ lin6_f32 = (const float *)(lin6_w + 60236288ULL);
            int npats = (lin_bits == 44 || lin_bits == 45 || lin_bits == 46) ? 8 : 16;
            u64 st_base = (u64)st43 * ((u64)npats * 11390625ULL);
            #define HORNER15_W(sv) \
                (((((((u32)(((sv) >> c5) & 0xFu) * 15u + (u32)(((sv) >> c4) & 0xFu)) * 15u \
                    + (u32)(((sv) >> c3) & 0xFu)) * 15u + (u32)(((sv) >> c2) & 0xFu)) * 15u \
                    + (u32)(((sv) >> c1) & 0xFu)) * 15u + (u32)(((sv) >> c0) & 0xFu)))
            for (int pat = 0; pat < npats; pat++) {
                u64 pbase = st_base + (u64)pat * 11390625ULL;
                int c0 = 4 * (int)C_TUPLE16X6[pat][0];
                int c1 = 4 * (int)C_TUPLE16X6[pat][1];
                int c2 = 4 * (int)C_TUPLE16X6[pat][2];
                int c3 = 4 * (int)C_TUPLE16X6[pat][3];
                int c4 = 4 * (int)C_TUPLE16X6[pat][4];
                int c5 = 4 * (int)C_TUPLE16X6[pat][5];
                my_acc += __ldg(&lin6_f32[pbase + (u64)HORNER15_W(bs)]);
            }
            #undef HORNER15_W
            if (lin_bits == 49) {
                u32 mx = (max_e < 6) ? 6u : ((max_e > 14) ? 14u : (u32)max_e);
                u32 ref0 = mx;
                u32 ref3 = (mx > 3u) ? (mx - 3u) : 6u;
                if (ref3 < 6u) ref3 = 6u;
                u64 bq0 = 0ULL, bq3 = 0ULL;
                #pragma unroll
                for (int i = 0; i < 16; i++) {
                    u32 e = (u32)((b14 >> (4 * i)) & 0xFu);
                    u32 r0 = (e == 0u) ? 0u : ((e >= ref0) ? 7u : ((ref0 - e >= 6u) ? 1u : (7u - (ref0 - e))));
                    u32 r3 = (e == 0u) ? 0u : ((e >= ref3) ? 7u : ((ref3 - e >= 6u) ? 1u : (7u - (ref3 - e))));
                    bq0 |= ((u64)r0) << (4 * i);
                    bq3 |= ((u64)r3) << (4 * i);
                }
                u64 q0s = sym_u64(bq0, my_s);
                u64 q3s = sym_u64(bq3, my_s);
                u64 b0 = 3705236288ULL + (u64)st43 * 67108864ULL;
                my_acc += bf16_to_f32(__ldg(&lin6_w[b0 + (u64)pack8x3_u32_dp((u32)q0s)]));
                my_acc += bf16_to_f32(__ldg(&lin6_w[b0 + (1ULL << 24) + (u64)pack8x3_u32_dp((u32)q3s)]));
                my_acc += bf16_to_f32(__ldg(&lin6_w[b0 + (2ULL << 24) + (u64)pack8x3_u32_dp((u32)(q3s >> 16))]));
                my_acc += bf16_to_f32(__ldg(&lin6_w[b0 + (3ULL << 24) + (u64)pack8x3_u32_dp((u32)(q0s & 0x00FFFFFFULL) | ((u32)((q0s >> 32) & 0xFFULL) << 24))]));
            }
        }
    }

    my_acc += __shfl_xor_sync(0xFFFFFFFFu, my_acc, 4);
    my_acc += __shfl_xor_sync(0xFFFFFFFFu, my_acc, 2);
    my_acc += __shfl_xor_sync(0xFFFFFFFFu, my_acc, 1);

    if (!do_eval_lane) return -30.0f;
    if (lc_hit) return lc_val;
    float base_lin = (max_e < 14)
        ? fminf(0.25f, fmaxf(1e-5f, (my_acc + phi_sum * 1.0e-5f + 3.20f) * 0.05f))
        : fminf(0.9999f, fmaxf(1e-5f, my_acc));
    float out_val = prob_to_log_s(base_lin + head_b0);
    if (leaf_cache_mask != 0ULL && my_s == 0) {
        st_u64_cg(&leaf_cache[lc_idx], ((u64)lc_tag << 32) | (u64)__float_as_uint(out_val));
    }
    return out_val;
}

// Warp-cooperative GPU cprob Expectimax (1 warp = 32 lanes per SearchTask, supports lin_bits 44,45,46,47,49)
extern "C" __global__ void sngp_cprob_search_warp(
    const SearchTask *__restrict__ tasks,
    int n_tasks,
    int lin_bits,
    int r24_bits,
    const u16 *__restrict__ lin6_w,
    const u16 *__restrict__ lin_r24_w,
    const u16 *__restrict__ out_head_b,
    const u32 *__restrict__ vht_slots,
    u64 vht_mask,
    const u32 *__restrict__ vht_post_slots,
    u64 vht_post_mask,
    const Gdr1GpuMeta *__restrict__ gdr_pre,
    const Gdr1GpuMeta *__restrict__ gdr_pre2,
    const Gdr1GpuMeta *__restrict__ gdr_post,
    u64 vht_min_sum,
    u64 *leaf_cache,
    u64 leaf_cache_mask,
    const u16 *__restrict__ tl,
    const u16 *__restrict__ tr,
    float *__restrict__ out_l,
    unsigned long long *__restrict__ out_evals
) {
    int warp_id = (blockIdx.x * blockDim.x + threadIdx.x) >> 5;
    int lane = (int)(threadIdx.x & 31);
    if (warp_id >= n_tasks) return;

    SearchTask tk = tasks[warp_id];
    float head_b0 = bf16_to_f32(__ldg(&out_head_b[0]));
    unsigned long long lc = 0ULL;

    int hit_done = 0;
    float hit_val = -30.0f;
    if (lane == 0) {
        if (gauge_rank_u64(tk.board) > tk.root_rank) {
            lc++;
            hit_val = eval_carry_win_u64(tk.board, tk.root_rank, lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
            hit_done = 1;
        } else {
            float vht_l = -30.0f;
            u64 tk_eff = apply_ghi_u64(tk.board);
            u64 vmin = vht_min_sum & 0x7FFFFFFFFFFFFFFFULL;
            if ((tk.root_rank <= 1u || ((vht_min_sum >> 63) != 0ULL))
                && ((gdr_pre != nullptr && gdr1_probe_log_s_u64(*gdr_pre, tk_eff, vht_l))
                    || (gdr_pre2 != nullptr && gdr1_probe_log_s_u64(*gdr_pre2, tk_eff, vht_l))
                    || vht2_probe_u64(vht_slots, vht_mask, vmin, tk_eff, vht_l))) {
                if (tk.root_rank >= 1u) vht_l -= post32k_wall_penalty_u64(tk.board, gauge_rank_u64(tk.board));
                hit_val = vht_l;
                hit_done = 1;
            } else if (tk.root_rank >= 2u && (gdr_post != nullptr || vht_post_mask != 0ULL)
                && ((gdr_post != nullptr && gdr1_probe_log_s_u64(*gdr_post, tk_eff, vht_l))
                    || (vht_post_mask != 0ULL && vht2_probe_u64(vht_post_slots, vht_post_mask, vmin, tk_eff, vht_l)))) {
                vht_l -= post32k_wall_penalty_u64(tk.board, gauge_rank_u64(tk.board));
                hit_val = vht_l;
                hit_done = 1;
            }
        }
    }
    if (__shfl_sync(0xFFFFFFFFu, hit_done, 0)) {
        if (lane == 0) {
            out_l[warp_id] = hit_val;
            if (lc) atomicAdd(out_evals, lc);
        }
        return;
    }

    float entry_min_prob = (tk.max_depth >= 2u) ? fminf(tk.min_prob, 0.002f) : tk.min_prob;
    u64 nbs[4];
    bool leg[4];
    bool m65[4];
    int nleg = 0;
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        bool mk = false;
        u64 nb = move_u64_fast(tk.board, d, tl, tr, mk);
        nbs[d] = nb;
        m65[d] = mk;
        leg[d] = (nb != tk.board);
        if (leg[d]) nleg++;
    }

    if (nleg == 0) {
        if (lane == 0) out_l[warp_id] = -30.0f;
        return;
    }

    int my_d = lane >> 3;
    int my_s = lane & 7;
    if (tk.max_depth == 0u || tk.init_prob < entry_min_prob) {
        bool do_ev = leg[my_d] && !m65[my_d] && (gauge_rank_u64(nbs[my_d]) <= tk.root_rank);
        u64 b_lane = do_ev ? apply_ghi_u64(nbs[my_d]) : 0ULL;
        float ev = eval_4boards_warp_sub8(b_lane, do_ev, lin_bits, lin6_w, head_b0, leaf_cache, leaf_cache_mask);
        float q_cw = -30.0f;
        bool need_cw = leg[my_d] && !m65[my_d] && (gauge_rank_u64(nbs[my_d]) > tk.root_rank);
        if (need_cw && my_s == 0) {
            lc++;
            q_cw = eval_carry_win_u64(nbs[my_d], tk.root_rank, lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
        }
        q_cw = __shfl_sync(0xFFFFFFFFu, q_cw, my_d * 8);
        float qv = -30.0f;
        if (leg[my_d]) {
            if (m65[my_d]) {
                qv = -0.0005f;
            } else if (need_cw) {
                qv = q_cw;
            } else {
                if (my_s == 0) lc++;
                qv = ev;
                if (tk.root_rank >= 1u) qv -= post32k_wall_penalty_u64(nbs[my_d], gauge_rank_u64(nbs[my_d]));
            }
        }
        float q_other = __shfl_xor_sync(0xFFFFFFFFu, qv, 16);
        qv = fmaxf(qv, q_other);
        q_other = __shfl_xor_sync(0xFFFFFFFFu, qv, 8);
        qv = fmaxf(qv, q_other);
        for (int o = 16; o >= 1; o >>= 1) lc += __shfl_xor_sync(0xFFFFFFFFu, lc, o);
        if (lane == 0) {
            out_l[warp_id] = qv;
            if (lc) atomicAdd(out_evals, lc);
        }
        return;
    }

    int ord[4] = {0, 1, 2, 3};
    if (nleg >= 2 && tk.max_depth >= 2u) {
        bool do_ev = leg[my_d] && !m65[my_d] && (gauge_rank_u64(nbs[my_d]) <= tk.root_rank);
        u64 b_lane = do_ev ? apply_ghi_u64(nbs[my_d]) : 0ULL;
        float ev = eval_4boards_warp_sub8(b_lane, do_ev, lin_bits, lin6_w, head_b0, leaf_cache, leaf_cache_mask);
        float est_lane = -1e30f;
        if (leg[my_d]) {
            if (m65[my_d]) est_lane = 10.0f;
            else if (gauge_rank_u64(nbs[my_d]) > tk.root_rank) est_lane = 5.0f;
            else {
                est_lane = ev;
                if (tk.root_rank >= 1u) est_lane -= post32k_wall_penalty_u64(nbs[my_d], gauge_rank_u64(nbs[my_d]));
            }
        }
        float est[4];
        est[0] = __shfl_sync(0xFFFFFFFFu, est_lane, 0);
        est[1] = __shfl_sync(0xFFFFFFFFu, est_lane, 8);
        est[2] = __shfl_sync(0xFFFFFFFFu, est_lane, 16);
        est[3] = __shfl_sync(0xFFFFFFFFu, est_lane, 24);
        for (int i = 1; i < 4; i++) {
            int key = ord[i];
            float kv = est[key];
            int j = i - 1;
            while (j >= 0 && est[ord[j]] < kv) { ord[j + 1] = ord[j]; j--; }
            ord[j + 1] = key;
        }
    }

    u64 vmin = vht_min_sum & 0x7FFFFFFFFFFFFFFFULL;
    float best_q = -30.0f;
    for (int oi = 0; oi < 4; oi++) {
        int d = ord[oi];
        if (!leg[d]) continue;
        u64 nb = nbs[d];
        if (m65[d]) {
            if (-0.0005f > best_q) best_q = -0.0005f;
            continue;
        }
        if (gauge_rank_u64(nb) > tk.root_rank) {
            float cv = -30.0f;
            if (lane == 0) {
                lc++;
                cv = eval_carry_win_u64(nb, tk.root_rank, lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
            }
            cv = __shfl_sync(0xFFFFFFFFu, cv, 0);
            if (cv > best_q) best_q = cv;
            continue;
        }

        u8 ecells[16];
        int ne = 0;
        #pragma unroll
        for (int c = 0; c < 16; c++) {
            if (((nb >> (4 * c)) & 0xFu) == 0u) ecells[ne++] = (u8)c;
        }
        if (ne == 0) continue;

        int tt_hit = 0;
        float tt_v = -30.0f;
        int rd0 = (tk.max_depth <= 1u) ? 1 : ((tk.max_depth == 2u && (tk.init_prob * (0.1f / (float)ne) >= tk.min_prob)) ? 2 : 0);
        if (lane == 0 && rd0 > 0 && interior_tt_probe(nb, tk.root_rank, rd0, leaf_cache, leaf_cache_mask, tt_v)) {
            tt_hit = 1;
        }
        if (__shfl_sync(0xFFFFFFFFu, tt_hit, 0)) {
            tt_v = __shfl_sync(0xFFFFFFFFu, tt_v, 0);
            if (tt_v > best_q) best_q = tt_v;
            continue;
        }

        float inv_ne = __frcp_rn((float)ne);
        float alpha_p0 = (best_q > -29.0f) ? __expf(best_q) : 0.0f;
        float my_contrib = 0.0f;
        if (lane < 2 * ne) {
            bool is_t2 = (lane < ne);
            u32 cell = (u32)ecells[is_t2 ? lane : (lane - ne)];
            u64 cur_b = nb | ((is_t2 ? 1ULL : 2ULL) << (4u * cell));
            float w_c = inv_ne * (is_t2 ? 0.9f : 0.1f);
            float branch_p = tk.init_prob * w_c;

            float ch_q = -30.0f;
            if (gauge_rank_u64(cur_b) > tk.root_rank) {
                lc++;
                ch_q = eval_carry_win_u64(cur_b, tk.root_rank, lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
            } else {
                float vht_l = -30.0f;
                u64 ceff = apply_ghi_u64(cur_b);
                if ((tk.root_rank <= 1u || ((vht_min_sum >> 63) != 0ULL))
                    && ((gdr_pre != nullptr && gdr1_probe_log_s_u64(*gdr_pre, ceff, vht_l))
                        || (gdr_pre2 != nullptr && gdr1_probe_log_s_u64(*gdr_pre2, ceff, vht_l))
                        || vht2_probe_u64(vht_slots, vht_mask, vmin, ceff, vht_l))) {
                    if (tk.root_rank >= 1u) vht_l -= post32k_wall_penalty_u64(cur_b, gauge_rank_u64(cur_b));
                    ch_q = vht_l;
                } else if (tk.root_rank >= 2u && (gdr_post != nullptr || vht_post_mask != 0ULL)
                    && ((gdr_post != nullptr && gdr1_probe_log_s_u64(*gdr_post, ceff, vht_l))
                        || (vht_post_mask != 0ULL && vht2_probe_u64(vht_post_slots, vht_post_mask, vmin, ceff, vht_l)))) {
                    vht_l -= post32k_wall_penalty_u64(cur_b, gauge_rank_u64(cur_b));
                    ch_q = vht_l;
                } else {
                    float alpha_c = (alpha_p0 > 0.0f && w_c > 0.0f)
                        ? fmaxf(0.0f, 1.0f - (1.0f - alpha_p0) / w_c)
                        : 0.0f;
                    for (int d2 = 0; d2 < 4; d2++) {
                        bool mk2 = false;
                        u64 a2 = move_u64_fast(cur_b, d2, tl, tr, mk2);
                        if (a2 == cur_b) continue;
                        float q2;
                        if (mk2) {
                            q2 = -0.0005f;
                        } else if (gauge_rank_u64(a2) > tk.root_rank) {
                            lc++;
                            q2 = eval_carry_win_u64(a2, tk.root_rank, lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
                        } else if (tk.max_depth <= 1u || branch_p < tk.min_prob) {
                            lc++;
                            q2 = eval_lin6_log_s(apply_ghi_u64(a2), lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0, leaf_cache, leaf_cache_mask);
                            if (tk.root_rank >= 1u) q2 -= post32k_wall_penalty_u64(a2, gauge_rank_u64(a2));
                        } else {
                            float ap2 = fmaxf(alpha_c, (ch_q > -29.0f) ? __expf(ch_q) : 0.0f);
                            q2 = eval_chance_subtree(
                                a2, tk.root_rank, (int)tk.max_depth - 1, branch_p, tk.min_prob, ap2,
                                lin_bits, r24_bits, lin6_w, lin_r24_w, head_b0,
                                vht_slots, vht_mask, vht_post_slots, vht_post_mask,
                                gdr_pre, gdr_pre2, gdr_post, vht_min_sum, leaf_cache, leaf_cache_mask, tl, tr, lc
                            );
                        }
                        if (q2 > ch_q) ch_q = q2;
                    }
                }
            }
            if (ch_q > -29.999f) my_contrib = w_c * __expf(ch_q);
        }

        for (int o = 16; o >= 1; o >>= 1) my_contrib += __shfl_xor_sync(0xFFFFFFFFu, my_contrib, o);
        float qv = (my_contrib > 0.0f) ? fminf(0.0f, fmaxf(-30.0f, __logf(my_contrib))) : -30.0f;
        if (lane == 0 && (rd0 == 1 || (rd0 == 2 && alpha_p0 == 0.0f))) {
            interior_tt_store(nb, tk.root_rank, rd0, qv, leaf_cache, leaf_cache_mask);
        }
        if (qv > best_q) best_q = qv;
    }

    for (int o = 16; o >= 1; o >>= 1) lc += __shfl_xor_sync(0xFFFFFFFFu, lc, o);
    if (lane == 0) {
        out_l[warp_id] = best_q;
        if (lc) atomicAdd(out_evals, lc);
    }
}
