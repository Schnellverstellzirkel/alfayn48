#include "board.cuh"
// TD(0) afterstate learning of an n-tuple network, one game per thread, Hogwild updates on shared weights.
// Network: 4 base 6-tuples x 8 board symmetries = 32 features; value = sum of their weights.
#ifndef TS
#define TS 6
#endif
#define T6 (1ull << (4 * TS))   // 16^TS entries per tuple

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
__constant__ int pats[NP * TS] = PATS;
// the NP tuple indices of one oriented board
__device__ __forceinline__ void idx4(u64 x, u32 *o) {
    #pragma unroll
    for (int p = 0; p < NP; p++) {
        u32 i = 0;
        #pragma unroll
        for (int j = 0; j < TS; j++) i |= (u32)((x >> (4 * pats[p * TS + j])) & 0xF) << (4 * j);
        o[p] = i;
    }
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
    #pragma unroll
    u32 has13 = 0;
    for (int i = 0; i < 16; i++) { u32 e = (u32)((b >> (4 * i)) & 0xF); mx = max(mx, e); has13 |= (e == STAGE_EXP - 1); }
#if STAGES == 3
    // TDL2048's 3 stages: no 16384 / a 16384 / a 16384 and an 8192
    return mx >= STAGE_EXP ? (has13 ? 2 : 1) : 0;
#else
    return mx >= STAGE_EXP ? 1 : 0;
#endif
#endif
}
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
__device__ __forceinline__ float value(const WT *__restrict__ W0, u64 b) {
    const WT *W = W0 + (size_t)stage_of(b) * NP * T6;
    u64 s[8]; syms(b, s);
    WT v = 0;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u32 o[NP]; idx4(s[k], o);
        #pragma unroll
        for (int t = 0; t < NP; t++) v += LOADW(&W[t * T6 + o[t]]);
    }
    return (float)v;
}
__device__ __forceinline__ void update(WT *W0, u64 b, float d, float alpha2_mult) {
    int st = stage_of(b);
    WT *W = W0 + (size_t)st * NP * T6;
    if (st == STAGES - 1 && st > 0) d *= alpha2_mult;   // G2048_ALPHA2 sets the rate of the last stage
    u64 s[8]; syms(b, s);
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u32 o[NP]; idx4(s[k], o);
        #pragma unroll
        for (int t = 0; t < NP; t++) {
#ifdef ATOMIC
            atomicAdd(&W[t * T6 + o[t]], (WT)d);
#else
            W[t * T6 + o[t]] += d;   // Hogwild: lost updates are rare and harmless
#endif
        }
    }
}
// temporal coherence (Beal and Smith; Jaskowski 2018): each weight's own rate = |sum of its errors| / sum of |errors|
// E and A are WT too: a float32 sum of |errors| stops counting errors below 2^-24 of itself (MATH.md Lemma 14)
__device__ __forceinline__ void update_tc(WT *W0, WT *E0, WT *A0, u64 b, float delta, float alpha) {
    size_t off = (size_t)stage_of(b) * NP * T6;
    WT *W = W0 + off; WT *E = E0 + off, *A = A0 + off;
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
            W[i] += alpha * rate * delta;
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
                                  u64 *pool, unsigned int *pool_n, int pool_size, float restart_p, int pool_exp, float alpha2_mult, WT *E, WT *A) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= n) return;
    Game g = games[id];
    u32 moves = 0;
    for (int s = 0; s < steps; s++) {
        float best = -1e30f, bv = 0.f, brr = 0.f; u64 ba = 0; u32 br = 0;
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
#endif
            float va = value(WA, a), v = rr + va;
            if (v > best) { best = v; bv = va; ba = a; br = r; brr = rr; }
        }
#ifdef DOUBLE
        if (ba) best = brr + value(WB, ba);
#endif
        if (ba == 0) {   // no legal move: game over
            if (learn && g.prev) {
#ifdef TC
                update_tc(WA, E, A, g.prev, 0.f - PV(g), alpha);
#else
                update(WA, g.prev, alpha * (0.f - PV(g)), alpha2_mult);
#endif
            }
            u32 mx = 0;
            for (int i = 0; i < 16; i++) mx = max(mx, (u32)((g.b >> (4 * i)) & 0xF));
            if (g.flags & 1) {
                atomicAdd(&stats[19], 1ULL); if (mx >= 15) atomicAdd(&stats[20], 1ULL);
            } else {
                atomicAdd(&stats[0], 1ULL); atomicAdd(&stats[1], (unsigned long long)g.score);
                atomicAdd(&stats[2 + mx], 1ULL);
            }
            g.prev = 0; g.score = 0; g.flags = 0;
            unsigned int pn = pool_size > 0 ? *(volatile unsigned int *)pool_n : 0;
            u64 r = rng_next(g.rng);
            if (pn > 0 && (float)(r >> 40) * (1.0f / 16777216.0f) < restart_p) {
                // late-game restart: continue from a board some game reached when it first made a big tile
                g.b = pool[(u32)(r & 0xFFFFFFFF) % min(pn, (unsigned int)pool_size)]; g.flags = 3;
            } else {
                g.b = spawn_tile(spawn_tile(0, g.rng), g.rng);
            }
            continue;
        }
        if (learn && g.prev) {
#ifdef TC
            update_tc(WA, E, A, g.prev, best - PV(g), alpha);
#else
            update(WA, g.prev, alpha * (best - PV(g)), alpha2_mult);
#endif
        }
        g.prev = ba; g.score += br;
        g.b = spawn_tile(ba, g.rng);
        if (pool_size > 0 && !(g.flags & 2)) {
            u32 mx = 0;
            for (int i = 0; i < 16; i++) mx = max(mx, (u32)((g.b >> (4 * i)) & 0xF));
            if ((int)mx >= pool_exp) { unsigned int k = atomicAdd(pool_n, 1u); pool[k % pool_size] = g.b; g.flags |= 2; }
        }
        moves++;
    }
    games[id] = g;
    atomicAdd(&stats[18], (unsigned long long)moves);
}
