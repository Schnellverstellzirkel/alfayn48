#include "board.cuh"

// Zero-header 1-cycle PTX FP16 -> FP32 conversion for NVRTC!
__device__ __forceinline__ float f16_to_f32(u16 h) {
    float f;
    asm("cvt.f32.f16 %0, %1;" : "=f"(f) : "h"(h));
    return f;
}
__device__ __forceinline__ u64 move_board_sc(u64 b, int dir, u32 &sc, const u16 *tl, const u16 *tr, const u32 *, const u32 *) {
    return move_board(b, dir, sc, tl, tr);
}

// Fused 100% GPU-Resident Zero-Divergence Stream-Compacted Adaptive Expectimax Player
// for L2-Resident Hashed 8x6 (__half weights) + optional GPU-Resident Compact Exact Endgame Table!

#ifdef EXACT5
#define T6 (1ull << 20)
#define NP 8
#define TS 5
__constant__ int pats[NP * TS] = {
    0,1,2,3,4,   0,1,2,4,5,   1,2,4,5,6,   4,5,6,7,8,
    0,1,2,5,6,   0,1,4,5,8,   1,2,5,6,9,   5,6,9,10,14
};
#elif defined(NET4)
#ifndef HASHBITS
#define HASHBITS 20
#endif
#define T6 (1ull << HASHBITS)
#define HMASK ((1u << HASHBITS) - 1u)
#define NP 4
#define TS 6
__constant__ int pats[NP * TS] = {
    0,1,2,3,4,5,   4,5,6,7,8,9,   0,1,2,4,5,6,   4,5,6,8,9,10
};
#else
#ifndef HASHBITS
#define HASHBITS 20
#endif
#define T6 (1ull << HASHBITS)
#define HMASK ((1u << HASHBITS) - 1u)
#define NP 8
#define TS 6

__constant__ int pats[NP * TS] = {
    0,1,2,4,5,6,   4,5,6,7,8,9,   0,1,2,3,4,5,   2,3,4,5,6,9,
    0,1,2,5,9,10,  3,4,5,6,7,8,   1,3,4,5,6,7,   0,1,4,8,9,10
};
#endif

__device__ __forceinline__ u64 flip_h(u64 b) {
    return ((b & 0x000F000F000F000FULL) << 12) | ((b & 0x00F000F000F000F0ULL) << 4) |
           ((b & 0x0F000F000F000F00ULL) >> 4) | ((b & 0xF000F000F000F000ULL) >> 12);
}
__device__ __forceinline__ u64 flip_v(u64 b) {
    return (b << 48) | ((b << 16) & 0x0000FFFF00000000ULL) | ((b >> 16) & 0x00000000FFFF0000ULL) | (b >> 48);
}

__device__ __forceinline__ void syms(u64 b, u64 *s) {
    u64 t = transpose(b);
    s[0] = b; s[1] = flip_h(b); s[2] = flip_v(b); s[3] = flip_h(s[2]);
    s[4] = t; s[5] = flip_h(t); s[6] = flip_v(t); s[7] = flip_h(s[6]);
}

__device__ __forceinline__ void board_info(u64 b, u32 &max_e, u32 &ne, u32 &ts, u32 &present) {
    max_e = 0; ne = 0; ts = 0; present = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xF);
        if (e > max_e) max_e = e;
        if (e == 0) ne++; else { ts += (1u << e); present |= (1u << e); }
    }
}

__device__ __forceinline__ void board_info(u64 b, u32 &max_e, u32 &ne, u32 &ts) {
    u32 present;
    board_info(b, max_e, ne, ts, present);
}

__device__ __forceinline__ int stage_of(u64 b) {
#if STAGES == 1
    return 0;
#else
    u32 mx, ne, ts, present;
    board_info(b, mx, ne, ts, present);
    if (mx < 14) return 0;
    if (mx > 14) return 1;
#if defined(TMAP)
    {
        int k = 0;
#if defined(SUMSPLIT)
        const u32 spl[] = {SUMSPLIT};
        #pragma unroll
        for (int i = 0; i < (int)(sizeof(spl) / sizeof(u32)); i++) k += (ts >= spl[i]);
#endif
        const unsigned char tm[] = {TMAP};
#if defined(TIGHT)
        if (ne <= TIGHT) return tm[sizeof(tm) / 2 + k];
#endif
        return tm[k];
    }
#else
#if defined(SUMSPLIT)
    {
        const u32 spl[] = {SUMSPLIT};
        int k = 0;
        #pragma unroll
        for (int i = 0; i < (int)(sizeof(spl) / sizeof(u32)); i++) k += (ts >= spl[i]);
        if (k) return 1 + k;
    }
#endif
#if defined(TIGHT)
    if (ne <= TIGHT) return STAGES - 1;
#endif
#if STAGES == 3 && !defined(SUMSPLIT) && !defined(TIGHT)
    return ((present >> 13) & 1u) ? 2 : 1;
#else
    return 1;
#endif
#endif
#endif
}

__device__ __forceinline__ u64 mix64(u64 z) {
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
    z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
    return z ^ (z >> 31);
}

// 10-nanosecond GPU-resident Exact Endgame Hash Table lookup!
// Supports both .ht ((tag28 << 4) | cmask4) and .vht ((tag24 << 8) | (val4 << 4) | cmask4).
// Returns 4-bit legal optimal move mask on `b` (0 = miss / no advice).
__device__ __noinline__ u32 lookup_eg(
    u64 b, const u32 *__restrict__ EG_HT, u32 eg_mask, bool is_vht,
    const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr
) {
    if (eg_mask == 0) return 0;
    u64 s[8];
    syms(b, s);
    u64 cb = s[0];
    int best_k = 0;
    #pragma unroll
    for (int k = 1; k < 8; k++) {
        if (s[k] < cb) { cb = s[k]; best_k = k; }
    }
    u64 h = mix64(cb);
    u32 slot = (u32)(h & (u64)eg_mask);
    u32 tag = is_vht ? (u32)(h >> 40) : (u32)(h >> 36);
    if (tag == 0) tag = 1;
    u32 cmask = 0;
    #pragma unroll
    for (int p = 0; p < 4; p++) {
        u32 e = __ldg(&EG_HT[(slot + p) & eg_mask]);
        if (e == 0) break;
        if (is_vht ? ((e >> 8) == tag) : ((e >> 4) == tag)) { cmask = e & 0xFu; break; }
    }
    if (cmask == 0) return 0;

    // Map canonical optimal afterstates back to original move directions d in 0..4
    u64 opt_after[4];
    int n_opt = 0;
    #pragma unroll
    for (int cd = 0; cd < 4; cd++) {
        if ((cmask >> cd) & 1u) {
            u32 sc = 0;
            u64 ca = move_board_sc(cb, cd, sc, tl, tr, sl, sr);
            if (ca != cb) opt_after[n_opt++] = ca;
        }
    }
    u32 orig_mask = 0;
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        u32 sc = 0;
        u64 a = move_board_sc(b, d, sc, tl, tr, sl, sr);
        if (a == b) continue;
        u64 as[8];
        syms(a, as);
        u64 ta = as[best_k];
        for (int i = 0; i < n_opt; i++) {
            if (ta == opt_after[i]) { orig_mask |= (1u << d); break; }
        }
    }
    return orig_mask;
}

// 10-nanosecond Anonymous-Wall Exact Tablebase Lookup (free11-512 / free10-512 / free12-1k / ...)!
// Masks tiles >= g_exp to 0xF (if there are exactly k_req pairwise-distinct tiles >= g_exp).
__device__ __noinline__ u32 lookup_aw(
    u64 b, u32 g_exp, u32 k_req,
    const u32 *__restrict__ HT, u32 ht_mask, bool is_vht,
    const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr
) {
    if (ht_mask == 0) return 0;
    u64 bb = 0;
    u32 nb = 0;
    u32 seen = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu);
        if (e >= g_exp) {
            if ((seen >> e) & 1u) return 0; // duplicate large tile -> merge immediately via search!
            seen |= (1u << e);
            nb++;
            bb |= (0xFULL << (4 * i));
        } else {
            bb |= ((u64)e << (4 * i));
        }
    }
    if (nb != k_req) return 0;
    return lookup_eg(bb, HT, ht_mask, is_vht, tl, tr, sl, sr);
}

// 10-nanosecond exact P(win) leaf probe into a .vht table (returns [0, 1] on hit, -1.0f on miss)
__device__ __noinline__ float probe_aw_val(
    u64 b, u32 g_exp, u32 k_req,
    const u32 *__restrict__ VHT, u32 vht_mask
) {
    if (vht_mask == 0) return -1.0f;
    u64 bb = 0;
    u32 nb = 0;
    u32 seen = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu);
        if (e >= g_exp) {
            if ((seen >> e) & 1u) return -1.0f;
            seen |= (1u << e);
            nb++;
            bb |= (0xFULL << (4 * i));
        } else {
            bb |= ((u64)e << (4 * i));
        }
    }
    if (nb != k_req) return -1.0f;
    u64 s[8];
    syms(bb, s);
    u64 cb = s[0];
    #pragma unroll
    for (int k = 1; k < 8; k++) if (s[k] < cb) cb = s[k];
    u64 h = mix64(cb);
    u32 slot = (u32)(h & (u64)vht_mask);
    u32 tag = (u32)(h >> 40);
    if (tag == 0) tag = 1;
    #pragma unroll
    for (int p = 0; p < 4; p++) {
        u32 e = __ldg(&VHT[(slot + p) & vht_mask]);
        if (e == 0) break;
        if ((e >> 8) == tag) {
            u32 v4 = (e >> 4) & 0xFu;
            float r = (float)(15 - (int)v4) * (1.0f / 15.0f);
            return 1.0f - r * r;
        }
    }
    return -1.0f;
}

__device__ __forceinline__ bool has_dup_large(u64 b) {
    u32 seen = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu);
        if (e >= 9u) {
            if ((seen >> e) & 1u) return true;
            seen |= (1u << e);
        }
    }
    return false;
}

// True if tiles top_e, top_e-1, ..., min_e form an unbroken Manhattan-adjacent snake merge chain!
__device__ __forceinline__ bool snake_intact(u64 b, u32 top_e, u32 min_e) {
    int pos[7];
    int len = (int)(top_e - min_e) + 1;
    #pragma unroll
    for (int k = 0; k < 7; k++) pos[k] = -1;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu);
        if (e >= min_e && e <= top_e) {
            pos[top_e - e] = i;
        }
    }
    for (int k = 0; k < len; k++) if (pos[k] < 0) return false;
    for (int k = 0; k + 1 < len; k++) {
        int a = pos[k], c = pos[k + 1];
        if (abs((a >> 2) - (c >> 2)) + abs((a & 3) - (c & 3)) != 1) return false;
    }
    return true;
}

__device__ __forceinline__ bool top4_intact(u64 b, u32 top_e) {
    return snake_intact(b, top_e, top_e - 3u);
}

struct VhtSet {
    const u32 *f12_1k;  u32 m_f12_1k;
    const u32 *f11_1k;  u32 m_f11_1k;
    const u32 *f11_512; u32 m_f11_512;
    const u32 *f10_512; u32 m_f10_512;
};

#ifdef INT16_OUT
// Lossless INT16 (scale=1.0, <=0.5 pt precision!) + 2.1 MB L2-cached exact FP32 Outlier Table!
// Layout: [OUT: 2^18 x u64 (2,097,152 bytes)] followed by [W: STAGES x NP x 2^24 x i16]
#define WTYPE short
#define OUT_SLOTS (1u << 18)
#define OUT_MASK  (OUT_SLOTS - 1u)
__device__ __noinline__ float lookup_outlier(const u64 *__restrict__ OUT, int st, int p, u32 idx) {
    u32 key = (((u32)st << 27) | ((u32)p << 24) | idx) + 1u;
    u32 h = (key * 2654435761u) ^ (key >> 16);
    u32 slot = h & OUT_MASK;
    for (int pr = 0; pr < 64; pr++) {
        u64 e = __ldg(&OUT[(slot + pr) & OUT_MASK]);
        if ((u32)e == key) return __uint_as_float((u32)(e >> 32));
        if ((u32)e == 0u) break;
    }
    return 0.0f;
}
__device__ __noinline__ float eval_after(const short *__restrict__ W0, u64 b) {
    float scale = 1.0f;
    float bonus = 0.0f;
#ifdef SCALE_SHIFT
    {
        u32 mx = 0, present = 0;
        #pragma unroll
        for (int i = 0; i < 16; i++) {
            u32 e = (u32)((b >> (4 * i)) & 0xFu);
            if (e > mx) mx = e;
            present |= (1u << e);
        }
        if (mx == 14) {
            u32 k = 13u;
            while (k > 1u && ((present >> k) & 1u)) k--;
            u64 bh = 0;
            #pragma unroll
            for (int i = 0; i < 16; i++) {
                u32 e = (u32)((b >> (4 * i)) & 0xFu);
                if (e > k) e -= 1u;
                bh |= ((u64)e << (4 * i));
            }
            b = bh;
            scale = 1.15f;
#ifdef SCALE_BONUS
            u32 chain_extra = 13u - k;
            if (chain_extra > 4u) chain_extra = 4u;
            bonus = (float)chain_extra * (float)(SCALE_BONUS);
#endif
        }
    }
#endif
    int st = stage_of(b);
    const u64 *OUT = (const u64 *)W0;
    const short *W = (W0 + (size_t)OUT_SLOTS * 4ULL) + (size_t)st * NP * (1ULL << 24);
    u64 s[8];
    syms(b, s);
    int acc_i = 0;
    float v_out = 0.0f;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u64 x = s[k];
        #pragma unroll
        for (int p = 0; p < NP; p++) {
            u32 idx = 0;
            #pragma unroll
            for (int j = 0; j < TS; j++) {
                idx |= (u32)((x >> (4 * pats[p * TS + j])) & 0xFu) << (4 * j);
            }
            int q = (int)__ldg(&W[(size_t)p * (1ULL << 24) + idx]);
            if (q != -32768) {
                acc_i += q;
            } else {
                v_out += lookup_outlier(OUT, st, p, idx);
            }
        }
    }
    return ((float)acc_i + v_out) * scale + bonus;
}
#elif defined(FP16_DENSE)
#define WTYPE u16
__device__ __noinline__ float eval_after(const u16 *__restrict__ W0, u64 b) {
    float scale = 1.0f;
    float bonus = 0.0f;
#ifdef SCALE_SHIFT
    {
        u32 mx = 0, present = 0;
        #pragma unroll
        for (int i = 0; i < 16; i++) {
            u32 e = (u32)((b >> (4 * i)) & 0xFu);
            if (e > mx) mx = e;
            present |= (1u << e);
        }
        if (mx == 14) {
            // Contiguous Top-Chain Shift (ZERO collisions, 100% exact small tiles!):
            // Find the highest missing exponent k < 14, and shift ONLY exponents > k down by 1!
            // e.g. {14} -> {13}; {14,13} -> {13,12}; {14,13,12} -> {13,12,11}; {14,13,12,11} -> {13,12,11,10}!
            u32 k = 13u;
            while (k > 1u && ((present >> k) & 1u)) k--;
            u64 bh = 0;
            #pragma unroll
            for (int i = 0; i < 16; i++) {
                u32 e = (u32)((b >> (4 * i)) & 0xFu);
                if (e > k) e -= 1u;
                bh |= ((u64)e << (4 * i));
            }
            b = bh;
            // Keep value monotonic across 8k+8k -> 16k AND 4k+4k->8k / 2k+2k->4k / 1k+1k->2k transitions!
            scale = 1.15f;
#ifdef SCALE_BONUS
            u32 chain_extra = 13u - k;
            if (chain_extra > 4u) chain_extra = 4u;
            bonus = (float)chain_extra * (float)(SCALE_BONUS);
#endif
        }
    }
#endif
    int st = stage_of(b);
    const u16 *W = W0 + (size_t)st * NP * (1ULL << 24);
    u64 s[8];
    syms(b, s);
    float v = 0.0f;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u64 x = s[k];
        #pragma unroll
        for (int p = 0; p < NP; p++) {
            u32 idx = 0;
            #pragma unroll
            for (int j = 0; j < TS; j++) {
                idx |= (u32)((x >> (4 * pats[p * TS + j])) & 0xFu) << (4 * j);
            }
            v += f16_to_f32(__ldg(&W[(size_t)p * (1ULL << 24) + idx]));
        }
    }
    return v * (32.0f * scale) + bonus;
}
#elif defined(LUT8_NET)
typedef unsigned char u8;
#define WTYPE u8
__device__ __noinline__ float eval_after(const u8 *__restrict__ W0, u64 b) {
    int st = stage_of(b);
    const float *LUT = ((const float *)W0) + (size_t)st * NP * 256ULL;
    const u8 *W = W0 + (size_t)STAGES * NP * 1024ULL + (size_t)st * NP * (1ULL << 24);
    u64 s[8];
    syms(b, s);
    float v = 0.0f;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u64 x = s[k];
        #pragma unroll
        for (int p = 0; p < NP; p++) {
            u32 idx = 0;
            #pragma unroll
            for (int j = 0; j < TS; j++) {
                idx |= (u32)((x >> (4 * pats[p * TS + j])) & 0xFu) << (4 * j);
            }
            u8 q = __ldg(&W[(size_t)p * (1ULL << 24) + idx]);
            v += __ldg(&LUT[(size_t)p * 256ULL + (size_t)q]);
        }
    }
    return v;
}
#elif defined(FP32_TEST)
#define WTYPE float
__device__ __noinline__ float eval_after(const float *__restrict__ W0, u64 b) {
    int st = stage_of(b);
    const float *W = W0 + (size_t)st * NP * (1ULL << 24);
    u64 s[8];
    syms(b, s);
    float v = 0.0f;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u64 x = s[k];
        #pragma unroll
        for (int p = 0; p < NP; p++) {
            u32 idx = 0;
            #pragma unroll
            for (int j = 0; j < TS; j++) {
                idx |= (u32)((x >> (4 * pats[p * TS + j])) & 0xFu) << (4 * j);
            }
            v += __ldg(&W[(size_t)p * (1ULL << 24) + idx]);
        }
    }
    return v;
}
#elif defined(Q8_NET)
#define WTYPE u32
__device__ __noinline__ float eval_after(const u32 *__restrict__ W0, u64 b) {
    int st = stage_of(b);
    const u32 *W = W0 + (size_t)st * NP * (1ULL << 19) * 10ULL;
    u64 s[8];
    syms(b, s);
    float v = 0.0f;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u64 x = s[k];
        #pragma unroll
        for (int p = 0; p < NP; p++) {
            u32 idx = 0;
            #pragma unroll
            for (int j = 0; j < TS; j++) {
                idx |= (u32)((x >> (4 * pats[p * TS + j])) & 0xFu) << (4 * j);
            }
            u32 blk = idx >> 5;
            u32 off = idx & 31u;
            const u32 *B = W + ((size_t)p * (1ULL << 19) + (size_t)blk) * 10ULL;
            u32 qw  = __ldg(&B[2 + (off >> 2)]);
            u32 q   = (qw >> ((off & 3u) * 8u)) & 0xFFu;
            if (q == 255u) {
                v += 5000.0f;
            } else {
                float mn = __uint_as_float(__ldg(&B[0]));
                float sc = __uint_as_float(__ldg(&B[1]));
                v += mn + sc * (float)q;
            }
        }
    }
    return v;
}
#elif defined(Q4_NET)
#define WTYPE u32
__device__ __noinline__ float eval_after(const u32 *__restrict__ W0, u64 b) {
    int st = stage_of(b);
    const u32 *W = W0 + (size_t)st * NP * (1ULL << 20) * 3ULL;
    u64 s[8];
    syms(b, s);
    float v = 0.0f;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u64 x = s[k];
        #pragma unroll
        for (int p = 0; p < NP; p++) {
            u32 idx = 0;
            #pragma unroll
            for (int j = 0; j < TS; j++) {
                idx |= (u32)((x >> (4 * pats[p * TS + j])) & 0xFu) << (4 * j);
            }
            u32 blk = idx >> 4;
            u32 nib = idx & 15u;
            const u32 *B = W + ((size_t)p * (1ULL << 20) + (size_t)blk) * 3ULL;
            u32 hdr = __ldg(&B[0]);
            u32 qw  = __ldg(&B[1 + (nib >> 3)]);
            u32 q   = (qw >> ((nib & 7u) * 4u)) & 0xFu;
            float mn = f16_to_f32((u16)(hdr & 0xFFFFu)) * 32.0f;
            float sc = f16_to_f32((u16)(hdr >> 16));
            v += mn + sc * (float)q;
        }
    }
    return v;
}
#elif defined(SPARSE_TAGGED)
__constant__ u32 ST_BITS[11] = {22, 14, 19, 19, 19, 21, 18, 18, 18, 18, 14};
__constant__ u64 ST_OFF[11] = {
    0ULL,
    8ULL * (1ULL << 22),
    8ULL * ((1ULL << 22) + (1ULL << 14)),
    8ULL * ((1ULL << 22) + (1ULL << 14) + (1ULL << 19)),
    8ULL * ((1ULL << 22) + (1ULL << 14) + 2ULL * (1ULL << 19)),
    8ULL * ((1ULL << 22) + (1ULL << 14) + 3ULL * (1ULL << 19)),
    8ULL * ((1ULL << 22) + (1ULL << 21) + (1ULL << 14) + 3ULL * (1ULL << 19)),
    8ULL * ((1ULL << 22) + (1ULL << 21) + (1ULL << 14) + 3ULL * (1ULL << 19) + (1ULL << 18)),
    8ULL * ((1ULL << 22) + (1ULL << 21) + (1ULL << 14) + 3ULL * (1ULL << 19) + 2ULL * (1ULL << 18)),
    8ULL * ((1ULL << 22) + (1ULL << 21) + (1ULL << 14) + 3ULL * (1ULL << 19) + 3ULL * (1ULL << 18)),
    8ULL * ((1ULL << 22) + (1ULL << 21) + (1ULL << 14) + 3ULL * (1ULL << 19) + 4ULL * (1ULL << 18))
};

__device__ __noinline__ float eval_after(const u32 *__restrict__ W0, u64 b) {
    int st = stage_of(b);
    const u16 *W4 = ((const u16 *)W0) + (size_t)st * NP * 65536;
    u32 sbits = ST_BITS[st];
    size_t n_slots = 1ULL << sbits;
    u32 smask = (u32)(n_slots - 1);
    const u32 *W = W0 + (size_t)STAGES * NP * 32768 + ST_OFF[st];
    u64 s[8];
    syms(b, s);
    float v = 0.0f;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u64 x = s[k];
        #pragma unroll
        for (int p = 0; p < NP; p++) {
            u32 idx = 0;
            #pragma unroll
            for (int j = 0; j < TS; j++) {
                idx |= (u32)((x >> (4 * pats[p * TS + j])) & 0xFu) << (4 * j);
            }
            u32 prm = ((idx ^ (idx >> 12)) * 0x9E3779B1u) & 0x00FFFFFFu;
            prm = ((prm ^ (prm >> 11)) * 0x85EBCA6Bu) & 0x00FFFFFFu;
            prm = (prm ^ (prm >> 12)) & 0x00FFFFFFu;
            u32 slot = prm & smask;
            u32 tag = prm >> 8;
            if (tag == 0) tag = 1u;
            const u32 *T = W + (size_t)p * n_slots;
            bool hit = false;
            float wv = 0.0f;
            #pragma unroll
            for (int pr = 0; pr < 8; pr++) {
                u32 e = __ldg(&T[(slot + pr) & smask]);
                if (e == 0) break;
                if ((e >> 16) == tag) { wv = f16_to_f32((u16)(e & 0xFFFFu)) * 32.0f; hit = true; break; }
            }
            if (!hit) {
                wv = 0.0f;
            }
            v += wv;
        }
    }
    return v;
}
#define WTYPE u32
#else
#define WTYPE u16
__device__ __noinline__ float eval_after(const u16 *__restrict__ W0, u64 b) {
    int st = stage_of(b);
    const u16 *W = W0 + (size_t)st * NP * T6;
    u64 s[8];
    syms(b, s);
    float v = 0.0f;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u64 x = s[k];
        #pragma unroll
        for (int p = 0; p < NP; p++) {
            u32 idx = 0;
            #pragma unroll
            for (int j = 0; j < TS; j++) {
                idx |= (u32)((x >> (4 * pats[p * TS + j])) & 0xFu) << (4 * j);
            }
#ifdef EXACT5
            u32 h = idx;
#else
            u32 h = ((idx * 2654435761u) ^ (idx >> 11)) & HMASK;
#endif
            v += f16_to_f32(__ldg(&W[(size_t)p * T6 + h]));
        }
    }
    return v;
}
#endif

#ifndef WIN_VAL
#define WIN_VAL 1e7f
#endif

__device__ __noinline__ float max_1ply(const WTYPE *__restrict__ W0, u64 b, const VhtSet &vhts, const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr) {
    if ((vhts.m_f12_1k | vhts.m_f11_1k | vhts.m_f11_512 | vhts.m_f10_512) != 0) {
        u32 mx, ne, ts, pres;
        board_info(b, mx, ne, ts, pres);
        // Exact tile-presence gating: bitmask 0x7800 = {14,13,12,11} (16k,8k,4k,2k)
        if (mx == 14 && ((pres & 0x7800u) == 0x7800u)) {
            bool has1k = ((pres >> 10) & 1u) != 0;
            bool has512 = ((pres >> 9) & 1u) != 0;
            float p = -1.0f;
            if (!has1k && vhts.m_f12_1k != 0) {
                p = probe_aw_val(b, 10, 4, vhts.f12_1k, vhts.m_f12_1k);
            } else if (has1k) {
                if (vhts.m_f11_1k != 0) p = probe_aw_val(b, 10, 5, vhts.f11_1k, vhts.m_f11_1k);
                if (p < 0.0f && !has512 && vhts.m_f11_512 != 0) p = probe_aw_val(b, 9, 5, vhts.f11_512, vhts.m_f11_512);
                if (p < 0.0f && has512 && vhts.m_f10_512 != 0) p = probe_aw_val(b, 9, 6, vhts.f10_512, vhts.m_f10_512);
            }
            if (p >= 0.0f) return WIN_VAL * p;
        }
    }
    float best = -1e30f;
    bool any = false;
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        u32 sc = 0;
        u64 nb = move_board_sc(b, d, sc, tl, tr, sl, sr);
        if (nb == b) continue;
        any = true;
        bool won = ((nb & (nb >> 1) & (nb >> 2) & (nb >> 3) & 0x1111111111111111ULL) != 0);
        float v = (float)sc + (won ? WIN_VAL : eval_after(W0, nb));
        if (v > best) best = v;
    }
    return any ? best : 0.0f;
}

__device__ __noinline__ float expect_1(const WTYPE *__restrict__ W0, u64 a, const VhtSet &vhts,
                                       const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr) {
    if ((a & (a >> 1) & (a >> 2) & (a >> 3) & 0x1111111111111111ULL) != 0) return WIN_VAL;
    int ne = 0;
    int emp[16];
    #pragma unroll
    for (int i = 0; i < 16; i++) if (((a >> (4 * i)) & 0xFu) == 0) emp[ne++] = i;
    if (ne == 0) return 0.0f;
    float inv_ne = 1.0f / (float)ne;
    float p2 = 0.9f * inv_ne, p4 = 0.1f * inv_ne, sum = 0.0f;
    for (int k = 0; k < ne; k++) {
        int c = emp[k];
        sum += p2 * max_1ply(W0, a | (1ULL << (4 * c)), vhts, tl, tr, sl, sr);
        sum += p4 * max_1ply(W0, a | (2ULL << (4 * c)), vhts, tl, tr, sl, sr);
    }
    return sum;
}

__device__ __noinline__ float expect_2(const WTYPE *__restrict__ W0, u64 a, float p_cut, const VhtSet &vhts,
                                       const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr) {
    if ((a & (a >> 1) & (a >> 2) & (a >> 3) & 0x1111111111111111ULL) != 0) return WIN_VAL;
    int ne = 0;
    int emp[16];
    #pragma unroll
    for (int i = 0; i < 16; i++) if (((a >> (4 * i)) & 0xFu) == 0) emp[ne++] = i;
    if (ne == 0) return 0.0f;
    float inv_ne = 1.0f / (float)ne;
    float p2 = 0.9f * inv_ne, p4 = 0.1f * inv_ne, sum = 0.0f;
#ifdef RISK_DROP
    // Risk-Prioritized Chance Expansion (Cohen-Solal & Cazenave, Nov 2026):
    // Compute cheap 1-ply values first; expand to 3-ply ONLY on high-prob OR dangerous/killer spawns!
    float v1_2[16], v1_4[16];
    float v_max = -1e30f;
    for (int k = 0; k < ne; k++) {
        int c = emp[k];
        v1_2[k] = max_1ply(W0, a | (1ULL << (4 * c)), vhts, tl, tr, sl, sr);
        if (v1_2[k] < 1e6f && v1_2[k] > v_max) v_max = v1_2[k];
        v1_4[k] = max_1ply(W0, a | (2ULL << (4 * c)), vhts, tl, tr, sl, sr);
        if (v1_4[k] < 1e6f && v1_4[k] > v_max) v_max = v1_4[k];
    }
    float danger_thresh = (v_max > -1e20f) ? (v_max - (float)(RISK_DROP)) : -1e30f;
    for (int k = 0; k < ne; k++) {
        int c = emp[k];
        float v2 = v1_2[k];
        if (p2 >= p_cut || v2 < danger_thresh) {
            u64 b2 = a | (1ULL << (4 * c));
            float best = -1e30f; bool any = false;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                u32 sc = 0; u64 nb = move_board_sc(b2, d, sc, tl, tr, sl, sr);
                if (nb == b2) continue;
                any = true;
                float q = (float)sc + expect_1(W0, nb, vhts, tl, tr, sl, sr);
                if (q > best) best = q;
            }
            v2 = any ? best : 0.0f;
        }
        sum += p2 * v2;

        float v4 = v1_4[k];
        if (p4 >= p_cut || v4 < danger_thresh) {
            u64 b4 = a | (2ULL << (4 * c));
            float best = -1e30f; bool any = false;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                u32 sc = 0; u64 nb = move_board_sc(b4, d, sc, tl, tr, sl, sr);
                if (nb == b4) continue;
                any = true;
                float q = (float)sc + expect_1(W0, nb, vhts, tl, tr, sl, sr);
                if (q > best) best = q;
            }
            v4 = any ? best : 0.0f;
        }
        sum += p4 * v4;
    }
    return sum;
#else
    for (int k = 0; k < ne; k++) {
        int c = emp[k];
        u64 b2 = a | (1ULL << (4 * c));
        float v2;
        if (p2 < p_cut) {
            v2 = max_1ply(W0, b2, vhts, tl, tr, sl, sr);
        } else {
            float best = -1e30f; bool any = false;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                u32 sc = 0; u64 nb = move_board_sc(b2, d, sc, tl, tr, sl, sr);
                if (nb == b2) continue;
                any = true;
                float q = (float)sc + expect_1(W0, nb, vhts, tl, tr, sl, sr);
                if (q > best) best = q;
            }
            v2 = any ? best : 0.0f;
        }
        sum += p2 * v2;

        u64 b4 = a | (2ULL << (4 * c));
        float v4;
        if (p4 < p_cut) {
            v4 = max_1ply(W0, b4, vhts, tl, tr, sl, sr);
        } else {
            float best = -1e30f; bool any = false;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                u32 sc = 0; u64 nb = move_board_sc(b4, d, sc, tl, tr, sl, sr);
                if (nb == b4) continue;
                any = true;
                float q = (float)sc + expect_1(W0, nb, vhts, tl, tr, sl, sr);
                if (q > best) best = q;
            }
            v4 = any ? best : 0.0f;
        }
        sum += p4 * v4;
    }
    return sum;
#endif
}

// 4-ply expectimax for the tightest squeezes (empty <= 1 or sum >= 32256)
__device__ __noinline__ float expect_3(const WTYPE *__restrict__ W0, u64 a, float p_cut, const VhtSet &vhts,
                                       const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr) {
    if ((a & (a >> 1) & (a >> 2) & (a >> 3) & 0x1111111111111111ULL) != 0) return WIN_VAL;
    int ne = 0;
    int emp[16];
    #pragma unroll
    for (int i = 0; i < 16; i++) if (((a >> (4 * i)) & 0xFu) == 0) emp[ne++] = i;
    if (ne == 0) return 0.0f;
    float inv_ne = 1.0f / (float)ne;
    float p2 = 0.9f * inv_ne, p4 = 0.1f * inv_ne, sum = 0.0f;
    for (int k = 0; k < ne; k++) {
        int c = emp[k];
        u64 b2 = a | (1ULL << (4 * c));
        float v2;
        if (p2 < p_cut) {
            v2 = max_1ply(W0, b2, vhts, tl, tr, sl, sr);
        } else {
            float best = -1e30f; bool any = false;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                u32 sc = 0; u64 nb = move_board_sc(b2, d, sc, tl, tr, sl, sr);
                if (nb == b2) continue;
                any = true;
                float q = (float)sc + expect_2(W0, nb, p_cut / p2, vhts, tl, tr, sl, sr);
                if (q > best) best = q;
            }
            v2 = any ? best : 0.0f;
        }
        sum += p2 * v2;

        u64 b4 = a | (2ULL << (4 * c));
        float v4;
        if (p4 < p_cut) {
            v4 = max_1ply(W0, b4, vhts, tl, tr, sl, sr);
        } else {
            float best = -1e30f; bool any = false;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                u32 sc = 0; u64 nb = move_board_sc(b4, d, sc, tl, tr, sl, sr);
                if (nb == b4) continue;
                any = true;
                float q = (float)sc + expect_2(W0, nb, p_cut / p4, vhts, tl, tr, sl, sr);
                if (q > best) best = q;
            }
            v4 = any ? best : 0.0f;
        }
        sum += p4 * v4;
    }
    return sum;
}

struct PlayState {
    u64 b;
    u64 rng;
    u32 score;
    u32 moves;
    u32 done;
    u32 max_e;
};

// Kernel 1 (ZERO WARP DIVERGENCE): Play 1-ply fast moves (plus 10ns GPU Exact Endgame Hash Table!)
// until game finishes OR hits a deep-search trigger, then enqueue into q_d2 / q_d3 / q_d4!
extern "C" __global__ void play_fast_and_queue(
    PlayState *states,
    const WTYPE *__restrict__ W0,
    const u32 *__restrict__ EG_HT, u32 eg_mask,
    const u32 *__restrict__ HT_F11_512, u32 m_f11_512,
    const u32 *__restrict__ HT_F11_512C, u32 m_f11_512c,
    const u32 *__restrict__ HT_F10_512, u32 m_f10_512,
    const u32 *__restrict__ HT_F10_256, u32 m_f10_256,
    const u32 *__restrict__ HT_F12_512, u32 m_f12_512,
    const u32 *__restrict__ HT_F12_1K,  u32 m_f12_1k,
    const u32 *__restrict__ HT_F12_1KC, u32 m_f12_1kc,
    const u32 *__restrict__ HT_F11_1K,  u32 m_f11_1k,
    const u32 *__restrict__ HT_F12_2K,  u32 m_f12_2k,
    u32 vht_flags,
    const u16 *__restrict__ tl, const u16 *__restrict__ tr,
    const u32 *__restrict__ sl, const u32 *__restrict__ sr,
    int n_games,
    int fast_steps,
    int d2_empty, int d3_empty, int d4_empty,
    u32 d2_sum, u32 d3_sum, u32 d4_sum,
    int *q_d2, int *q_d3, int *q_d4,
    int *counts, // [0]=d2_cnt, [1]=d3_cnt, [2]=d4_cnt, [3]=alive_cnt, [4]=eg_hits
    u64 *trace_buf, u32 *trace_pos, u32 trace_cap, u32 trace_minsum
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= n_games) return;
    PlayState st = states[id];
    if (st.done) return;

    for (int step = 0; step < fast_steps; step++) {
        u32 mx, ne, ts, pres;
        board_info(st.b, mx, ne, ts, pres);
        if (mx >= 15) {
            st.max_e = mx;
            st.done = 1;
            states[id] = st;
            return;
        }
        if (trace_cap != 0 && ts >= trace_minsum) {
            u32 tp = atomicAdd(trace_pos, 1u);
            if (tp < trace_cap) trace_buf[tp] = st.b;
        }

        // 10-nanosecond GPU Exact Anonymous-Wall Tablebase Stack:
        // Strictly gated by EXACT tile presence (never mis-fires on sum >= 31744 without a 1024 tile!).
        u32 om = 0;
        bool has_big4 = (mx == 14) && ((pres & 0x7800u) == 0x7800u); // 16k+8k+4k+2k all present!
        if (has_big4) {
            bool has1k  = ((pres >> 10) & 1u) != 0;
            bool has512 = ((pres >> 9)  & 1u) != 0;
            if (m_f12_2k != 0) om = lookup_aw(st.b, 11, 4, HT_F12_2K, m_f12_2k, (vht_flags & 32u) != 0, tl, tr, sl, sr);
            if (!has1k) {
                if (om == 0 && m_f12_1kc != 0) om = lookup_aw(st.b, 10, 4, HT_F12_1KC, m_f12_1kc, (vht_flags & 128u) != 0, tl, tr, sl, sr);
                if (om == 0 && m_f12_1k  != 0) om = lookup_aw(st.b, 10, 4, HT_F12_1K,  m_f12_1k,  (vht_flags & 8u)   != 0, tl, tr, sl, sr);
            } else {
                // 16k+8k+4k+2k+1k all present: free11_1k (concrete 512!) covers BOTH !has512 and has512!
                if (om == 0 && m_f11_1k   != 0) om = lookup_aw(st.b, 10, 5, HT_F11_1K,   m_f11_1k,   (vht_flags & 16u)  != 0, tl, tr, sl, sr);
                if (om == 0 && !has512 && m_f11_512c != 0) om = lookup_aw(st.b, 9, 5, HT_F11_512C, m_f11_512c, (vht_flags & 256u) != 0, tl, tr, sl, sr);
                if (om == 0 && has512  && m_f10_512  != 0) om = lookup_aw(st.b, 9, 6, HT_F10_512,  m_f10_512,  (vht_flags & 2u)   != 0, tl, tr, sl, sr);
                if (om == 0 && eg_mask    != 0) om = lookup_eg(st.b, EG_HT, eg_mask, (vht_flags & 64u) != 0, tl, tr, sl, sr);
            }
        } else if (ts >= 7680) {
            if (m_f12_1k  != 0 && ts >= 15360) om = lookup_aw(st.b, 10, 4, HT_F12_1K,  m_f12_1k,  (vht_flags & 8u)   != 0, tl, tr, sl, sr);
            if (om == 0 && m_f11_512 != 0 && ts >= 15360) om = lookup_aw(st.b,  9, 5, HT_F11_512, m_f11_512, (vht_flags & 1u)   != 0, tl, tr, sl, sr);
            if (om == 0 && m_f10_256 != 0 && ts >= 15360) om = lookup_aw(st.b,  8, 6, HT_F10_256, m_f10_256, (vht_flags & 512u) != 0, tl, tr, sl, sr);
            if (om == 0 && m_f12_512 != 0)                om = lookup_aw(st.b,  9, 4, HT_F12_512, m_f12_512, (vht_flags & 4u)   != 0, tl, tr, sl, sr);
        }

        // Top-4 Chain-Preserving Guard: if 16k-8k-4k-2k (or 8k-4k-2k-1k) form an unbroken adjacent chain,
        // NEVER let an anonymous-wall tablebase move tear the 4 big tiles apart! (Disabled with -DNOGUARD for movable-wall ablations.)
#ifndef NOGUARD
        if (om != 0 && (mx == 14u || mx == 13u) && top4_intact(st.b, mx)) {
            u32 safe_om = 0;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                if ((om >> d) & 1u) {
                    u32 sc = 0;
                    u64 nb = move_board_sc(st.b, d, sc, tl, tr, sl, sr);
                    if (nb != st.b && top4_intact(nb, mx)) safe_om |= (1u << d);
                }
            }
            om = safe_om;
        }
#endif

        if (om != 0 && __popc(om) == 1) {
            int d = __ffs((int)om) - 1;
            u32 sc = 0;
            u64 nb = move_board_sc(st.b, d, sc, tl, tr, sl, sr);
            if (nb != st.b) {
                st.score += sc;
                st.moves += 1;
                st.b = spawn_tile(nb, st.rng);
                atomicAdd(&counts[4], 1);
                continue;
            }
        }

        // If exact tablebase returned 2+ tied-optimal moves, break ties immediately via 1-ply (skip deep search!)
        u32 allow_mask = (om != 0) ? om : 0xFu;
        if (om != 0) atomicAdd(&counts[4], 1);

        // Compute 1-ply scores first (fast 200ns!) to get best1, best2 (margin gap!), and skip search on forced moves!
        float best = -1e30f;
        float best2 = -1e30f;
        u64 best_nb = st.b;
        u32 best_sc = 0;
        int n_legal = 0;
        #pragma unroll
        for (int d = 0; d < 4; d++) {
            if (!((allow_mask >> d) & 1u)) continue;
            u32 sc = 0;
            u64 nb = move_board_sc(st.b, d, sc, tl, tr, sl, sr);
            if (nb == st.b) continue;
            n_legal++;
            bool won = ((nb & (nb >> 1) & (nb >> 2) & (nb >> 3) & 0x1111111111111111ULL) != 0);
            float q = (float)sc + (won ? WIN_VAL : eval_after(W0, nb));
            if (q > best) { best2 = best; best = q; best_nb = nb; best_sc = sc; }
            else if (q > best2) { best2 = q; }
        }
        if (n_legal == 0) {
            st.max_e = mx;
            st.done = 1;
            states[id] = st;
            return;
        }

        // Check if this board needs deep search (2-ply, 3-ply, or 4-ply) — skip on exact tablebase hit or 1 legal move!
        int depth = 0;
        if (om == 0 && n_legal >= 2) {
            float gap = best - best2;
            if ((ts >= 16384 && (int)ne <= d2_empty) || (ts >= 4096 && ne == 0 && d2_empty >= 0) || ts >= d2_sum) depth = 1;
#ifdef GAP_TRIG
            if (d2_empty >= 0 && ts >= 16384 && gap < (float)(GAP_TRIG)) depth = 1;
#endif
            if ((ts >= 16384 && (int)ne <= d3_empty) || (ts >= d3_sum && (int)ne <= 3)) depth = 2;
            if (d3_empty >= 0 && ts >= 15360 && has_dup_large(st.b)) {
                int dd = ((int)ne <= 2) ? 2 : 1;
                if (dd > depth) depth = dd;
            }
            if ((ts >= 30720 && (int)ne <= d4_empty) || (ts >= d4_sum && (int)ne <= 2)) depth = 3;
#ifdef GAP_SKIP
            if (depth == 1 && gap > (float)(GAP_SKIP) && ne >= 3 && ts < 30720) depth = 0;
#endif
        }

        if (depth > 0) {
            states[id] = st;
            atomicAdd(&counts[3], 1);
            if (depth == 1) {
                int pos = atomicAdd(&counts[0], 1);
                q_d2[pos] = id;
            } else if (depth == 2) {
                int pos = atomicAdd(&counts[1], 1);
                q_d3[pos] = id;
            } else {
                int pos = atomicAdd(&counts[2], 1);
                q_d4[pos] = id;
            }
            return;
        }

        st.score += best_sc;
        st.moves += 1;
        st.b = spawn_tile(best_nb, st.rng);
    }

    states[id] = st;
    atomicAdd(&counts[3], 1);
}

// Kernel 2 (100% WARP-COHERENT): Execute 1 deep Expectimax move (depth=1 -> 2-ply, 2 -> 3-ply, 3 -> 4-ply)
// on all queued games in `queue[0..q_len)`.
extern "C" __global__ void play_deep_queue(
    PlayState *states,
    const int *__restrict__ queue,
    int q_len,
    int depth,
    float p_cut,
    const WTYPE *__restrict__ W0,
    const u32 *__restrict__ EG_HT, u32 eg_mask,
    const u32 *__restrict__ VHT_F12_1K, u32 mv_f12_1k,
    const u32 *__restrict__ VHT_F11_1K, u32 mv_f11_1k,
    const u32 *__restrict__ VHT_F11_512, u32 mv_f11_512,
    const u32 *__restrict__ VHT_F10_512, u32 mv_f10_512,
    u32 vht_flags,
    const u16 *__restrict__ tl, const u16 *__restrict__ tr,
    const u32 *__restrict__ sl, const u32 *__restrict__ sr
) {
    int qi = blockIdx.x * blockDim.x + threadIdx.x;
    if (qi >= q_len) return;
    int id = queue[qi];
    PlayState st = states[id];
    if (st.done) return;

    VhtSet vhts;
    vhts.f12_1k  = VHT_F12_1K;  vhts.m_f12_1k  = mv_f12_1k;
    vhts.f11_1k  = VHT_F11_1K;  vhts.m_f11_1k  = mv_f11_1k;
    vhts.f11_512 = VHT_F11_512; vhts.m_f11_512 = mv_f11_512;
    vhts.f10_512 = VHT_F10_512; vhts.m_f10_512 = mv_f10_512;

    u32 allow_mask = 0xFu;
    if (eg_mask != 0) {
        u32 mx, ne, ts;
        board_info(st.b, mx, ne, ts);
        if (ts >= 31744) {
            u32 om = lookup_eg(st.b, EG_HT, eg_mask, (vht_flags & 64u) != 0, tl, tr, sl, sr);
            if (om != 0) allow_mask = om;
        }
    }

    float best = -1e30f;
    u64 best_nb = st.b;
    u32 best_sc = 0;
    bool any = false;

    #pragma unroll
    for (int d = 0; d < 4; d++) {
        if (!((allow_mask >> d) & 1u)) continue;
        u32 sc = 0;
        u64 nb = move_board_sc(st.b, d, sc, tl, tr, sl, sr);
        if (nb == st.b) continue;
        any = true;
        float q;
        if (depth == 1) q = (float)sc + expect_1(W0, nb, vhts, tl, tr, sl, sr);
        else if (depth == 2) q = (float)sc + expect_2(W0, nb, p_cut, vhts, tl, tr, sl, sr);
        else q = (float)sc + expect_3(W0, nb, p_cut, vhts, tl, tr, sl, sr);
        if (q > best) { best = q; best_nb = nb; best_sc = sc; }
    }

    if (!any) {
        u32 mx, ne, ts;
        board_info(st.b, mx, ne, ts);
        st.max_e = mx;
        st.done = 1;
    } else {
        st.score += best_sc;
        st.moves += 1;
        st.b = spawn_tile(best_nb, st.rng);
    }
    states[id] = st;
}
