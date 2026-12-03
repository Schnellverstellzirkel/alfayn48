#include "board.cuh"
#ifdef VHT2_BOUNDARY
#include "gdr1_device.cuh"
#endif
// TD(0) afterstate learning of an n-tuple network, one game per thread, Hogwild updates on shared weights.
// Network: 4 base 6-tuples x 8 board symmetries = 32 features; value = sum of their weights.
#ifndef TS
#define TS 6
#endif
#ifdef HASHBITS
#define T6 (1ull << HASHBITS)
#else
#define T6 (1ull << (4 * TS))   // 16^TS entries per tuple
#endif

__device__ __forceinline__ u64 flip_h(u64 b) {
    return ((b & 0x000F000F000F000FULL) << 12) | ((b & 0x00F000F000F000F0ULL) << 4) |
           ((b & 0x0F000F000F000F00ULL) >> 4) | ((b & 0xF000F000F000F000ULL) >> 12);
}
__device__ __forceinline__ u64 flip_v(u64 b) {
    return (b << 48) | ((b << 16) & 0x0000FFFF00000000ULL) | ((b >> 16) & 0x00000000FFFF0000ULL) | (b >> 48);
}
#ifndef NP
#define NP 4
#define PATS {0,1,2,3,4,5, 4,5,6,7,8,9, 0,1,2,4,5,6, 4,5,6,8,9,10}
#endif
#ifndef NP6
#define NP6 NP
#endif
__constant__ int pats[NP6 * TS] = PATS;
#ifdef HAS_REL8
// 4 Zero-Collision Multi-Resolution 3-Bit Relative 8-Tuples (8^8 == 2^24 == T6!):
//   r=0: Top 2x4  {0,1,2,3,4,5,6,7}, shift=0 (ref=M:   {0, <=M-6, M-5, M-4, M-3, M-2, M-1, M})
//   r=1: Top 2x4  {0,1,2,3,4,5,6,7}, shift=3 (ref=M-3: {0, <=M-9, M-8, M-7, M-6, M-5, M-4, >=M-3})
//   r=2: Mid 2x4  {4,5,6,7,8,9,a,b}, shift=3 (ref=M-3: {0, <=M-9, M-8, M-7, M-6, M-5, M-4, >=M-3})
//   r=3: L-Anchor {0,1,2,3,4,5,8,9}, shift=0 (ref=M:   {0, <=M-6, M-5, M-4, M-3, M-2, M-1, M})
__constant__ int r8_pats[4][8] = {
    {0, 1, 2, 3, 4, 5, 6, 7},
    {0, 1, 2, 3, 4, 5, 6, 7},
    {4, 5, 6, 7, 8, 9, 10, 11},
    {0, 1, 2, 3, 4, 5, 8, 9}
};
__constant__ u32 r8_shifts[4] = {0u, 3u, 3u, 0u};
__device__ __forceinline__ u32 rel3_bucket_d(u32 e, u32 ref) {
    if (e == 0u) return 0u;
    if (e >= ref) return 7u;
    u32 d = ref - e;
    return (d >= 6u) ? 1u : (7u - d);
}
__device__ __forceinline__ u32 pack8x3_u32(u32 x) {
    // SWAR bit-pack: 8 4-bit nibbles (each in 0..7, MSB=0) -> 24-bit 8x3-bit index in 6 ALU ops.
    x = (x & 0x07070707u) | ((x & 0x70707070u) >> 1);
    x = (x & 0x003F003Fu) | ((x & 0x3F003F00u) >> 2);
    u32 i = (x & 0x00000FFFu) | ((x & 0x0FFF0000u) >> 4);
#ifdef HASHBITS
    u32 h = (i * 2654435761u) ^ (i >> 11);
    return h & ((1u << HASHBITS) - 1u);
#else
    return i;
#endif
}
__device__ __forceinline__ void quantize_rel8_boards(u64 b, u64 &bq0, u64 &bq3) {
    u32 mx = 6u;
    #pragma unroll
    for (int c = 0; c < 16; c++) {
        u32 e = (u32)((b >> (4 * c)) & 0xFu);
        if (e > mx) mx = e;
    }
    if (mx > 14u) mx = 14u;
    u32 ref0 = mx;
    u32 ref3 = (mx > 3u) ? (mx - 3u) : 6u;
    if (ref3 < 6u) ref3 = 6u;
    u64 q0 = 0ULL, q3 = 0ULL;
    #pragma unroll
    for (int c = 0; c < 16; c++) {
        u32 e = (u32)((b >> (4 * c)) & 0xFu);
        if (e > 14u) e = 14u;
        q0 |= (u64)rel3_bucket_d(e, ref0) << (4 * c);
        q3 |= (u64)rel3_bucket_d(e, ref3) << (4 * c);
    }
    bq0 = q0;
    bq3 = q3;
}
__device__ __forceinline__ u32 idx_r8_swar(u64 q0, u64 q3, int r) {
    u32 w;
    if (r == 0) w = (u32)q0;
    else if (r == 1) w = (u32)q3;
    else if (r == 2) w = (u32)(q3 >> 16);
    else w = (u32)(q0 & 0x00FFFFFFULL) | ((u32)((q0 >> 32) & 0xFFULL) << 24);
    return pack8x3_u32(w);
}
__device__ __forceinline__ u32 idx_one_r8(u64 x, int r, u32 mx) {
    u32 sh = r8_shifts[r];
    u32 ref = (mx > sh) ? (mx - sh) : 6u;
    if (ref < 6u) ref = 6u;
    u32 i = 0u;
    #pragma unroll
    for (int j = 0; j < 8; j++) {
        u32 e = (u32)((x >> (4 * r8_pats[r][j])) & 0xFu);
        if (e > 14u) e = 14u;
        i |= rel3_bucket_d(e, ref) << (3 * j);
    }
#ifdef HASHBITS
    u32 h = (i * 2654435761u) ^ (i >> 11);
    return h & ((1u << HASHBITS) - 1u);
#else
    return i;
#endif
}
#endif
__device__ __forceinline__ u32 idx_one_6(u64 x, int p) {
    u32 i = 0u;
    #pragma unroll
    for (int j = 0; j < TS; j++) i |= (u32)((x >> (4 * pats[p * TS + j])) & 0xF) << (4 * j);
#ifdef HASHBITS
    u32 h = (i * 2654435761u) ^ (i >> 11);
    return h & ((1u << HASHBITS) - 1u);
#elif defined(IDXMASK)
    return i & IDXMASK;
#else
    return i;
#endif
}
// the NP tuple indices of one oriented board
__device__ __forceinline__ void idx4(u64 x, u32 *o) {
    #pragma unroll
    for (int p = 0; p < NP6; p++) o[p] = idx_one_6(x, p);
#ifdef HAS_REL8
    u32 mx = 6u;
    #pragma unroll
    for (int c = 0; c < 16; c++) {
        u32 e = (u32)((x >> (4 * c)) & 0xFu);
        if (e > mx) mx = e;
    }
    if (mx > 14u) mx = 14u;
    #pragma unroll
    for (int r = 0; r < 4; r++) o[NP6 + r] = idx_one_r8(x, r, mx);
#endif
}
__device__ __forceinline__ void syms(u64 b, u64 *s) {
    u64 t = transpose(b);
    s[0] = b; s[1] = flip_h(b); s[2] = flip_v(b); s[3] = flip_h(s[2]);
    s[4] = t; s[5] = flip_h(t); s[6] = flip_v(t); s[7] = flip_h(s[6]);
}
#ifndef STAGES
#define STAGES 1
#endif
#ifndef STAGE_EXP
#define STAGE_EXP 14
#endif
// multi-stage: boards holding a tile of 2^STAGE_EXP or more use their own weight table (Yeh et al. 2016)
__device__ __forceinline__ int stage_of(u64 b) {
#if STAGES == 1
    return 0;
#else
    u32 mx = 0;
    u32 has13 = 0, ne = 0, ts = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) { u32 e = (u32)((b >> (4 * i)) & 0xF); mx = max(mx, e); has13 |= (e == STAGE_EXP - 1); ne += (e == 0); ts += e ? (1u << e) : 0u; }
#if STAGES >= 3
#if defined(SUMSPLIT) || defined(TIGHT)
    // Late tables. Table 1 is the open late table. It also takes every board with a tile above the 2^STAGE_EXP, tight
    // or not (since 2026-11-10 19:00; before that a tight board with a 32768 used the last table). The other late
    // tables then hold only boards from before the 32768, which is what G2048_ENDWIN needs.
    // SUMSPLIT=S1[,S2,...] (rising): split by the tile sum (MATH.md Measurement 103). A board whose largest tile is the
    // 2^STAGE_EXP and whose tile sum is S1 or more uses table 1 + k, where k is the number of S_i at or below the sum.
    // A move keeps the tile sum, so the afterstates of one board read the same table and a level difference between
    // the tables changes no 1-ply decision (Lemma 104).
    // TIGHT=K: split by empty cells (MATH.md Measurement 63). A board outside those bands with at most K empty cells
    // uses the last table. The number of empty cells is a fact about the whole board that no 6-cell pattern sees.
    // STAGES must be 2 + the number of S_i + 1 if TIGHT is set (checked by the host programs).
    if (mx < STAGE_EXP) return 0;
#ifdef POST32K_STAGE
    if (mx > STAGE_EXP) return (ts >= 49152u) ? (STAGES - 1) : (STAGES - 2);
#else
    if (mx > STAGE_EXP) return 1;
#endif
#if defined(TMAP)
    // TMAP=o_0,...,o_n,t_0,...,t_n (n = number of S_i): any layout of the late tables. The band k of a board is the
    // number of S_i at or below its tile sum. An open board of band k uses table o_k, a tight board (at most TIGHT
    // empty cells) table t_k. The rule above is TMAP=1,2,...,n+1,STAGES-1,2,...,n+1.
    {
        int k = 0;
#if defined(SUMSPLIT)
        const u32 spl[] = {SUMSPLIT};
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
    if (mx == STAGE_EXP) {
        const u32 spl[] = {SUMSPLIT}; int k = 0;
        for (int i = 0; i < (int)(sizeof(spl) / sizeof(u32)); i++) k += (ts >= spl[i]);
        if (k) return 1 + k;
    }
#endif
#if defined(TIGHT)
    if (ne <= TIGHT) return STAGES - 1;
#endif
    return 1;
#endif
#else
    // TDL2048's 3 stages: no 16384 / a 16384 / a 16384 and an 8192
    return mx >= STAGE_EXP ? (has13 ? 2 : 1) : 0;
#endif
#else
    return mx >= STAGE_EXP ? 1 : 0;
#endif
#endif
}
// the late part of the game for the modes that act there: with TIGHT or SUMSPLIT it is every late table
#if defined(TIGHT) || defined(SUMSPLIT)
#define IN_LATE(b) (stage_of(b) >= 1)
#else
#define IN_LATE(b) (stage_of(b) == STAGES - 1)
#endif
// G2048_W64: weights in double during training. With float32, an update smaller than half the float spacing at the
// weight's size is rounded away; 2048's TD errors are skewed (many small positive, few large negative), so at low
// rates float rounding drifts the values downward (src/bin/fp32check.rs: at 1.5625e-5 an intended +99 becomes -237).
#ifdef W64
typedef double WT;
#else
typedef float WT;
#endif
#ifndef LOADW
#define LOADW __ldcg
#endif
// An overdue board (src/net.rs `overdue`, MATH.md Lemma 129): a 16384, no 32768, and the tile sum has passed the sum
// at which the next large tile is made without that tile on the board (a cascade is pending or jammed).
__device__ __forceinline__ bool overdue(u64 b) {
    u32 have = 0; u64 ts = 0;
    for (int i = 0; i < 16; i++) { u32 e = (u32)((b >> (4 * i)) & 0xF); have |= 1u << e; if (e) ts += 1ull << e; }
    if (!(have & (1u << 14)) || (have & (1u << 15))) return false;
    if (ts >= 32768) return true;
    int h = 13; while (h > 0 && (have & (1u << h))) h--;
    if (h == 0) return false;
    u64 hi = 0;
    for (int i = 0; i < 16; i++) { u32 e = (u32)((b >> (4 * i)) & 0xF); if ((int)e > h) hi += 1ull << e; }
    return ts >= hi + (1ull << h);
}
#ifdef FORM
// Block formation (networks agent 2026-11-20, src/search.rs `block4`): the largest tile in a corner and the 2x2 square at
// that corner holding the four largest tiles (as a multiset of ranks). With FORM, a board with a tile sum in [FORMLO, FORMHI)
// plays its best move among those whose afterstate keeps the block, if any; the TD target follows the move played.
__device__ __forceinline__ bool block4d(u64 b) {
    u32 t0 = 0, t1 = 0, t2 = 0, t3 = 0;
    for (int i = 0; i < 16; i++) { u32 e = (u32)((b >> (4 * i)) & 0xF);
        if (e > t0) { t3 = t2; t2 = t1; t1 = t0; t0 = e; } else if (e > t1) { t3 = t2; t2 = t1; t1 = e; } else if (e > t2) { t3 = t2; t2 = e; } else if (e > t3) t3 = e; }
    const int cs[4][4] = {{0, 1, 4, 5}, {3, 2, 7, 6}, {12, 13, 8, 9}, {15, 14, 11, 10}};
    for (int k = 0; k < 4; k++) {
        if ((u32)((b >> (4 * cs[k][0])) & 0xF) != t0) continue;
        u32 s0 = 0, s1 = 0, s2 = 0, s3 = 0;
        for (int j = 0; j < 4; j++) { u32 e = (u32)((b >> (4 * cs[k][j])) & 0xF);
            if (e > s0) { s3 = s2; s2 = s1; s1 = s0; s0 = e; } else if (e > s1) { s3 = s2; s2 = s1; s1 = e; } else if (e > s2) { s3 = s2; s2 = e; } else if (e > s3) s3 = e; }
        if (s0 == t0 && s1 == t1 && s2 == t2 && s3 == t3) return true; }
    return false;
}
__device__ __forceinline__ u64 tsumd(u64 b) { u64 ts = 0; for (int i = 0; i < 16; i++) { u32 e = (u32)((b >> (4 * i)) & 0xF); if (e) ts += 1ull << e; } return ts; }
#endif
__device__ __forceinline__ float value(const WT *__restrict__ W0, u64 b) {
#ifdef LATEONLY
    // gpu_eval loaded only the late tables of a multi-stage file: every board of the run holds a 2^STAGE_EXP or more
    int st_v = stage_of(b) - 1;
    if (st_v < 0) st_v = 0;
    const WT *W = W0 + (size_t)st_v * NP * T6;
#else
    const WT *W = W0 + (size_t)stage_of(b) * NP * T6;
#endif
    WT v = 0;
#ifdef HAS_REL8
    u64 bq0, bq3;
    quantize_rel8_boards(b, bq0, bq3);
    u64 cb = b, cq0 = bq0, cq3 = bq3;
    #pragma unroll 1
    for (int k = 0; k < 8; k++) {
        if (k == 4) { cb = transpose(b); cq0 = transpose(bq0); cq3 = transpose(bq3); }
        u64 sk  = (k & 2) ? flip_v(cb)  : cb;  if (k & 1) sk  = flip_h(sk);
        u64 q0k = (k & 2) ? flip_v(cq0) : cq0; if (k & 1) q0k = flip_h(q0k);
        u64 q3k = (k & 2) ? flip_v(cq3) : cq3; if (k & 1) q3k = flip_h(q3k);
        #pragma unroll 1
        for (int t = 0; t < NP6; t++) v += LOADW(&W[t * T6 + idx_one_6(sk, t)]);
        v += LOADW(&W[(NP6 + 0) * T6 + pack8x3_u32((u32)q0k)]);
        v += LOADW(&W[(NP6 + 1) * T6 + pack8x3_u32((u32)q3k)]);
        v += LOADW(&W[(NP6 + 2) * T6 + pack8x3_u32((u32)(q3k >> 16))]);
        v += LOADW(&W[(NP6 + 3) * T6 + pack8x3_u32((u32)(q0k & 0x00FFFFFFULL) | ((u32)((q0k >> 32) & 0xFFULL) << 24))]);
    }
#else
    u64 s[8]; syms(b, s);
    // (2026-11-11: issuing the 8 * NP loads before the first use changes nothing, 23.08 against 23.18 M positions
    // per second. The kernel is bound by the misses of the L2 cache, runs/gpusweep.txt and runs/gbench.txt)
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u32 o[NP]; idx4(s[k], o);
        #pragma unroll
        for (int t = 0; t < NP; t++) v += LOADW(&W[t * T6 + o[t]]);
    }
#endif
    return (float)v;
}
#ifndef A2MASK
#define A2MASK (1 << (STAGES - 1))
#endif
// LATEONLY: the weight buffer holds the late tables only (table 1 first). gpu_eval uses it, and train_gpu with
// G2048_LATEONLY, where every game starts from a pooled late board and no board of the first table is ever played.
#ifdef LATEONLY
#define LATEOFF 1
#else
#define LATEOFF 0
#endif
#if defined(SROUND) && !defined(W64)
// G2048_SROUND=1: stochastic rounding of the float32 step. The step d is replaced by a multiple of the float spacing
// at the weight: the multiple below d or the one above, with the chances that keep the mean equal to d. Then
// w + step is exact. Round-to-nearest drops every step below half a spacing, and with the skewed TD errors of 2048
// that drifts the values down at low rates (MATH.md Lemma 11 and Lemma 120). The spacing is read from the weight
// without a lock: if another thread moves the weight across a power of two in between, that one step is rounded to
// nearest as before. `h` is the state of a small generator (PCG output function).
__device__ __forceinline__ float sround(float w, float d, u32 &h) {
    u32 ex = (__float_as_uint(w) >> 23) & 0xFFu;
    if (ex < 110u || ex >= 250u) return d;                       // near zero (|w| < 2^-17): plain fp32 is exact; avoid 2^126 overflow!
    u32 ef = ex - 23u;                                           // exponent field of the spacing
    float q = d * __uint_as_float((254u - ef) << 23);            // d in units of the spacing
    if (!isfinite(q)) return d;
    float fl = floorf(q);
    h = h * 747796405u + 2891336453u;
    u32 r = ((h >> ((h >> 28) + 4u)) ^ h) * 277803737u; r ^= r >> 22;
    return (fl + ((float)(r >> 8) * (1.0f / 16777216.0f) < q - fl ? 1.f : 0.f)) * __uint_as_float(ef << 23);
}
#endif
__device__ __forceinline__ void update(WT *W0, u64 b, float d, float alpha2_mult, u32 salt = 0) {
    if (!isfinite(d)) return;
    d = fminf(fmaxf(d, -200.0f), 200.0f);
    int st = stage_of(b);
    if (st < LATEOFF) return;
    WT *W = W0 + (size_t)(st - LATEOFF) * NP * T6;
    if (st > 0 && ((A2MASK >> st) & 1)) {
        if (alpha2_mult == 0.f) return;
        d *= alpha2_mult;   // G2048_ALPHA2 sets the rate of the tables of A2MASK (default: the last)
    }
#ifndef HAS_REL8
    u64 s[8]; syms(b, s);
#endif
#ifdef WDAMP
    float mean_w = 0.f;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u32 o[NP]; idx4(s[k], o);
        #pragma unroll
        for (int t = 0; t < NP; t++) mean_w += (float)W[t * T6 + o[t]];
    }
    mean_w *= (1.0f / (float)(8 * NP));
    float sum_ex = 0.f;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u32 o[NP]; idx4(s[k], o);
        #pragma unroll
        for (int t = 0; t < NP; t++) {
            float df = (float)W[t * T6 + o[t]] - mean_w;
            if (df > (float)(WDRAD)) sum_ex += (df - (float)(WDRAD));
            else if (df < -(float)(WDRAD)) sum_ex += (df + (float)(WDRAD));
        }
    }
    float mean_ex = sum_ex * (1.0f / (float)(8 * NP));
#endif
#if defined(SROUND) && !defined(W64)
    u32 h = (salt ^ (u32)b ^ (u32)(b >> 32) ^ __float_as_uint(d)) * 2654435761u + 1u;
#endif
#ifdef HAS_REL8
#ifndef R8_MULT
#define R8_MULT 1.0f
#endif
    u64 bq0, bq3;
    quantize_rel8_boards(b, bq0, bq3);
    u64 cb = b, cq0 = bq0, cq3 = bq3;
    #pragma unroll 1
    for (int k = 0; k < 8; k++) {
        if (k == 4) { cb = transpose(b); cq0 = transpose(bq0); cq3 = transpose(bq3); }
        u64 sk  = (k & 2) ? flip_v(cb)  : cb;  if (k & 1) sk  = flip_h(sk);
        u64 q0k = (k & 2) ? flip_v(cq0) : cq0; if (k & 1) q0k = flip_h(q0k);
        u64 q3k = (k & 2) ? flip_v(cq3) : cq3; if (k & 1) q3k = flip_h(q3k);
        #pragma unroll 1
        for (int t = 0; t < NP; t++) {
            u32 idx = (t < NP6) ? idx_one_6(sk, t) : idx_r8_swar(q0k, q3k, t - NP6);
            float step = (t < NP6) ? d : fminf(fmaxf(d * R8_MULT, -200.0f), 200.0f);
#if defined(SROUND) && !defined(W64)
            float *p = &W[t * T6 + idx];
            float dd = sround(*p, step, h);
#ifdef ATOMIC
            atomicAdd(p, dd);
#else
            *p += dd;
#endif
#else
#ifdef ATOMIC
            atomicAdd(&W[t * T6 + idx], (WT)step);
#else
            W[t * T6 + idx] += step;
#endif
#endif
        }
    }
#else
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u32 o[NP]; idx4(s[k], o);
        #pragma unroll
        for (int t = 0; t < NP; t++) {
            float step = d;
#ifdef WDAMP
            {
                float df = (float)W[t * T6 + o[t]] - mean_w;
                float ex = (df > (float)(WDRAD)) ? (df - (float)(WDRAD))
                         : ((df < -(float)(WDRAD)) ? (df + (float)(WDRAD)) : 0.f);
                step -= (float)(WDAMP) * (ex - mean_ex);
            }
#endif
#if defined(SROUND) && !defined(W64)
            float *p = &W[t * T6 + o[t]];
            float dd = sround(*p, step, h);
#ifdef ATOMIC
            atomicAdd(p, dd);
#else
            *p += dd;
#endif
#else
#ifdef ATOMIC
            atomicAdd(&W[t * T6 + o[t]], (WT)step);
#elif defined(WCLAMP)
#ifndef WCENTER
#define WCENTER 3000.0
#endif
            WT nw_ = W[t * T6 + o[t]] + (WT)step;
            nw_ = (WT)(WCENTER) + (nw_ - (WT)(WCENTER)) * (WT)0.999998;
            if (nw_ > (WT)((WCENTER) + (WCLAMP))) nw_ = (WT)((WCENTER) + (WCLAMP));
            if (nw_ < (WT)((WCENTER) - (WCLAMP))) nw_ = (WT)((WCENTER) - (WCLAMP));
            W[t * T6 + o[t]] = nw_;
#else
            W[t * T6 + o[t]] += step;   // Hogwild: lost updates are rare and harmless
#endif
#endif
        }
    }
#endif
}
// temporal coherence (Beal and Smith; Jaskowski 2018): each weight's own rate = |sum of its errors| / sum of |errors|
// E and A are WT too: a float32 sum of |errors| stops counting errors below 2^-24 of itself (MATH.md Lemma 14)
__device__ __forceinline__ void update_tc(WT *W0, WT *E, WT *A, u64 b, float delta, float alpha, float alpha2_mult) {
    int st = stage_of(b);
#ifndef TC_ALL
    // with stages, TC runs on the last stage only (E and A hold one stage); earlier stages get the plain update
    if (STAGES > 1 && st != STAGES - 1) { update(W0, b, alpha * delta, alpha2_mult); return; }
#endif
    size_t st_off = (size_t)(st - LATEOFF) * NP * T6;
    WT *W = W0 + st_off;
#ifdef TC_ALL
    E += st_off;
    A += st_off;
#endif
    if (st > 0) alpha *= alpha2_mult;   // G2048_ALPHA2 is the TC base rate of the last stage
    float ad = fabsf(delta);
    u64 s[8]; syms(b, s);
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u32 o[NP]; idx4(s[k], o);
        #pragma unroll
        for (int t = 0; t < NP; t++) {
            size_t i = t * T6 + o[t];
            WT e = E[i], a = A[i];
            float rate = a > 0 ? (float)(fabs(e) / a) : 1.f;
            WT nw_ = W[i] + alpha * rate * delta;
#ifdef WCLAMP
            nw_ = (WT)(WCENTER) + (nw_ - (WT)(WCENTER)) * (WT)0.999998;
            if (nw_ > (WT)((WCENTER) + (WCLAMP))) nw_ = (WT)((WCENTER) + (WCLAMP));
            if (nw_ < (WT)((WCENTER) - (WCLAMP))) nw_ = (WT)((WCENTER) - (WCLAMP));
#endif
            W[i] = nw_;
            E[i] = e + delta; A[i] = a + ad;
        }
    }
}
__device__ __forceinline__ u64 move_s(u64 b, int dir, u32 &score, const u16 *tl, const u16 *tr,
                                      const u32 *sl, const u32 *sr) {
    u64 t = (dir >= 2) ? transpose(b) : b;
    u64 r = 0;
    #pragma unroll
    for (int i = 0; i < 4; i++) {
        u32 row = (u32)(t >> (16 * i)) & 0xFFFF;
        u32 nr;
        if (dir & 1) { nr = tr[row]; score += sr[row]; } else { nr = tl[row]; score += sl[row]; }
        r |= (u64)nr << (16 * i);
    }
    return (dir >= 2) ? transpose(r) : r;
}

// G2048_POOLAFTER=lo,hi: the pool slots lo..hi-1 hold afterstates (boards after a move, before the spawn). A game
// that restarts on one of them gets a fresh spawn, and the afterstate is the previous afterstate of its first move,
// so it receives the first update of that game. This trains afterstates the player does not choose, with the game
// that follows as the ground (journal 2026-11-11, Measurement 126).
#ifdef POOLAFTER
#define POOL_START(idx) { const u32 pa_[] = {POOLAFTER}; u64 pb_ = pool[idx]; if ((idx) >= pa_[0] && (idx) < pa_[1]) { g.prev = pb_; g.b = spawn_tile(pb_, g.rng); } else g.b = pb_; }
#else
#define POOL_START(idx) { g.b = pool[idx]; }
#endif
#ifndef DEATHV
#define DEATHV 0.f   // the value of a dead board inside the search (MATH.md Lemma 65)
#endif
#ifdef WINK
// win objective (journal 2026-11-10): the game ends when a 32768 is made and that afterstate is worth WINK.
// The values of the last stage are then: score made before the 32768 + P(32768) * (32768 + WINK).
#define WON(a) ((((a) & ((a) >> 1) & ((a) >> 2) & ((a) >> 3)) & 0x1111111111111111ULL) != 0)
#define VALW(W, a) (WON(a) ? (float)(WINK) : (float)value(W, a))
#define B1W(W, a) (WON(a) ? (float)(WINK) : b1(W, a, tl, tr, sl, sr))
#define B2W(W, a) (WON(a) ? (float)(WINK) : b2(W, a, tl, tr, sl, sr))
#else
#define VALW(W, a) value(W, a)
#define B1W(W, a) b1(W, a, tl, tr, sl, sr)
#define B2W(W, a) b2(W, a, tl, tr, sl, sr)
#endif
#if defined(VHT2_BOUNDARY) && defined(WINK)
#define B1W_VHT(W, a, vs, vm, gm) (WON(a) ? (float)(WINK) : b1(W, a, tl, tr, sl, sr, vs, vm, gm))
#else
#define B1W_VHT(W, a, vs, vm, gm) B1W(W, a)
#endif
#ifdef VHT2_BOUNDARY
__device__ __forceinline__ u64 vht2_mix64(u64 x) {
    x ^= x >> 30; x *= 0xBF58476D1CE4E5B9ULL;
    x ^= x >> 27; x *= 0x94D049BB133111EBULL;
    x ^= x >> 31;
    return x;
}
#ifndef VHT2_MINSUM
#define VHT2_MINSUM 32256u
#endif
__device__ __forceinline__ bool vht2_lookup_prob(const u32 *__restrict__ slots, u64 mask, const Gdr1GpuMeta *__restrict__ gdr_meta, u64 b, float &p_out) {
    u32 mx = 0, ts = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFu);
        if (e > mx) mx = e;
        if (e) ts += (1u << e);
    }
    if (mx != 14u) return false;
    if (gdr_meta != nullptr) {
        unsigned char qg = 0u;
        if (gdr1_probe_q_u64(*gdr_meta, b, qg)) {
            if (qg == 255u) p_out = 1.0f;
            else if (qg == 0u) p_out = 0.0f;
            else { float d = (255.0f - (float)qg) * (1.0f / 255.0f); p_out = 1.0f - d * d; }
            return true;
        }
    }
    if (slots == nullptr || ts < (u32)(VHT2_MINSUM) || ts > 33280u) return false;
    u64 s[8]; syms(b, s);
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
#endif
#if defined(PLY3) || defined(FVI) || defined(RANK) || defined(FULLW)
// B1 of MATH.md: the value of an afterstate with one more move = the average over the spawns of the best
// reward + V after the spawn (0 where no move is left). An afterstate always has an empty cell.
__device__ __noinline__ float b1(const WT *W, u64 a, const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr
#if defined(VHT2_BOUNDARY) && defined(WINK)
                                 , const u32 *vht_slots = nullptr, u64 vht_mask = 0ULL, const Gdr1GpuMeta *gdr_meta = nullptr
#endif
                                 ) {
    float sum = 0.f; int ne = 0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        ne++;
        for (int tile = 1; tile <= 2; tile++) {
            u64 b = a | ((u64)tile << (4 * c));
#if defined(VHT2_BOUNDARY) && defined(WINK)
            float pv_ = 0.f;
            if ((vht_slots || gdr_meta) && vht2_lookup_prob(vht_slots, vht_mask, gdr_meta, b, pv_)) {
                sum += (tile == 1 ? 0.9f : 0.1f) * ((REWARD == 4) ? (pv_ * (float)(WINK)) : (pv_ * ((float)(WINK) + 65408.0f)));
                continue;
            }
#endif
            float best = DEATHV; int any = 0;
            for (int d = 0; d < 4; d++) {
                u32 r = 0;
                u64 a2 = move_s(b, d, r, tl, tr, sl, sr);
                if (a2 == b) continue;
                float v = (REWARD == 4 ? 0.f : (float)r) + VALW(W, a2);
                if (!any || v > best) { best = v; any = 1; }
            }
            sum += (tile == 1 ? 0.9f : 0.1f) * best;
        }
    }
    return ne ? sum / (float)ne : 0.f;
}
// B2: the same with two more moves. The leaves are B1 values.
__device__ __noinline__ float b2(const WT *W, u64 a, const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr) {
    float sum = 0.f; int ne = 0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        ne++;
        for (int tile = 1; tile <= 2; tile++) {
            u64 b = a | ((u64)tile << (4 * c));
            float best = DEATHV; int any = 0;
            for (int d = 0; d < 4; d++) {
                u32 r = 0;
                u64 a2 = move_s(b, d, r, tl, tr, sl, sr);
                if (a2 == b) continue;
                float v = (float)r + B1W(W, a2);
                if (!any || v > best) { best = v; any = 1; }
            }
            sum += (tile == 1 ? 0.9f : 0.1f) * best;
        }
    }
    return ne ? sum / (float)ne : 0.f;
}
#endif
#ifdef FVI
#ifdef FVITD
// Evaluation of the teacher's search player (MATH.md Lemma 95): the game follows the 2-ply move of the frozen
// teacher, so the policy is fixed, and the student gets the plain TD update on that path:
// previous afterstate <- r + V_student(afterstate taken). No regression toward a search value is made.
#define TDON (learn & 1)
#else
#define TDON 0
#endif
#else
// learn bit 6: no TD update (a rank-only run, see RANK)
#define TDON ((learn & 1) && !(learn & 64))
#endif
#ifdef LAMBDA
// TD(lambda) with a short trace (Sutton 1988; Jaskowski 2018 uses lambda = 0.5 with a trace of 3). The TD error of a
// step also updates the TRACE afterstates before the previous one, the k-th one back with the weight LAMBDA^k.
// hh[0] is the afterstate before g.prev, hh[1] the one before it, and so on. 0 = none.
#ifndef TRACE
#define TRACE 3
#endif
#ifdef TC
#define TRACE_UPD(d) { float l_ = LAMBDA; for (int k_ = 0; k_ < TRACE; k_++) { if (hh[k_]) update_tc(WA, E, A, hh[k_], l_ * (d), alpha, alpha2_mult); l_ *= LAMBDA; } }
#else
#define TRACE_UPD(d) { float l_ = LAMBDA; for (int k_ = 0; k_ < TRACE; k_++) { if (hh[k_]) update(WA, hh[k_], alpha * l_ * (d), alpha2_mult); l_ *= LAMBDA; } }
#endif
#else
#define TRACE_UPD(d)
#endif
#define PV(g) value(WA, (g).prev)   // always re-read: a stale value made 65k parallel learners blow up (journal)
// flags: bit 0 = game restarted from the late-game pool, bit 1 = already pushed its board to the pool
struct Game { u64 b, prev, rng; u32 score; u32 flags; };

// stats: [0] fresh games, [1] their score sum, [2..18) their max-tile histogram, [18] moves,
//        [19] restarted games ended, [20] restarted games that reached 32768
extern "C" __global__ void fill(WT *W, WT v, unsigned long long n) {
    unsigned long long i = blockIdx.x * (unsigned long long)blockDim.x + threadIdx.x;
    if (i < n) W[i] = v;
}
extern "C" __global__ void td_run(Game *games, WT *W, unsigned long long *stats, int steps, float alpha,
                                  const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr, int n, int learn,
                                  u64 *pool, unsigned int *pool_n, int pool_size, float restart_p, int pool_exp, float alpha2_mult, WT *E, WT *A
#ifdef LAMBDA
                                  , u64 *hist
#endif
#ifdef VHT2_BOUNDARY
                                  , const u32 *vht_slots, u64 vht_mask, const Gdr1GpuMeta *gdr_meta
#endif
                                  ) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= n) return;
    Game g = games[id];
#ifdef LAMBDA
    u64 hh[TRACE];
    for (int k = 0; k < TRACE; k++) hh[k] = hist[(size_t)id * TRACE + k];
#endif
#ifdef COHORT
    // cohort mode (src/bin/gpu_eval.rs): every slot plays one game and then stays idle (flag bit 4 = 16)
    if (g.flags & 16) return;
#endif
    u32 moves = 0;
    for (int s = 0; s < steps; s++) {
#if defined(VHT2_BOUNDARY) && defined(WINK)
        {
            float p_vht = 0.f;
            if (g.prev && vht2_lookup_prob(vht_slots, vht_mask, gdr_meta, g.b, p_vht)) {
                WT *WA_v = W;
                if (learn & 1) {
                    float vht_tgt = (REWARD == 4) ? (p_vht * (float)(WINK)) : (p_vht * ((float)(WINK) + 65408.0f));
                    float dl = vht_tgt - value(WA_v, g.prev);
#ifdef TC
                    update_tc(WA_v, E, A, g.prev, dl, alpha, alpha2_mult);
#else
                    update(WA_v, g.prev, alpha * dl, alpha2_mult, (u32)(g.rng >> 16));
#endif
                }
                u64 ru = rng_next(g.rng);
                bool won_vht = ((float)(ru >> 40) * (1.0f / 16777216.0f)) < p_vht;
                if (g.flags & 1) {
                    atomicAdd(&stats[19], 1ULL);
                    if (won_vht) { atomicAdd(&stats[20], 1ULL); if (!(g.flags & 4)) atomicAdd(&stats[21], 1ULL); }
                    else if (!(g.flags & 4)) atomicAdd(&stats[22], 1ULL);
                } else {
                    atomicAdd(&stats[0], 1ULL);
                    atomicAdd(&stats[1], (unsigned long long)g.score);
                    atomicAdd(&stats[2 + (won_vht ? 15 : 14)], 1ULL);
                }
                g.prev = 0; g.score = 0; g.flags = 0;
                unsigned int pn = pool_size > 0 ? *(volatile unsigned int *)pool_n : 0;
                u64 r = rng_next(g.rng);
                if (pn > 0 && (float)(r >> 40) * (1.0f / 16777216.0f) < restart_p) {
                    { u32 pi_ = (u32)(r & 0xFFFFFFFF) % min(pn, (unsigned int)pool_size); POOL_START(pi_) } g.flags = 3;
                } else {
                    g.b = spawn_tile(spawn_tile(0, g.rng), g.rng);
                }
                continue;
            }
        }
#endif
        float best = -1e30f, bv = 0.f, brr = 0.f; u64 ba = 0; u32 br = 0;
#ifdef FORM
        float fm_best = -1e30f, fm_bv = 0.f, fm_brr = 0.f; u64 fm_ba = 0; u32 fm_br = 0;
        const u64 fm_s = tsumd(g.b); const bool fm_on = fm_s >= FORMLO && fm_s < FORMHI;
#endif
#if defined(POOLPUSH) && defined(POOLAFTER)
        u64 off_a[4]; int off_n = 0;      // the legal afterstates of this move, for the pool of afterstates
#endif
#ifdef PLY3
        // learn bit 0 = update the weights, bit 1 = search in the last stage, bit 2 = search in every stage,
        // bit 3 = the search is 5-ply instead of 3-ply
        const int srch = (learn & 4) || ((learn & 2) && IN_LATE(g.b));
#ifdef PLY3C
        float c_best = -1e30f, c_v = 0.f, c_b1 = 0.f; u64 c_a = 0;   // the move a 1-ply player would take: its V and its B1
#endif
#endif
#ifdef SIB
        u64 sib_a[4]; u32 sib_r[4]; int sib_n = 0;   // every legal afterstate of this board and its reward
#endif
#ifdef FVI
        // fitted value iteration with a frozen teacher (MATH.md Lemmas 72 to 74). W holds two networks: the student
        // (the first WLEN weights, learned and saved) and the teacher (the next WLEN weights, never written).
        // In the last stage every legal afterstate a of the board gets the update V_student(a) <- B1_teacher(a),
        // the teacher's value of a with one more move, all spawns counted. The student plays 1-ply with its own
        // values. Nothing bootstraps from the student, so one generation is a regression on fixed targets, and a
        // student that fits them plays 1-ply like the teacher plays 2-ply. No TD update is made in this mode.
        // learn bit 4: the game follows the teacher's 2-ply move instead of the student's 1-ply move.
        const WT *WTE = W + WLEN;
        // learn bit 0 = the student learns. With bit 4 alone (baseline) the teacher plays and the statistics count, no update.
        const int fvi = (learn & 17) && IN_LATE(g.b);
        u64 f_a[4]; float f_t[4], f_v[4]; int f_n = 0;
        float f_best = -1e30f; u64 f_ba = 0; u32 f_br = 0;
#endif
#ifdef RANK
        // The 1-ply learner imitates its own 2-ply search by a rank update (MATH.md Lemma 85, journal 2026-11-10).
        // The game is the game of the 1-ply learner and the TD update is unchanged. In the last stage every legal
        // afterstate also gets its 2-ply score r + B1. Where the 2-ply move a2 is not the 1-ply move a1 and the search
        // prefers a2 by more than RANK_T, the pair is moved by d = gap + adv, where gap = (r1 + V(a1)) - (r2 + V(a2)) >= 0
        // and adv = (r2 + B1(a2)) - (r1 + B1(a1)) > 0: V(a2) rises by rate x RANK_UP x d and V(a1) falls by
        // rate x RANK_DOWN x d. At d the 1-ply margin of the pair equals its 2-ply margin. No value is regressed toward
        // a search value, so the update sets no level, and it stops when the 1-ply order agrees with the search.
        // learn bit 5 = the 2-ply scores are computed (stats 23 then counts the boards where the two moves differ).
        const int rank = (learn & 32) && IN_LATE(g.b);
        float k_s[4]; u64 k_as[4]; int k_n = 0;                  // 2-ply score of every legal afterstate
        float k_best = -1e30f, k_v1 = 0.f; u64 k_a = 0; u32 k_r = 0;   // the 2-ply move: its 2-ply score, its 1-ply score, its afterstate, its reward
#endif
#ifdef EXPL
        // exploration of the runner-up (MATH.md Measurement 58): with probability EXPL_EPS the game plays its second
        // best move. The update of the previous afterstate still uses the best move, so the values stay those of
        // greedy play. The game goes on from the runner-up, so its value and the values after it get plain TD updates.
        float second = -1e30f; u64 ea = 0; u32 er = 0;
#endif
#ifdef DOUBLE
        // double learning (van Hasselt 2010): one copy picks the move, the other evaluates it, so the target is not
        // inflated by the max over noisy values (MATH.md Lemma 12). The copies swap roles at random every step.
        int side = (int)(rng_next(g.rng) >> 63);
        WT *WA = W + (size_t)side * WLEN, *WB = W + (size_t)(1 - side) * WLEN;
#else
        WT *WA = W;
#endif
        #pragma unroll
        for (int d = 0; d < 4; d++) {
            u32 r = 0;
            u64 a = move_s(g.b, d, r, tl, tr, sl, sr);
            if (a == g.b) continue;
#ifndef REWARD
#define REWARD 0
#endif
#if REWARD == 0
            float rr = (float)r;                                   // the game's score
#elif REWARD == 1
            float rr = 1.f;                                        // +1 per move survived
#elif REWARD == 2
            u32 ma = 0, mb = 0;                                    // only a new biggest tile pays (its value)
            for (int i = 0; i < 16; i++) { ma = max(ma, (u32)((a >> (4*i)) & 0xF)); mb = max(mb, (u32)((g.b >> (4*i)) & 0xF)); }
            float rr = (ma > mb) ? (float)(1u << ma) : 0.f;
#elif REWARD == 3
            u64 x = a; x |= (x >> 2) & 0x3333333333333333ULL; x |= x >> 1;
            float rr = (float)__popcll(~x & 0x1111111111111111ULL);  // empty cells after the move
#elif REWARD == 4
            float rr = 0.f;                                        // pure P(32768) survival probability (100% merge-invariant!)
#endif
#ifdef PLY3
            // search in the training loop: in the last stage the learner plays by a 3-ply search, it scores a move by
            // r + B1(afterstate). The games are then the games of the search player, and the values the network learns
            // are the values of that stronger player (journal 2026-11-10).
#if defined(VHT2_BOUNDARY) && defined(WINK)
            float va = srch ? ((learn & 8) ? B2W(WA, a) : B1W_VHT(WA, a, vht_slots, vht_mask, gdr_meta)) : VALW(WA, a), v = rr + va;
#else
            float va = srch ? ((learn & 8) ? B2W(WA, a) : B1W(WA, a)) : VALW(WA, a), v = rr + va;
#endif
#ifdef PLY3C
            if (srch) { float v1 = VALW(WA, a); if (rr + v1 > c_best) { c_best = rr + v1; c_v = v1; c_b1 = va; c_a = a; } }
#endif
#else
            float va = VALW(WA, a), v = rr + va;
#endif
#ifdef SIB
            sib_a[sib_n] = a; sib_r[sib_n++] = r;
#endif
#ifdef RANK
            if (rank) {
                float sb = rr + B1W_VHT(WA, a, vht_slots, vht_mask, gdr_meta);
                k_s[k_n] = sb; k_as[k_n++] = a;
                if (sb > k_best) { k_best = sb; k_v1 = v; k_a = a; k_r = r; }
            }
#endif
#ifdef FVI
            if (fvi) {
#if defined(VHT2_BOUNDARY) && defined(WINK)
                float t = B1W_VHT(WTE, a, vht_slots, vht_mask, gdr_meta);
#else
                float t = B1W(WTE, a);
#endif
                f_a[f_n] = a; f_t[f_n] = t; f_v[f_n++] = v;
                if (rr + t > f_best) { f_best = rr + t; f_ba = a; f_br = r; }
            }
#endif
#ifdef EXPL
            if (v > best) { second = best; ea = ba; er = br; } else if (v > second) { second = v; ea = a; er = r; }
#endif
#if defined(POOLPUSH) && defined(POOLAFTER)
            off_a[off_n++] = a;
#endif
            if (v > best) { best = v; bv = va; ba = a; br = r; brr = rr; }
#ifdef FORM
            if (fm_on && v > fm_best && block4d(a)) { fm_best = v; fm_bv = va; fm_ba = a; fm_br = r; fm_brr = rr; }
#endif
        }
#ifdef FORM
        if (fm_ba) { best = fm_best; bv = fm_bv; ba = fm_ba; br = fm_br; brr = fm_brr; }
#endif
#ifdef DOUBLE
        if (ba) best = brr + value(WB, ba);
#endif
#if defined(PLY3) && !defined(PLY3SV)
        // target = reward + V of the afterstate the search player takes (plain TD on its path).
        // With PLY3SV the target stays the search value r + B1.
        if (ba && srch) best = brr + VALW(WA, ba);
#endif
#ifdef FVI
        if (fvi) {
            // FVITOP: how many of the student's best moves get the update. 4 = every legal afterstate, 2 = the move
            // it takes and its runner-up, 1 = only the move it takes, 0 = the move it takes and the teacher's 2-ply move.
#ifndef FVITOP
#define FVITOP 4
#endif
            float v2 = -1e30f; int i2 = -1;
            for (int i = 0; i < f_n; i++) if (f_a[i] != ba && f_v[i] > v2) { v2 = f_v[i]; i2 = i; }
            // stats 24: sum of |error| on the teacher's 2-ply move, 25: on the other afterstates, 26: their number, 27: boards.
            // FVICLIP=C: the error of an update is clipped to +-C (Huber loss). An afterstate whose target the network
            // cannot reach then pulls on the shared weights with a bounded force.
            for (int i = 0; i < f_n; i++)
                if (FVITOP >= 4 || f_a[i] == ba || (FVITOP >= 2 && i == i2) || (FVITOP == 0 && f_a[i] == f_ba)) {
#ifdef WINK
                    if (WON(f_a[i])) continue;
#endif
                    float e = f_t[i] - value(WA, f_a[i]);
                    if (f_a[i] == f_ba) atomicAdd(&stats[24], (u64)fabsf(e)); else { atomicAdd(&stats[25], (u64)fabsf(e)); atomicAdd(&stats[26], 1ULL); }
#ifdef FVICLIP
                    e = fminf(fmaxf(e, -(float)(FVICLIP)), (float)(FVICLIP));
#endif
#ifndef FVITD
                    if (learn & 1) update(WA, f_a[i], alpha * e, alpha2_mult, (u32)(g.rng >> 16));
#endif
                }
            atomicAdd(&stats[27], 1ULL);
            if (f_ba != ba) atomicAdd(&stats[23], 1ULL);   // boards where the student's move is not the teacher's 2-ply move
            if ((learn & 16) && f_ba) { ba = f_ba; br = f_br; }
#ifdef FVITD
            if (ba) best = (REWARD == 4 ? 0.f : (float)br) + VALW(WA, ba);   // on-policy target: the student's value of the afterstate the game takes
#endif
        }
#endif
#ifdef RANK
        if (rank && ba && k_a != ba) {
            atomicAdd(&stats[23], 1ULL);
            float sb1 = k_best;                                  // the 2-ply score of the 1-ply move
            for (int i = 0; i < k_n; i++) if (k_as[i] == ba) sb1 = k_s[i];
            float adv = k_best - sb1, gap = best - k_v1;
            // stats 24, 25 = sums of gap and adv over the boards where the moves differ, 26 = boards with adv > RANK_T
            atomicAdd(&stats[24], (u64)max(gap, 0.f)); atomicAdd(&stats[25], (u64)max(adv, 0.f));
            if (adv > RANK_T) atomicAdd(&stats[26], 1ULL);
            if ((learn & 1) && adv > RANK_T) {
                float d = min(gap + adv, (float)RANK_CAP);
                if (RANK_UP > 0.f) update(WA, k_a, alpha * RANK_UP * d, alpha2_mult);
                if (RANK_DOWN > 0.f) update(WA, ba, -alpha * RANK_DOWN * d, alpha2_mult);
            }
#ifdef RANK_ACT
            // The game takes the 2-ply move where the search prefers it by more than RANK_T, with probability RANK_ACT.
            // The update of the previous afterstate keeps the target of the 1-ply move (`best`), and the afterstate of
            // the 2-ply move is then on the path: plain TD sets its value from what the game returns after it.
            if (adv > RANK_T) {
                int act = 1;
                if (RANK_ACT < 1.f) { u64 ra = rng_next(g.rng); act = (float)(ra >> 40) * (1.0f / 16777216.0f) < RANK_ACT; }
                if (act) {
                    ba = k_a; br = k_r; atomicAdd(&stats[27], 1ULL);
#ifdef RANK_ONP
                    // On-policy target: the previous afterstate learns the 1-ply score of the move the game takes.
                    // With the target of the 1-ply move the run diverges (act100, journal 2026-11-10): that move is
                    // never played at these boards, so nothing corrects its value, and every update bootstraps from it.
                    best = k_v1;
#endif
#ifdef RANK_SV
                    // Search-value target: the previous afterstate learns the 2-ply score of the move the game takes,
                    // r2 + B1(a2). V(a2) is not read: before the game ever went there it is a low number that kept the
                    // player away, not an estimate (MATH.md Measurement 93). B1(a2) is a mean over the spawns of the best
                    // 1-ply child, and the game visits that child next unless it jumps again, so TD corrects what the target reads.
                    best = k_best;
#endif
#ifdef RANK_CUT
                    // No update across the jump: the previous afterstate keeps its value. Every update of the run is then
                    // a plain greedy TD update, and the jump only changes which boards the game visits (like a restart).
                    g.prev = 0;
#endif
                }
            }
#endif
        }
#endif
        if (ba == 0) {   // no legal move: game over
            if (TDON && g.prev) {
                float dl = 0.f - PV(g);
#ifdef TC
                update_tc(WA, E, A, g.prev, dl, alpha, alpha2_mult);
#else
                update(WA, g.prev, alpha * dl, alpha2_mult, (u32)(g.rng >> 16));
#endif
                TRACE_UPD(dl)
            }
#ifdef LAMBDA
            for (int k = 0; k < TRACE; k++) hh[k] = 0;
#endif
            u32 mx = 0;
            for (int i = 0; i < 16; i++) mx = max(mx, (u32)((g.b >> (4 * i)) & 0xF));
            if (g.flags & 1) {
                atomicAdd(&stats[19], 1ULL); if (mx >= 15) atomicAdd(&stats[20], 1ULL);
                if (!(g.flags & 4)) atomicAdd(&stats[22], 1ULL);
            } else {
                atomicAdd(&stats[0], 1ULL); atomicAdd(&stats[1], (unsigned long long)g.score);
                atomicAdd(&stats[2 + mx], 1ULL);
            }
#ifdef COHORT
            g.flags |= 16; games[id] = g; atomicAdd(&stats[18], (unsigned long long)moves); return;
#endif
            g.prev = 0; g.score = 0; g.flags = 0;
            unsigned int pn = pool_size > 0 ? *(volatile unsigned int *)pool_n : 0;
            u64 r = rng_next(g.rng);
            if (pn > 0 && (float)(r >> 40) * (1.0f / 16777216.0f) < restart_p) {
                // late-game restart: continue from a board some game reached when it first made a big tile
                { u32 pi_ = (u32)(r & 0xFFFFFFFF) % min(pn, (unsigned int)pool_size); POOL_START(pi_) } g.flags = 3;
            } else {
                g.b = spawn_tile(spawn_tile(0, g.rng), g.rng);
            }
            continue;
        }
        if (TDON && g.prev) {
#ifdef FULLW
            // full-width target (journal 2026-11-13): the exact expectation over the spawns of the afterstate on the
            // path, in place of the one spawn that happened. Same expected update as plain TD, less variance.
#if defined(VHT2_BOUNDARY) && defined(WINK)
            float dl = b1(WA, g.prev, tl, tr, sl, sr, vht_slots, vht_mask, gdr_meta) - PV(g);
#else
            float dl = b1(WA, g.prev, tl, tr, sl, sr) - PV(g);
#endif
#else
            float dl = best - PV(g);
#endif
#ifdef TC
            update_tc(WA, E, A, g.prev, dl, alpha, alpha2_mult);
#else
            update(WA, g.prev, alpha * dl, alpha2_mult, (u32)(g.rng >> 16));
#endif
            TRACE_UPD(dl)
        }
#ifdef WINK
        if (WON(ba)) {   // the game is won and ends here. The update above used the target reward + WINK.
            if (g.flags & 1) { atomicAdd(&stats[19], 1ULL); atomicAdd(&stats[20], 1ULL); if (!(g.flags & 4)) atomicAdd(&stats[21], 1ULL); }
            else { atomicAdd(&stats[0], 1ULL); atomicAdd(&stats[1], (unsigned long long)(g.score + br)); atomicAdd(&stats[2 + 15], 1ULL); }
            moves++;
#ifdef COHORT
            g.flags |= 16; games[id] = g; atomicAdd(&stats[18], (unsigned long long)moves); return;
#endif
            g.prev = 0; g.score = 0; g.flags = 0;
            unsigned int pn = pool_size > 0 ? *(volatile unsigned int *)pool_n : 0;
            u64 r = rng_next(g.rng);
            if (pn > 0 && (float)(r >> 40) * (1.0f / 16777216.0f) < restart_p) {
                { u32 pi_ = (u32)(r & 0xFFFFFFFF) % min(pn, (unsigned int)pool_size); POOL_START(pi_) } g.flags = 3;
            } else {
                g.b = spawn_tile(spawn_tile(0, g.rng), g.rng);
            }
            continue;
        }
#endif
#ifdef ENDWIN
        // Training of the tables that are played before the 32768 (G2048_ENDWIN): the game ends when its afterstate holds
        // a 32768. The update above used the target reward + V(afterstate), so the boards before it lose nothing, and
        // no move is spent after the win. The boards with a 32768 are then never updated: their table must be frozen.
        if (ba & (ba >> 1) & (ba >> 2) & (ba >> 3) & 0x1111111111111111ULL) {
            if (g.flags & 1) { atomicAdd(&stats[19], 1ULL); atomicAdd(&stats[20], 1ULL); if (!(g.flags & 4)) atomicAdd(&stats[21], 1ULL); }
            else { atomicAdd(&stats[0], 1ULL); atomicAdd(&stats[1], (unsigned long long)(g.score + br)); atomicAdd(&stats[2 + 15], 1ULL); }
            moves++;
#ifdef LAMBDA
            for (int k = 0; k < TRACE; k++) hh[k] = 0;
#endif
            g.prev = 0; g.score = 0; g.flags = 0;
            unsigned int pn = pool_size > 0 ? *(volatile unsigned int *)pool_n : 0;
            u64 r = rng_next(g.rng);
            if (pn > 0 && (float)(r >> 40) * (1.0f / 16777216.0f) < restart_p) {
                { u32 pi_ = (u32)(r & 0xFFFFFFFF) % min(pn, (unsigned int)pool_size); POOL_START(pi_) } g.flags = 3;
            } else {
                g.b = spawn_tile(spawn_tile(0, g.rng), g.rng);
            }
            continue;
        }
#endif
#ifdef ENDLATE
        // Training of the earlier stages against a frozen last stage (journal 2026-11-10): the game ends when its
        // afterstate enters the last stage. The update above used the target reward + V_last(afterstate), so the
        // earlier stages lose nothing, and no move is spent inside the frozen stage. The game is counted with the tile
        // it holds then, so with 2 stages the log's P(16384) column is the share of games that reach the last stage.
        if (IN_LATE(ba)) {
            u32 mx = 0;
            for (int i = 0; i < 16; i++) mx = max(mx, (u32)((ba >> (4 * i)) & 0xF));
            if (g.flags & 1) {
                atomicAdd(&stats[19], 1ULL); atomicAdd(&stats[20], 1ULL); atomicAdd(&stats[21], 1ULL);
            } else {
                atomicAdd(&stats[0], 1ULL); atomicAdd(&stats[1], (unsigned long long)(g.score + br)); atomicAdd(&stats[2 + mx], 1ULL);
            }
            moves++;
#ifdef LAMBDA
            for (int k = 0; k < TRACE; k++) hh[k] = 0;
#endif
            g.prev = 0; g.score = 0; g.flags = 0;
            unsigned int pn = pool_size > 0 ? *(volatile unsigned int *)pool_n : 0;
            u64 r = rng_next(g.rng);
            if (pn > 0 && (float)(r >> 40) * (1.0f / 16777216.0f) < restart_p) {
                { u32 pi_ = (u32)(r & 0xFFFFFFFF) % min(pn, (unsigned int)pool_size); POOL_START(pi_) } g.flags = 3;
            } else {
                g.b = spawn_tile(spawn_tile(0, g.rng), g.rng);
            }
            continue;
        }
#endif
#ifdef EXPL
#ifdef EXPL_MINSUM
        u32 expl_s_ = 0u;
        #pragma unroll
        for (int ei_ = 0; ei_ < 16; ei_++) { u32 ee_ = (u32)((g.b >> (4 * ei_)) & 0xFu); if (ee_) expl_s_ += (1u << ee_); }
        if ((learn & 1) && ea && expl_s_ >= (u32)(EXPL_MINSUM)) {
#else
#ifndef EXPL_STAGE
#define EXPL_STAGE (STAGES - 1)
#endif
        if ((learn & 1) && ea && stage_of(g.b) >= (EXPL_STAGE)) {
#endif
            u64 re = rng_next(g.rng);
            if ((float)(re >> 40) * (1.0f / 16777216.0f) < EXPL_EPS) { ba = ea; br = er; }
        }
#endif
#ifdef SIB
        // sibling update (MATH.md Measurement 58): the afterstates the player does not take are never updated by
        // plain TD, and the network is far below its own one-step backup on them. One of them, drawn at random, gets
        // a one-step update here: sample a spawn, take the best reward + V after it (0 if no move is left).
        // The target does not depend on the policy, so the update is valid on any afterstate.
        // Result (journal 2026-11-10): at SIBMULT 1 the values diverge to millions within 5 minutes. The afterstates
        // after a rejected move are never visited, so nothing anchors the bootstrap (off-policy TD divergence).
#if REWARD != 0
#error SIB needs REWARD 0
#endif
        if ((learn & 1) && sib_n > 1) {
            u64 rs = rng_next(g.rng);
            int pick = (int)((rs >> 33) % (u64)(sib_n - 1));
            u64 sa = 0; u32 sar = 0;
            for (int i = 0; i < sib_n; i++) if (sib_a[i] != ba) { if (pick == 0) { sa = sib_a[i]; sar = sib_r[i]; break; } pick--; }
            if (sa) {
                u64 sb = spawn_tile(sa, g.rng);
                float sbest = 0.f; int any = 0;
                #pragma unroll
                for (int d = 0; d < 4; d++) {
                    u32 r2 = 0;
                    u64 a2 = move_s(sb, d, r2, tl, tr, sl, sr);
                    if (a2 == sb) continue;
                    float v2 = (float)r2 + value(WA, a2);
                    if (!any || v2 > sbest) { sbest = v2; any = 1; }
                }
#ifdef SIBCLAMP
                // bounded target: a rejected move is worth at most the best move of its board, r_sib + V(sib) <= best.
                // The best move is anchored by the real game, so the sibling values cannot run away.
                sbest = fminf(sbest, best - (float)sar);
#endif
                float sd = SIBMULT * (sbest - value(WA, sa));
#ifdef TC
                update_tc(WA, E, A, sa, sd, alpha, alpha2_mult);
#else
                update(WA, sa, alpha * sd, alpha2_mult);
#endif
            }
        }
#endif
#if defined(PLY3) && defined(PLY3C)
        // where the 1-ply player and the search player disagree, and the search values the 1-ply move below V:
        // pull V of that rejected afterstate down toward its search value. Only downward, only on that one afterstate.
        if ((learn & 1) && srch && c_a && c_a != ba && c_b1 < c_v) {
#ifdef TC
            update_tc(WA, E, A, c_a, PLY3C * (c_b1 - c_v), alpha, alpha2_mult);
#else
            update(WA, c_a, alpha * PLY3C * (c_b1 - c_v), alpha2_mult);
#endif
            atomicAdd(&stats[23], 1ULL);
        }
#endif
#ifdef LAMBDA
        for (int k = TRACE - 1; k > 0; k--) hh[k] = hh[k - 1];
        hh[0] = g.prev;
#endif
#if defined(POOLPUSH) && defined(POOLAFTER)
        // G2048_POOLPUSH=n (a power of two): with probability 1/n a move puts one legal afterstate that the player did
        // not take into a random slot of the afterstate range of the pool. Games restart from these (POOL_START), so
        // the positions next to the path are played and their values learned, without disturbing the game on the path.
        if (off_n > 1) { u64 rp = rng_next(g.rng);
            // G2048_POOLPUSHJ=m (a power of two): on an overdue board the probability is 1/m. Two thirds of the lost
            // games end on such a board, and the moves that get out of a jam by breaking the chain are the ones the
            // player does not take, so their values are the ones a search and a frame read wrong.
#ifdef POOLPUSHJ
            const u64 pm_ = overdue(g.b) ? (u64)(POOLPUSHJ - 1) : (u64)(POOLPUSH - 1);
#else
            const u64 pm_ = (u64)(POOLPUSH - 1);
#endif
            if ((rp & pm_) == 0) { const u32 pa_[] = {POOLAFTER}; u64 oa = off_a[(u32)(rp >> 20) % (u32)off_n];
                if (oa != ba && ((oa & (oa >> 1) & (oa >> 2) & (oa >> 3)) & 0x1111111111111111ULL) == 0)
                    pool[pa_[0] + (u32)(rp >> 32) % (pa_[1] - pa_[0])] = oa; } }
#endif
        g.prev = ba; g.score += br;
        g.b = spawn_tile(ba, g.rng);
        // restarted games: count the first 32768 when it is made (stats 21) and the deaths before it (stats 22),
        // so the live rate does not wait for the long games to end
        if ((g.flags & 5) == 1 && (g.b & (g.b >> 1) & (g.b >> 2) & (g.b >> 3) & 0x1111111111111111ULL)) { atomicAdd(&stats[21], 1ULL); g.flags |= 4; }
#ifdef STOPWIN
        // a 32768 is on the board: the game counts as won and stops (cohort mode only)
        if (g.b & (g.b >> 1) & (g.b >> 2) & (g.b >> 3) & 0x1111111111111111ULL) {
            if (g.flags & 1) { atomicAdd(&stats[19], 1ULL); atomicAdd(&stats[20], 1ULL); }
            else { atomicAdd(&stats[0], 1ULL); atomicAdd(&stats[1], (unsigned long long)g.score); atomicAdd(&stats[2 + 15], 1ULL); }
            g.flags |= 16; games[id] = g; atomicAdd(&stats[18], (unsigned long long)(moves + 1)); return;
        }
#endif
#ifdef POOLCROSS
        // G2048_POOLCROSS: the pool also takes the board on which the tile sum of a game crosses one of the SUMSPLIT sums
        // (largest tile 2^STAGE_EXP), restarted games included, so the restarts spread over the entries of all the
        // bands. A game crosses each sum once. These boards rotate through the slots from POOLBASE on; the slots below
        // POOLBASE keep the boards of the pool file (G2048_POOLFILE), and pool_n starts at POOLBASE.
        if (pool_size > POOLBASE) {
            u32 mxc = 0, s1 = 0;
            for (int i = 0; i < 16; i++) { u32 e = (u32)((g.b >> (4 * i)) & 0xF); mxc = max(mxc, e); s1 += e ? (1u << e) : 0u; }
            if ((int)mxc == STAGE_EXP) {
                u32 s0 = 0;
                for (int i = 0; i < 16; i++) { u32 e = (u32)((ba >> (4 * i)) & 0xF); s0 += e ? (1u << e) : 0u; }
                const u32 cr[] = {SUMSPLIT}; int hit = 0;
                for (int i = 0; i < (int)(sizeof(cr) / sizeof(u32)); i++) hit |= (s0 < cr[i] && s1 >= cr[i]);
                if (hit) { unsigned int k = atomicAdd(pool_n, 1u); pool[POOLBASE + (k - POOLBASE) % (unsigned int)(pool_size - POOLBASE)] = g.b; }
            }
        }
#endif
        if (pool_size > 0 && !(g.flags & 2)) {
            u32 mx = 0;
            for (int i = 0; i < 16; i++) mx = max(mx, (u32)((g.b >> (4 * i)) & 0xF));
#ifdef POOLSTAGE
            // the pool takes a board when it first holds a 2^STAGE_EXP and a 2^(STAGE_EXP-1): the entry of the third stage
            u32 h13 = 0;
            for (int i = 0; i < 16; i++) h13 |= (u32)(((g.b >> (4 * i)) & 0xF) == STAGE_EXP - 1);
            if ((int)mx >= STAGE_EXP && h13) { unsigned int k = atomicAdd(pool_n, 1u); pool[k % pool_size] = g.b; g.flags |= 2; }
#elif defined(POOLSUM)
            // the pool takes a board when its largest tile is the 2^STAGE_EXP and its tile sum first reaches POOLSUM
            u32 psum = 0;
            for (int i = 0; i < 16; i++) { u32 e = (u32)((g.b >> (4 * i)) & 0xF); psum += e ? (1u << e) : 0u; }
            if ((int)mx == STAGE_EXP && psum >= POOLSUM) { unsigned int k = atomicAdd(pool_n, 1u); pool[k % pool_size] = g.b; g.flags |= 2; }
#else
            if ((int)mx >= pool_exp) { unsigned int k = atomicAdd(pool_n, 1u); pool[k % pool_size] = g.b; g.flags |= 2; }
#endif
        }
        moves++;
    }
    games[id] = g;
#ifdef LAMBDA
    for (int k = 0; k < TRACE; k++) hist[(size_t)id * TRACE + k] = hh[k];
#endif
    atomicAdd(&stats[18], (unsigned long long)moves);
}
