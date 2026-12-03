#include "board.cuh"
#include "gdr1_device.cuh"

// Zero-header 1-cycle PTX FP16 -> FP32 conversion for NVRTC
__device__ __forceinline__ float f16_to_f32(u16 h) {
    float f;
    asm("cvt.f32.f16 %0, %1;" : "=f"(f) : "h"(h));
    return f;
}

#ifndef NP
#define NP 8
#endif
#ifndef POST_NP
#define POST_NP 8
#endif
#define TS 6
#ifndef STAGES
#define STAGES 6
#endif
#ifndef POST_STAGES
#define POST_STAGES 1
#endif

#ifdef HASHBITS
#define T6 (1ull << HASHBITS)
#define HMASK ((1u << HASHBITS) - 1u)
#else
#define T6 (1ull << 24)
#endif

#ifndef PATS
#define PATS { \
    0,1,2,4,5,6,   4,5,6,7,8,9,   0,1,2,3,4,5,   2,3,4,5,6,9, \
    0,1,2,5,9,10,  3,4,5,6,7,8,   1,3,4,5,6,7,   0,1,4,8,9,10 \
}
#endif
__constant__ int pats[NP * TS] = PATS;

__device__ __forceinline__ u64 flip_h(u64 b) {
    return ((b & 0x000F000F000F000FULL) << 12) | ((b & 0x000F000F000F000F0ULL) << 4) |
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

__device__ __forceinline__ bool has_two_15s(u64 b) {
    u64 m = b & (b >> 1) & (b >> 2) & (b >> 3) & 0x1111111111111111ULL;
    return __popcll(m) >= 2;
}

__device__ __forceinline__ u64 move_ext(u64 b, u32 hi, int dir, u32 &nhi, u32 &sc) {
    if (hi == 0u && !has_two_15s(b)) {
        nhi = 0u;
        return move_board(b, dir, sc, nullptr, nullptr);
    }
    u32 c[16];
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        c[i] = (u32)((b >> (4 * i)) & 0xFu) | (((hi >> i) & 1u) << 4);
    }
    u32 out[16];
    #pragma unroll
    for (int i = 0; i < 16; i++) out[i] = 0u;

    #pragma unroll
    for (int r = 0; r < 4; r++) {
        u32 line[4];
        #pragma unroll
        for (int j = 0; j < 4; j++) {
            int idx;
            if (dir == 0) idx = r * 4 + j;
            else if (dir == 1) idx = r * 4 + (3 - j);
            else if (dir == 2) idx = j * 4 + r;
            else idx = (3 - j) * 4 + r;
            line[j] = c[idx];
        }
        u32 res[4] = {0u, 0u, 0u, 0u};
        int n = 0;
        u32 pending = 0u;
        #pragma unroll
        for (int j = 0; j < 4; j++) {
            u32 v = line[j];
            if (v == 0u) continue;
            if (pending != 0u && pending == v) {
                u32 nv = v + 1u;
                res[n++] = nv;
                sc += (1u << nv);
                pending = 0u;
            } else {
                if (pending != 0u) res[n++] = pending;
                pending = v;
            }
        }
        if (pending != 0u) res[n++] = pending;
        #pragma unroll
        for (int j = 0; j < 4; j++) {
            int idx;
            if (dir == 0) idx = r * 4 + j;
            else if (dir == 1) idx = r * 4 + (3 - j);
            else if (dir == 2) idx = j * 4 + r;
            else idx = (3 - j) * 4 + r;
            out[idx] = res[j];
        }
    }
    u64 nb = 0ULL;
    u32 nh = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        nb |= ((u64)(out[i] & 0xFu)) << (4 * i);
        if (out[i] >= 16u) nh |= (1u << i);
    }
    nhi = nh;
    return nb;
}

__device__ __forceinline__ void board_info_ext(u64 b, u32 hi, u32 &max_e, u32 &ne, u32 &ts, u32 &present) {
    max_e = 0; ne = 0; ts = 0; present = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu) | (((hi >> i) & 1u) << 4);
        if (e > max_e) max_e = e;
        if (e == 0u) ne++;
        else {
            ts += (e < 20u) ? (1u << e) : (1u << 20);
            if (e < 32u) present |= (1u << e);
        }
    }
}

__device__ __forceinline__ u64 clamp_hi_to_15(u64 b, u32 hi) {
    if (hi == 0u) return b;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if ((hi >> i) & 1u) {
            b = (b & ~(0xFULL << (4 * i))) | (0xFULL << (4 * i));
        }
    }
    return b;
}

__device__ __forceinline__ int stage_of_pre(u64 b, u32 hi) {
#if STAGES == 1
    return 0;
#else
    u32 mx, ne, ts, pres;
    board_info_ext(b, hi, mx, ne, ts, pres);
    if (mx < 14u) return 0;
#ifdef POST32K_STAGE
    if (mx >= 15u) {
        u32 sub_ts = 0u;
        if (hi != 0u) {
            #pragma unroll
            for (int i = 0; i < 16; i++) {
                u32 e = (u32)((b >> (4 * i)) & 0xFu) | (((hi >> i) & 1u) << 4);
                if (e >= 16u) sub_ts += 32768u;
                else if (e > 0u) sub_ts += (1u << e);
            }
        } else {
            sub_ts = ts;
        }
        return (sub_ts >= 49152u) ? (STAGES - 1) : (STAGES - 2);
    }
#else
    if (mx > 14u) return 1;
#endif
#if defined(SUMSPLIT)
    {
        const u32 spl[] = {SUMSPLIT};
        int k = 0;
        #pragma unroll
        for (int i = 0; i < (int)(sizeof(spl) / sizeof(u32)); i++) k += (ts >= spl[i]);
#if defined(TIGHT)
        if (ne <= (u32)(TIGHT)) return 1 + ((int)(sizeof(spl) / sizeof(u32)) + 1) + k;
#endif
        if (k) return 1 + k;
    }
#endif
    return 1;
#endif
}

__device__ __forceinline__ int stage_of_post(u64 b, u32 hi) {
#if POST_STAGES == 1
    return 0;
#else
    u32 sub_ts = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu) | (((hi >> i) & 1u) << 4);
        if (e >= 16u) sub_ts += 32768u;
        else if (e > 0u) sub_ts += (1u << e);
    }
    return (sub_ts >= 49152u) ? (POST_STAGES - 1) : 0;
#endif
}

#ifdef FP32_WEIGHTS
#define WTYPE float
#else
#define WTYPE u16
#endif

__device__ __noinline__ float eval_table_np(const WTYPE *__restrict__ W0, int st, int np_use, u64 be, float scale) {
    const WTYPE *W = W0 + (size_t)st * (size_t)np_use * T6;
    u64 s[8];
    syms(be, s);
    float v = 0.0f;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u64 x = s[k];
        for (int p = 0; p < np_use; p++) {
            u32 idx = 0u;
            #pragma unroll
            for (int j = 0; j < TS; j++) idx |= (u32)((x >> (4 * pats[p * TS + j])) & 0xFu) << (4 * j);
#ifdef HASHBITS
            u32 h = ((idx * 2654435761u) ^ (idx >> 11)) & HMASK;
#else
            u32 h = idx;
#endif
#ifdef FP32_WEIGHTS
            v += __ldg(&W[(size_t)p * T6 + h]);
#else
            v += f16_to_f32(__ldg(&W[(size_t)p * T6 + h]));
#endif
        }
    }
    return v * scale;
}

__device__ __forceinline__ float eval_table(const WTYPE *__restrict__ W0, int st, u64 be, float scale) {
    return eval_table_np(W0, st, NP, be, scale);
}

__device__ __forceinline__ float death_val(int mode) {
    return 0.0f;
}

// Scale-invariant post-32K projection (zero empty-cell illusion!):
// Maps a 32K+/65K+ board into a 16K-anchored board so our strongest pre-32K 16x6 brain
// seamlessly drives 32K -> 48K -> 65,536 -> 131,072!
__device__ __forceinline__ u64 scale_shift_post32k(u64 b, u32 hi, u32 &n_high_out) {
    // Count how many 65K+ tiles exist, and check if 14 (16K) is present alongside 15+ (32K+)
    u32 present = 0u;
    u32 n_hi = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu) | (((hi >> i) & 1u) << 4);
        if (e >= 16u) n_hi++;
        if (e < 32u) present |= (1u << e);
    }
    n_high_out = n_hi;
    // Find highest missing exponent k <= 14 so we only shift tiles > k down by 1 (preserving small tile values!)
    // If 14 is absent (e.g. 32K + small tiles), k = 14 so ONLY 15+ shifts down to 14 (32K acts as 16K wall!).
    // If 14 is present (e.g. 32K + 16K + ...), k is the first gap below 14, compressing the top chain into 14,13,12,...!
    u32 k = 14u;
    while (k > 1u && ((present >> k) & 1u)) k--;
    u64 mapped = 0ULL;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu) | (((hi >> i) & 1u) << 4);
        if (e >= 16u) e = 15u;
        if (e > k) e -= 1u;
        if (e > 14u) e = 14u;
        mapped |= ((u64)e << (4 * i));
    }
    return mapped;
}

// Unified afterstate evaluator supporting:
//   mode 0 (PROB32K pre-16K):  exact dag_player.cu:1760 formula (V_s0 + phi_sum*1e-5 + 3.20)*0.05 in [1e-5, 0.25], or 0.25 + 0.75*P(32K) on creating 16K!
//   mode 1 (PROB32K 16K->32K): exact P(32K) in [1e-5, 1.0] (1.0f on creating 32K!)
//   mode 2 (PROB32K post-32K): scale-invariant projection into W_PRE (32K -> 65K -> 131K) + instant bonus for creating 65K/131K!
__device__ __forceinline__ float eval_move_val(
    const WTYPE *__restrict__ W_PRE, const WTYPE *__restrict__ W_POST,
    u64 nb, u32 nhi, u32 sc, int mode
) {
#ifdef WINK_MODE
    if (mode == 1) {
        if (nhi != 0u || ((nb & (nb >> 1) & (nb >> 2) & (nb >> 3) & 0x1111111111111111ULL) != 0ULL)) {
            return (float)sc + (float)(WINK_VAL);
        }
        int st = stage_of_pre(nb, 0u);
        return (float)sc + eval_table(W_PRE, st, nb, (float)(FP16_SCALE));
    } else if (mode == 0) {
        u32 mx = 0u;
        float phi_sum = 0.0f;
        #pragma unroll
        for (int i = 0; i < 16; i++) {
            u32 e = (u32)((nb >> (4 * i)) & 0xFu);
            if (e > mx) mx = e;
            if (e >= 2u) phi_sum += (float)((e - 1u) << e);
        }
        if (mx >= 14u) {
            int st = stage_of_pre(nb, 0u);
            float v1 = eval_table(W_PRE, st, nb, (float)(FP16_SCALE)) * (1.0f / ((float)(WINK_VAL) + 65408.0f));
            return 0.25f + 0.75f * fminf(1.0f, fmaxf(0.0f, v1));
        }
        float v0 = eval_table(W_PRE, 0, nb, (float)(FP16_SCALE));
        return fminf(0.25f, fmaxf(1e-5f, (v0 + phi_sum * 1.0e-5f + 3.20f) * 0.05f));
    } else {
        u32 n_hi = 0u;
        u64 bm = scale_shift_post32k(nb, nhi, n_hi);
        int st = stage_of_pre(bm, 0u);
        float v = eval_table(W_PRE, st, bm, (float)(FP16_SCALE));
        float sub_bonus = 0.0f;
        #pragma unroll
        for (int i = 0; i < 16; i++) {
            u32 e = (u32)((nb >> (4 * i)) & 0xFu) | (((nhi >> i) & 1u) << 4);
            if (e >= 16u) sub_bonus += (float)(1u << (e - 14u)) * 300000.0f;
            else if (e == 14u) sub_bonus += 80000.0f;
            else if (e == 13u) sub_bonus += 25000.0f;
        }
        return (float)sc + sub_bonus + v;
    }
#elif defined(PROB32K)
    if (mode == 1) {
        if (nhi != 0u || ((nb & (nb >> 1) & (nb >> 2) & (nb >> 3) & 0x1111111111111111ULL) != 0ULL)) {
            return 1.0f;
        }
        int st = stage_of_pre(nb, 0u);
        float p = eval_table(W_PRE, st, nb, (float)(FP16_SCALE));
        return fminf(0.9999f, fmaxf(1e-5f, p));
    } else if (mode == 0) {
        u32 mx = 0u;
        float phi_sum = 0.0f;
        #pragma unroll
        for (int i = 0; i < 16; i++) {
            u32 e = (u32)((nb >> (4 * i)) & 0xFu);
            if (e > mx) mx = e;
            if (e >= 2u) phi_sum += (float)((e - 1u) << e);
        }
        if (mx >= 14u) {
            int st = stage_of_pre(nb, 0u);
            float p = eval_table(W_PRE, st, nb, (float)(FP16_SCALE));
            return 0.25f + 0.75f * fminf(0.9999f, fmaxf(1e-5f, p));
        }
        float v0 = eval_table(W_PRE, 0, nb, (float)(FP16_SCALE));
        return fminf(0.25f, fmaxf(1e-5f, (v0 + phi_sum * 1.0e-5f + 3.20f) * 0.05f));
    } else {
        // Post-32K (32K -> 65K -> 131K):
        // Use scale-invariant projection into W_PRE (preserving every tile non-empty!) + huge bonus for 65K/131K tiles + merge score!
        u32 n_hi = 0u;
        u64 bm = scale_shift_post32k(nb, nhi, n_hi);
        int st = stage_of_pre(bm, 0u);
        float p = fminf(0.9999f, fmaxf(1e-5f, eval_table(W_PRE, st, bm, (float)(FP16_SCALE))));
        // Count tile sum of non-32K+ tiles so building 16K+8K+4K+2K next to 32K is strongly rewarded
        float sub_bonus = 0.0f;
        #pragma unroll
        for (int i = 0; i < 16; i++) {
            u32 e = (u32)((nb >> (4 * i)) & 0xFu) | (((nhi >> i) & 1u) << 4);
            if (e >= 16u) sub_bonus += (float)(1u << (e - 14u)) * 2.0f; // +8.0 for 65K, +16.0 for 131K!
            else if (e == 14u) sub_bonus += 0.35f;                     // +0.35 for building 16K next to 32K!
            else if (e == 13u) sub_bonus += 0.12f;                     // +0.12 for 8K
        }
        return sub_bonus + p + (float)sc * 1e-6f;
    }
#else
    int st = stage_of_pre(nb, nhi);
    u64 be = clamp_hi_to_15(nb, nhi);
    return (float)sc + eval_table(W_PRE, st, be, (float)(FP16_SCALE));
#endif
}

__device__ __forceinline__ float leaf_sc_weight(int mode) {
#ifdef WINK_MODE
    return (mode == 0) ? 0.0f : 1.0f;
#elif defined(PROB32K)
    if (mode < 2) return 0.0f;
    return 1e-6f;
#else
    return 1.0f;
#endif
}

// 10-nanosecond VHT2 exact endgame lookup (1.82B states in rg32k_full_m248_255.vht2)
__device__ __forceinline__ u64 vht2_mix64(u64 x) {
    x ^= x >> 30; x *= 0xBF58476D1CE4E5B9ULL;
    x ^= x >> 27; x *= 0x94D049BB133111EBULL;
    x ^= x >> 31;
    return x;
}

__device__ __noinline__ bool vht2_probe_state(
    const u32 *__restrict__ slots, u64 mask, u32 vht_minsum,
    u64 b, float &p_out, u32 &orig_mask_out
) {
    if (mask == 0ULL) return false;
    u32 mx = 0u, ts = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu);
        if (e > mx) mx = e;
        if (e) ts += (1u << e);
    }
    if (mx != 14u || ts < vht_minsum || ts > 33280u) return false;
    u64 s[8];
    syms(b, s);
    u64 cb = s[0];
    int best_k = 0;
    #pragma unroll
    for (int k = 1; k < 8; k++) {
        if (s[k] < cb) { cb = s[k]; best_k = k; }
    }
    u64 h = vht2_mix64(cb);
    u32 tag = (u32)((h >> 44) & 0xFFFFFu);
    if (tag == 0u) tag = 1u;
    u64 base = h & mask;
    u32 cmask = 0u;
    u32 q = 0u;
    bool hit = false;
    #pragma unroll
    for (int probe = 0; probe < 4; probe++) {
        u32 raw = __ldg(&slots[(base + (u64)probe) & mask]);
        if (raw == 0u) break;
        if ((raw & 0xFu) != 0u && ((raw >> 12) & 0xFFFFFu) == tag) {
            cmask = raw & 0xFu;
            q = (raw >> 4) & 0xFFu;
            hit = true;
            break;
        }
    }
    if (!hit) return false;
    if (q == 255u) p_out = 1.0f;
    else if (q == 0u) p_out = 0.0f;
    else { float d = (255.0f - (float)q) * (1.0f / 255.0f); p_out = 1.0f - d * d; }

    u64 opt_after[4];
    int n_opt = 0;
    #pragma unroll
    for (int cd = 0; cd < 4; cd++) {
        if ((cmask >> cd) & 1u) {
            u32 sc = 0u;
            u64 ca = move_board(cb, cd, sc, nullptr, nullptr);
            if (ca != cb) opt_after[n_opt++] = ca;
        }
    }
    u32 om = 0u;
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        u32 sc = 0u;
        u64 a = move_board(b, d, sc, nullptr, nullptr);
        if (a == b) continue;
        u64 as[8];
        syms(a, as);
        u64 ta = as[best_k];
        for (int i = 0; i < n_opt; i++) {
            if (ta == opt_after[i]) { om |= (1u << d); break; }
        }
    }
    orig_mask_out = om;
    return true;
}

__device__ __forceinline__ bool vht2_probe_prob(
    const u32 *__restrict__ slots, u64 mask, u32 vht_minsum,
    u64 b, float &p_out
) {
    if (mask == 0ULL) return false;
    u32 mx = 0u, ts = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu);
        if (e > mx) mx = e;
        if (e) ts += (1u << e);
    }
    if (mx != 14u || ts < vht_minsum || ts > 33280u) return false;
    u64 s[8];
    syms(b, s);
    u64 cb = s[0];
    #pragma unroll
    for (int k = 1; k < 8; k++) if (s[k] < cb) cb = s[k];
    u64 h = vht2_mix64(cb);
    u32 tag = (u32)((h >> 44) & 0xFFFFFu);
    if (tag == 0u) tag = 1u;
    u64 base = h & mask;
    #pragma unroll
    for (int probe = 0; probe < 4; probe++) {
        u32 raw = __ldg(&slots[(base + (u64)probe) & mask]);
        if (raw == 0u) return false;
        if ((raw & 0xFu) != 0u && ((raw >> 12) & 0xFFFFFu) == tag) {
            u32 q = (raw >> 4) & 0xFFu;
            if (q == 255u) p_out = 1.0f;
            else if (q == 0u) p_out = 0.0f;
            else { float d = (255.0f - (float)q) * (1.0f / 255.0f); p_out = 1.0f - d * d; }
            return true;
        }
    }
    return false;
}

__device__ __noinline__ float max_1ply_tt(
    const WTYPE *__restrict__ W_PRE, const WTYPE *__restrict__ W_POST,
    u64 b, u32 hi, int mode,
    const u32 *__restrict__ vht_slots, u64 vht_mask, u32 vht_minsum, float vht_scale,
    const Gdr1GpuMeta *__restrict__ gdr_metas, int n_gdr,
    u64 *tt_key, float *tt_val
) {
    u64 tk = 0ULL;
    u32 tslot = 0u;
    if (tt_key != nullptr && hi == 0u) {
        tk = b ^ 0x9E3779B97F4A7C15ULL;
        if (tk == 0ULL) tk = 1ULL;
        tslot = (u32)(vht2_mix64(tk) & 2047ULL);
        if (tt_key[tslot] == tk) return tt_val[tslot];
    }
    if (hi == 0u && mode == 1) {
        if (n_gdr > 0 && gdr_metas != nullptr) {
            for (int gi = 0; gi < n_gdr; gi++) {
                if (gdr_metas[gi].smin < 48000u) {
                    unsigned char qg = 0u;
                    if (gdr1_probe_q_u64(gdr_metas[gi], b, qg)) {
                        float pv;
                        if (qg == 255u) pv = 1.0f;
                        else if (qg == 0u) pv = 0.0f;
                        else { float d = (255.0f - (float)qg) * (1.0f / 255.0f); pv = 1.0f - d * d; }
                        float res = vht_scale * pv;
                        if (tt_key != nullptr) { tt_val[tslot] = res; __threadfence_block(); tt_key[tslot] = tk; }
                        return res;
                    }
                }
            }
        }
        if (vht_mask != 0ULL) {
            float pv = 0.0f;
            if (vht2_probe_prob(vht_slots, vht_mask, vht_minsum, b, pv)) {
                float res = vht_scale * pv;
                if (tt_key != nullptr) { tt_val[tslot] = res; __threadfence_block(); tt_key[tslot] = tk; }
                return res;
            }
        }
    } else if (hi == 0u && mode == 2 && n_gdr > 0 && gdr_metas != nullptr) {
        for (int gi = 0; gi < n_gdr; gi++) {
            if (gdr_metas[gi].smin >= 48000u) {
                unsigned char qg = 0u;
                if (gdr1_probe_q_u64(gdr_metas[gi], b, qg)) {
                    float pv;
                    if (qg == 255u) pv = 1.0f;
                    else if (qg == 0u) pv = 0.0f;
                    else { float d = (255.0f - (float)qg) * (1.0f / 255.0f); pv = 1.0f - d * d; }
#ifdef WINK_MODE
                    float res = (float)(WINK_VAL) * 4.0f * pv;
#else
                    float res = 8.0f * pv;
#endif
                    if (tt_key != nullptr) { tt_val[tslot] = res; __threadfence_block(); tt_key[tslot] = tk; }
                    return res;
                }
            }
        }
    }
    float best = -1e30f;
    bool any = false;
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        u32 sc = 0u, nhi = 0u;
        u64 nb = move_ext(b, hi, d, nhi, sc);
        if (nb == b && nhi == hi) continue;
        any = true;
        float v = eval_move_val(W_PRE, W_POST, nb, nhi, sc, mode);
        if (v > best) best = v;
    }
    float res = any ? best : death_val(mode);
    if (tt_key != nullptr && hi == 0u) {
        tt_val[tslot] = res;
        __threadfence_block();
        tt_key[tslot] = tk;
    }
    return res;
}

__device__ __noinline__ float expect_1(
    const WTYPE *__restrict__ W_PRE, const WTYPE *__restrict__ W_POST,
    u64 a, u32 hi, int mode,
    const u32 *__restrict__ vht_slots, u64 vht_mask, u32 vht_minsum, float vht_scale,
    const Gdr1GpuMeta *__restrict__ gdr_metas, int n_gdr,
    u64 *tt_key, float *tt_val
) {
#ifdef WINK_MODE
    if (mode == 1 && (hi != 0u || ((a & (a >> 1) & (a >> 2) & (a >> 3) & 0x1111111111111111ULL) != 0ULL))) {
        return (float)(WINK_VAL);
    }
#elif defined(PROB32K)
    if (mode == 1 && (hi != 0u || ((a & (a >> 1) & (a >> 2) & (a >> 3) & 0x1111111111111111ULL) != 0ULL))) {
        return 1.0f;
    }
#endif
    u64 tk = 0ULL;
    u32 tslot = 0u;
    if (tt_key != nullptr && hi == 0u) {
        tk = a ^ 0x517CC1B727220A95ULL;
        if (tk == 0ULL) tk = 2ULL;
        tslot = (u32)(vht2_mix64(tk) & 2047ULL);
        if (tt_key[tslot] == tk) return tt_val[tslot];
    }
    int ne = 0;
    int emp[16];
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if ((((a >> (4 * i)) & 0xFu) == 0u) && (((hi >> i) & 1u) == 0u)) emp[ne++] = i;
    }
    if (ne == 0) return death_val(mode);
    float inv_ne = 1.0f / (float)ne;
    float p2 = 0.9f * inv_ne, p4 = 0.1f * inv_ne, sum = 0.0f;
    for (int k = 0; k < ne; k++) {
        int c = emp[k];
        sum += p2 * max_1ply_tt(W_PRE, W_POST, a | (1ULL << (4 * c)), hi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, tt_key, tt_val);
        sum += p4 * max_1ply_tt(W_PRE, W_POST, a | (2ULL << (4 * c)), hi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, tt_key, tt_val);
    }
    if (tt_key != nullptr && hi == 0u) {
        tt_val[tslot] = sum;
        __threadfence_block();
        tt_key[tslot] = tk;
    }
    return sum;
}

// Risk-Prioritized Chance Expansion (Cohen-Solal & Cazenave) + Shared-Memory TT!
__device__ __noinline__ float expect_2(
    const WTYPE *__restrict__ W_PRE, const WTYPE *__restrict__ W_POST,
    u64 a, u32 hi, int mode, float p_cut,
    const u32 *__restrict__ vht_slots, u64 vht_mask, u32 vht_minsum, float vht_scale,
    const Gdr1GpuMeta *__restrict__ gdr_metas, int n_gdr,
    u64 *tt_key, float *tt_val
) {
#ifdef WINK_MODE
    if (mode == 1 && (hi != 0u || ((a & (a >> 1) & (a >> 2) & (a >> 3) & 0x1111111111111111ULL) != 0ULL))) {
        return (float)(WINK_VAL);
    }
#elif defined(PROB32K)
    if (mode == 1 && (hi != 0u || ((a & (a >> 1) & (a >> 2) & (a >> 3) & 0x1111111111111111ULL) != 0ULL))) {
        return 1.0f;
    }
#endif
    int ne = 0;
    int emp[16];
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if ((((a >> (4 * i)) & 0xFu) == 0u) && (((hi >> i) & 1u) == 0u)) emp[ne++] = i;
    }
    if (ne == 0) return death_val(mode);
    float inv_ne = 1.0f / (float)ne;
    float p2 = 0.9f * inv_ne, p4 = 0.1f * inv_ne, sum = 0.0f;
    float sw = leaf_sc_weight(mode);
    // Cheap 1-ply screening (TT-accelerated!) to detect dangerous/killer spawns
    float v1_2[16], v1_4[16];
    float v_max = -1e30f;
    for (int k = 0; k < ne; k++) {
        int c = emp[k];
        v1_2[k] = max_1ply_tt(W_PRE, W_POST, a | (1ULL << (4 * c)), hi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, tt_key, tt_val);
        if (v1_2[k] > v_max) v_max = v1_2[k];
        v1_4[k] = max_1ply_tt(W_PRE, W_POST, a | (2ULL << (4 * c)), hi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, tt_key, tt_val);
        if (v1_4[k] > v_max) v_max = v1_4[k];
    }
    float risk_drop =
#ifdef WINK_MODE
        (mode == 1) ? 45000.0f : ((mode == 0) ? 0.04f : 80000.0f);
#else
        (mode == 1) ? 0.12f : ((mode == 0) ? 0.04f : 0.25f);
#endif
    float danger_thresh = v_max - risk_drop;
    for (int k = 0; k < ne; k++) {
        int c = emp[k];
        float v2 = v1_2[k];
        if (p2 >= p_cut || v2 < danger_thresh) {
            u64 b2 = a | (1ULL << (4 * c));
            float best = -1e30f; bool any = false;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                u32 sc = 0u, nhi = 0u;
                u64 nb = move_ext(b2, hi, d, nhi, sc);
                if (nb == b2 && nhi == hi) continue;
                any = true;
                float q = (float)sc * sw + expect_1(W_PRE, W_POST, nb, nhi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, tt_key, tt_val);
                if (q > best) best = q;
            }
            v2 = any ? best : death_val(mode);
        }
        sum += p2 * v2;

        float v4 = v1_4[k];
        if (p4 >= p_cut || v4 < danger_thresh) {
            u64 b4 = a | (2ULL << (4 * c));
            float best = -1e30f; bool any = false;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                u32 sc = 0u, nhi = 0u;
                u64 nb = move_ext(b4, hi, d, nhi, sc);
                if (nb == b4 && nhi == hi) continue;
                any = true;
                float q = (float)sc * sw + expect_1(W_PRE, W_POST, nb, nhi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, tt_key, tt_val);
                if (q > best) best = q;
            }
            v4 = any ? best : death_val(mode);
        }
        sum += p4 * v4;
    }
    return sum;
}

__device__ __noinline__ float expect_3(
    const WTYPE *__restrict__ W_PRE, const WTYPE *__restrict__ W_POST,
    u64 a, u32 hi, int mode, float p_cut,
    const u32 *__restrict__ vht_slots, u64 vht_mask, u32 vht_minsum, float vht_scale,
    const Gdr1GpuMeta *__restrict__ gdr_metas, int n_gdr,
    u64 *tt_key, float *tt_val
) {
#ifdef WINK_MODE
    if (mode == 1 && (hi != 0u || ((a & (a >> 1) & (a >> 2) & (a >> 3) & 0x1111111111111111ULL) != 0ULL))) {
        return (float)(WINK_VAL);
    }
#elif defined(PROB32K)
    if (mode == 1 && (hi != 0u || ((a & (a >> 1) & (a >> 2) & (a >> 3) & 0x1111111111111111ULL) != 0ULL))) {
        return 1.0f;
    }
#endif
    int ne = 0;
    int emp[16];
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if ((((a >> (4 * i)) & 0xFu) == 0u) && (((hi >> i) & 1u) == 0u)) emp[ne++] = i;
    }
    if (ne == 0) return death_val(mode);
    float inv_ne = 1.0f / (float)ne;
    float p2 = 0.9f * inv_ne, p4 = 0.1f * inv_ne, sum = 0.0f;
    float sw = leaf_sc_weight(mode);
    for (int k = 0; k < ne; k++) {
        int c = emp[k];
        u64 b2 = a | (1ULL << (4 * c));
        float v2;
        if (p2 < p_cut) {
            v2 = max_1ply_tt(W_PRE, W_POST, b2, hi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, tt_key, tt_val);
        } else {
            float best = -1e30f; bool any = false;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                u32 sc = 0u, nhi = 0u;
                u64 nb = move_ext(b2, hi, d, nhi, sc);
                if (nb == b2 && nhi == hi) continue;
                any = true;
                float q = (float)sc * sw + expect_2(W_PRE, W_POST, nb, nhi, mode, p_cut / p2, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, tt_key, tt_val);
                if (q > best) best = q;
            }
            v2 = any ? best : death_val(mode);
        }
        sum += p2 * v2;

        u64 b4 = a | (2ULL << (4 * c));
        float v4;
        if (p4 < p_cut) {
            v4 = max_1ply_tt(W_PRE, W_POST, b4, hi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, tt_key, tt_val);
        } else {
            float best = -1e30f; bool any = false;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                u32 sc = 0u, nhi = 0u;
                u64 nb = move_ext(b4, hi, d, nhi, sc);
                if (nb == b4 && nhi == hi) continue;
                any = true;
                float q = (float)sc * sw + expect_2(W_PRE, W_POST, nb, nhi, mode, p_cut / p4, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, tt_key, tt_val);
                if (q > best) best = q;
            }
            v4 = any ? best : death_val(mode);
        }
        sum += p4 * v4;
    }
    return sum;
}

__device__ __forceinline__ u64 spawn_tile_ext(u64 b, u32 hi, u64 &rs) {
    if (hi == 0u) return spawn_tile(b, rs);
    int emp[16];
    int n = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if ((((b >> (4 * i)) & 0xFu) == 0u) && (((hi >> i) & 1u) == 0u)) emp[n++] = i;
    }
    if (n == 0) return b;
    u64 r = rng_next(rs);
    u32 k = (u32)(((r >> 32) * (u32)n) >> 32);
    int cell = emp[k];
    u64 tile = ((r & 0xFFFFu) < 6554u) ? 2ULL : 1ULL;
    return b | (tile << (4 * cell));
}

struct PlayState {
    u64 b;
    u64 rng;
    u32 hi_mask;
    u32 score;
    u32 moves;
    u32 done;
    u32 max_e;
    u32 dumped32k;
};

__device__ __forceinline__ int mode_of(u32 mx) {
#if defined(PROB32K) || defined(WINK_MODE)
    if (mx < 14u) return 0;
    if (mx == 14u) return 1;
    return 2;
#else
    return 2;
#endif
}

// Kernel 1 (ZERO PING-PONG): Runs up to `fast_steps` 1-ply / VHT2 moves per launch on GPU.
extern "C" __global__ void play_fast_and_queue(
    PlayState *states,
    const WTYPE *__restrict__ W_PRE,
    const WTYPE *__restrict__ W_POST,
    const u32 *__restrict__ vht_slots, u64 vht_mask, u32 vht_minsum, float vht_scale,
    const Gdr1GpuMeta *__restrict__ gdr_metas, int n_gdr,
    int n_games,
    int fast_steps,
    int d2_empty, int d3_empty, int d4_empty,
    u32 d2_sum, u32 d3_sum, u32 d4_sum,
    int *q_d2, int *q_d3, int *q_d4,
    int *counts, // [0]=d2, [1]=d3, [2]=d4, [3]=alive, [4]=vht_hits, [5]=dumped32k_cnt
    unsigned char *move_log, u32 max_moves,
    u64 *dump32k_buf, u32 dump32k_cap, u32 dump_exp
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= n_games) return;
    PlayState st = states[id];
    if (st.done) return;

    for (int step = 0; step < fast_steps; step++) {
        u32 mx, ne, ts, pres;
        board_info_ext(st.b, st.hi_mask, mx, ne, ts, pres);
        if (mx > st.max_e) st.max_e = mx;

        if (mx >= dump_exp && st.dumped32k == 0u && dump32k_buf != nullptr && st.hi_mask == 0u) {
            st.dumped32k = 1u;
            u32 pos = (u32)atomicAdd(&counts[5], 1);
            if (pos < dump32k_cap) dump32k_buf[pos] = st.b;
        }

        int mode = mode_of(mx);

        // 10-ns Exact VHT2 Endgame Lookup (1.82B states)
        u32 allow_mask = 0xFu;
        bool vht_hit = false;
        if (vht_mask != 0ULL && st.hi_mask == 0u && mx == 14u && ts >= vht_minsum) {
            float pv = 0.0f;
            u32 om = 0u;
            if (vht2_probe_state(vht_slots, vht_mask, vht_minsum, st.b, pv, om) && om != 0u) {
                vht_hit = true;
                allow_mask = om;
                atomicAdd(&counts[4], 1);
                if (__popc(om) == 1) {
                    int d = __ffs((int)om) - 1;
                    u32 sc = 0u, nhi = 0u;
                    u64 nb = move_ext(st.b, st.hi_mask, d, nhi, sc);
                    if (nb != st.b || nhi != st.hi_mask) {
                        if (move_log && st.moves < max_moves) move_log[(size_t)id * max_moves + st.moves] = (unsigned char)d;
                        st.score += sc;
                        st.moves += 1;
                        st.hi_mask = nhi;
                        st.b = spawn_tile_ext(nb, nhi, st.rng);
                        continue;
                    }
                }
            }
        }

        // Root-level exact GDR1 1-ply expectation solve when inside exact 27.4B tablebase window!
        if (!vht_hit && st.hi_mask == 0u && n_gdr > 0 && gdr_metas != nullptr &&
            ((mx == 14u && ts >= 32256u) || (mx == 15u && ts >= 64512u))) {
            // Check if current state hits any GDR1 table; if so, evaluate all legal moves via exact GDR1 expect_1!
            bool in_gdr = false;
            for (int gi = 0; gi < n_gdr; gi++) {
                unsigned char qg = 0u;
                if (gdr1_probe_q_u64(gdr_metas[gi], st.b, qg)) { in_gdr = true; break; }
            }
            if (in_gdr) {
                float gbest = -1e30f;
                int gbest_d = -1;
                u64 gbest_nb = st.b;
                u32 gbest_nhi = st.hi_mask, gbest_sc = 0u;
                #pragma unroll
                for (int d = 0; d < 4; d++) {
                    u32 sc = 0u, nhi = 0u;
                    u64 nb = move_ext(st.b, st.hi_mask, d, nhi, sc);
                    if (nb == st.b && nhi == st.hi_mask) continue;
                    float q = expect_1(W_PRE, W_POST, nb, nhi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, nullptr, nullptr);
                    if (q > gbest) { gbest = q; gbest_d = d; gbest_nb = nb; gbest_nhi = nhi; gbest_sc = sc; }
                }
                if (gbest_d >= 0) {
                    if (move_log && st.moves < max_moves) move_log[(size_t)id * max_moves + st.moves] = (unsigned char)gbest_d;
                    st.score += gbest_sc;
                    st.moves += 1;
                    st.hi_mask = gbest_nhi;
                    st.b = spawn_tile_ext(gbest_nb, gbest_nhi, st.rng);
                    atomicAdd(&counts[4], 1);
                    continue;
                }
            }
        }

        // Fast 1-ply evaluation
        float best = -1e30f;
        u64 best_nb = st.b;
        u32 best_nhi = st.hi_mask;
        u32 best_sc = 0u;
        int best_d = -1;
        int n_legal = 0;
        #pragma unroll
        for (int d = 0; d < 4; d++) {
            if (!((allow_mask >> d) & 1u)) continue;
            u32 sc = 0u, nhi = 0u;
            u64 nb = move_ext(st.b, st.hi_mask, d, nhi, sc);
            if (nb == st.b && nhi == st.hi_mask) continue;
            n_legal++;
            float q = eval_move_val(W_PRE, W_POST, nb, nhi, sc, mode);
            if (q > best) { best = q; best_nb = nb; best_nhi = nhi; best_sc = sc; best_d = d; }
        }
        if (n_legal == 0) {
            st.done = 1;
            states[id] = st;
            return;
        }

        int depth = 0;
        if (!vht_hit && n_legal >= 2) {
            if ((ts >= 4096u && (int)ne <= d2_empty) || ts >= d2_sum) depth = 1;
            if ((ts >= 8192u && (int)ne <= d3_empty) || (ts >= d3_sum && (int)ne <= 5)) depth = 2;
            bool in_endgame_d4 = ((ts >= d4_sum && ts < 32768u) || (ts >= 63488u && ts < 65536u));
            if ((ts >= 16384u && (int)ne <= d4_empty) || (in_endgame_d4 && (int)ne <= 3)) depth = 3;
        }

        if (depth > 0) {
            states[id] = st;
            atomicAdd(&counts[3], 1);
            if (depth == 1) { int pos = atomicAdd(&counts[0], 1); q_d2[pos] = id; }
            else if (depth == 2) { int pos = atomicAdd(&counts[1], 1); q_d3[pos] = id; }
            else { int pos = atomicAdd(&counts[2], 1); q_d4[pos] = id; }
            return;
        }

        if (move_log && st.moves < max_moves) move_log[(size_t)id * max_moves + st.moves] = (unsigned char)best_d;
        st.score += best_sc;
        st.moves += 1;
        st.hi_mask = best_nhi;
        st.b = spawn_tile_ext(best_nb, best_nhi, st.rng);
    }

    states[id] = st;
    atomicAdd(&counts[3], 1);
}

// Kernel 2 (128-THREAD BLOCK-COOPERATIVE DEEP EXPECTIMAX)
extern "C" __global__ void play_deep_queue_coop(
    PlayState *states,
    const int *__restrict__ queue,
    int q_len,
    int depth, // 1=2-ply, 2=3-ply, 3=4-ply
    float p_cut,
    const WTYPE *__restrict__ W_PRE,
    const WTYPE *__restrict__ W_POST,
    const u32 *__restrict__ vht_slots, u64 vht_mask, u32 vht_minsum, float vht_scale,
    const Gdr1GpuMeta *__restrict__ gdr_metas, int n_gdr,
    unsigned char *move_log, u32 max_moves
) {
    int qi = blockIdx.x;
    if (qi >= q_len) return;
    int id = queue[qi];
    PlayState st = states[id];
    if (st.done) return;

    u32 rmx, rne, rts, rpres;
    board_info_ext(st.b, st.hi_mask, rmx, rne, rts, rpres);
    int mode = mode_of(rmx);
    float sw = leaf_sc_weight(mode);

    int d = threadIdx.x >> 5;
    int lane = threadIdx.x & 31;

    __shared__ float sh_q[4];
    __shared__ u64 sh_nb[4];
    __shared__ u32 sh_nhi[4];
    __shared__ u32 sh_sc[4];
    __shared__ int sh_leg[4];
    u64 *use_tk = nullptr;
    float *use_tv = nullptr;

    u32 sc = 0u, nhi = 0u;
    u64 nb = move_ext(st.b, st.hi_mask, d, nhi, sc);
    bool legal = (nb != st.b || nhi != st.hi_mask);

    float val = 0.0f;
    if (legal) {
#ifdef WINK_MODE
        bool instant_win = (mode == 1) && (nhi != 0u || ((nb & (nb >> 1) & (nb >> 2) & (nb >> 3) & 0x1111111111111111ULL) != 0ULL));
        if (instant_win) {
            val = (lane == 0) ? (float)(WINK_VAL) : 0.0f;
        } else
#elif defined(PROB32K)
        bool instant_win = (mode == 1) && (nhi != 0u || ((nb & (nb >> 1) & (nb >> 2) & (nb >> 3) & 0x1111111111111111ULL) != 0ULL));
        if (instant_win) {
            val = (lane == 0) ? 1.0f : 0.0f;
        } else
#endif
        {
            int emp[16];
            int ne = 0;
            #pragma unroll
            for (int i = 0; i < 16; i++) {
                if ((((nb >> (4 * i)) & 0xFu) == 0u) && (((nhi >> i) & 1u) == 0u)) emp[ne++] = i;
            }
            int k = lane >> 1;
            int is4 = lane & 1;
            if (k < ne) {
                int cell = emp[k];
                float prob = (is4 ? 0.1f : 0.9f) / (float)ne;
                u64 b_sp = nb | ((is4 ? 2ULL : 1ULL) << (4 * cell));
                float sv = 0.0f;
                if (depth == 1) {
                    sv = max_1ply_tt(W_PRE, W_POST, b_sp, nhi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, nullptr, nullptr);
                } else if (depth == 2) {
                    if (prob < p_cut) {
                        sv = max_1ply_tt(W_PRE, W_POST, b_sp, nhi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, use_tk, use_tv);
                    } else {
                        float best = -1e30f; bool any = false;
                        #pragma unroll
                        for (int d2 = 0; d2 < 4; d2++) {
                            u32 sc2 = 0u, nhi2 = 0u;
                            u64 nb2 = move_ext(b_sp, nhi, d2, nhi2, sc2);
                            if (nb2 == b_sp && nhi2 == nhi) continue;
                            any = true;
                            float q2 = (float)sc2 * sw + expect_1(W_PRE, W_POST, nb2, nhi2, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, use_tk, use_tv);
                            if (q2 > best) best = q2;
                        }
                        sv = any ? best : death_val(mode);
                    }
                } else if (depth == 3) {
                    if (prob < p_cut) {
                        sv = max_1ply_tt(W_PRE, W_POST, b_sp, nhi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, use_tk, use_tv);
                    } else {
                        float best = -1e30f; bool any = false;
                        #pragma unroll
                        for (int d2 = 0; d2 < 4; d2++) {
                            u32 sc2 = 0u, nhi2 = 0u;
                            u64 nb2 = move_ext(b_sp, nhi, d2, nhi2, sc2);
                            if (nb2 == b_sp && nhi2 == nhi) continue;
                            any = true;
                            float q2 = (float)sc2 * sw + expect_2(W_PRE, W_POST, nb2, nhi2, mode, p_cut / prob, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, use_tk, use_tv);
                            if (q2 > best) best = q2;
                        }
                        sv = any ? best : death_val(mode);
                    }
                } else {
                    if (prob < p_cut) {
                        sv = max_1ply_tt(W_PRE, W_POST, b_sp, nhi, mode, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, use_tk, use_tv);
                    } else {
                        float best = -1e30f; bool any = false;
                        #pragma unroll
                        for (int d2 = 0; d2 < 4; d2++) {
                            u32 sc2 = 0u, nhi2 = 0u;
                            u64 nb2 = move_ext(b_sp, nhi, d2, nhi2, sc2);
                            if (nb2 == b_sp && nhi2 == nhi) continue;
                            any = true;
                            float q2 = (float)sc2 * sw + expect_3(W_PRE, W_POST, nb2, nhi2, mode, p_cut / prob, vht_slots, vht_mask, vht_minsum, vht_scale, gdr_metas, n_gdr, use_tk, use_tv);
                            if (q2 > best) best = q2;
                        }
                        sv = any ? best : death_val(mode);
                    }
                }
                val = prob * sv;
            }
            #pragma unroll
            for (int off = 16; off > 0; off >>= 1) {
                val += __shfl_down_sync(0xFFFFFFFFu, val, off);
            }
        }
    }

    if (lane == 0) {
        sh_leg[d] = legal ? 1 : 0;
        sh_q[d] = (float)sc * sw + val;
        sh_nb[d] = nb;
        sh_nhi[d] = nhi;
        sh_sc[d] = sc;
    }
    __syncthreads();

    if (threadIdx.x == 0) {
        float best = -1e30f;
        int best_d = -1;
        #pragma unroll
        for (int i = 0; i < 4; i++) {
            if (sh_leg[i] && sh_q[i] > best) { best = sh_q[i]; best_d = i; }
        }
        if (best_d < 0) {
            if (rmx > st.max_e) st.max_e = rmx;
            st.done = 1;
        } else {
            if (move_log && st.moves < max_moves) move_log[(size_t)id * max_moves + st.moves] = (unsigned char)best_d;
            st.score += sh_sc[best_d];
            st.moves += 1;
            st.hi_mask = sh_nhi[best_d];
            st.b = spawn_tile_ext(sh_nb[best_d], sh_nhi[best_d], st.rng);
            u32 mx, ne, ts, pres;
            board_info_ext(st.b, st.hi_mask, mx, ne, ts, pres);
            if (mx > st.max_e) st.max_e = mx;
        }
        states[id] = st;
    }
}
