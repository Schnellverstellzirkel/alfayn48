#include "board.cuh"

// Zero-Collision Base-B Anonymous-Wall Logistic P(win) GPU Trainer & Evaluator!
// Maps tiles >= (BASE - 1) to WALL = (BASE - 1), keeping 0..(BASE-2) 100% exact.
// Exact 8x6-tuple table of size 8 * BASE^6 floats (28.3 MB FP16 for B=11, 47.8 MB for B=12).
// Trained directly on P(win) via Backward TD(lambda) Logistic Cross-Entropy!

#ifndef BASE
#define BASE 12
#endif

#ifndef GOAL_EXP
#define GOAL_EXP 15
#endif

#define NP 8
#define TS 6
#define B1 (BASE)
#define B2 (BASE * BASE)
#define B3 (BASE * BASE * BASE)
#define B4 (BASE * BASE * BASE * BASE)
#define B5 (BASE * BASE * BASE * BASE * BASE)
#define TSIZE ((size_t)(BASE) * (BASE) * (BASE) * (BASE) * (BASE) * (BASE))

__constant__ int pats[NP * TS] = {
    0,1,2,4,5,6,   4,5,6,7,8,9,   0,1,2,3,4,5,   2,3,4,5,6,9,
    0,1,2,5,9,10,  3,4,5,6,7,8,   1,3,4,5,6,7,   0,1,4,8,9,10
};

__device__ __forceinline__ u64 flip_h(u64 b) {
    return ((b & 0x000F000F000F000FULL) << 12) | ((b & 0x000F000F000F000FULL << 4) << 4) |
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

__device__ __forceinline__ u32 max_tile(u64 b) {
    u32 mx = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xF);
        if (e > mx) mx = e;
    }
    return mx;
}

__device__ __forceinline__ u32 count_empty(u64 b) {
    u32 ne = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if (((b >> (4 * i)) & 0xF) == 0) ne++;
    }
    return ne;
}

__device__ __forceinline__ u32 map_e(u64 sb, int cell) {
    u32 e = (u32)((sb >> (4 * cell)) & 0xF);
    return (e >= (u32)(BASE - 1)) ? (u32)(BASE - 1) : e;
}

__device__ __forceinline__ u32 tuple_idx(u64 sb, int p) {
    const int *c = &pats[p * TS];
    return map_e(sb, c[0])
         + map_e(sb, c[1]) * B1
         + map_e(sb, c[2]) * B2
         + map_e(sb, c[3]) * B3
         + map_e(sb, c[4]) * B4
         + map_e(sb, c[5]) * B5;
}

__device__ __forceinline__ float sigmoidf_clamped(float x) {
    if (x > 12.0f) x = 12.0f;
    if (x < -12.0f) x = -12.0f;
    return 1.0f / (1.0f + __expf(-x));
}

__device__ __forceinline__ float eval_logit(u64 b, const float *__restrict__ W) {
    u64 s[8];
    syms(b, s);
    float acc = 0.0f;
    #pragma unroll
    for (int p = 0; p < NP; p++) {
        const float *Wp = W + (size_t)p * TSIZE;
        #pragma unroll
        for (int k = 0; k < 8; k++) {
            acc += __ldg(&Wp[tuple_idx(s[k], p)]);
        }
    }
    return acc;
}

__device__ __forceinline__ float eval_pwin(u64 b, const float *__restrict__ W) {
    if (max_tile(b) >= GOAL_EXP) return 1.0f;
    return sigmoidf_clamped(eval_logit(b, W));
}

__device__ __forceinline__ void update_board(u64 b, float delta, float *__restrict__ W) {
    u64 s[8];
    syms(b, s);
    #pragma unroll
    for (int p = 0; p < NP; p++) {
        float *Wp = W + (size_t)p * TSIZE;
        #pragma unroll
        for (int k = 0; k < 8; k++) {
            atomicAdd(&Wp[tuple_idx(s[k], p)], delta);
        }
    }
}

__device__ __forceinline__ float max_1ply_pwin(
    u64 b, const float *__restrict__ W, const u16 *tl, const u16 *tr
) {
    float best = 0.0f;
    bool any = false;
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        u32 sc = 0;
        u64 nb = move_board(b, d, sc, tl, tr);
        if (nb == b) continue;
        any = true;
        float v = eval_pwin(nb, W);
        if (v > best) best = v;
    }
    return any ? best : 0.0f;
}

// Expected P(win) after spawning a tile on afterstate `a` and playing 1-ply optimal
__device__ __noinline__ float chance_1ply_pwin(
    u64 a, const float *__restrict__ W, const u16 *tl, const u16 *tr
) {
    if (max_tile(a) >= GOAL_EXP) return 1.0f;
    float sum = 0.0f;
    int ne = 0;
    for (int i = 0; i < 16; i++) {
        if (((a >> (4 * i)) & 0xF) != 0) continue;
        ne++;
        float v2 = max_1ply_pwin(a | (1ULL << (4 * i)), W, tl, tr);
        float v4 = max_1ply_pwin(a | (2ULL << (4 * i)), W, tl, tr);
        sum += 0.9f * v2 + 0.1f * v4;
    }
    return (ne > 0) ? (sum / (float)ne) : 0.0f;
}

// 3-ply Expectimax (chance -> max -> chance -> max_1ply) for high-accuracy evaluation!
__device__ __noinline__ float chance_2ply_pwin(
    u64 a, const float *__restrict__ W, const u16 *tl, const u16 *tr, float p_cut
) {
    if (max_tile(a) >= GOAL_EXP) return 1.0f;
    int ne = count_empty(a);
    if (ne == 0) return 0.0f;
    float inv_ne = 1.0f / (float)ne;
    float sum = 0.0f;
    for (int i = 0; i < 16; i++) {
        if (((a >> (4 * i)) & 0xF) != 0) continue;
        // 2-spawn (prob 0.9 / ne)
        {
            u64 b2 = a | (1ULL << (4 * i));
            float best = 0.0f;
            for (int d = 0; d < 4; d++) {
                u32 sc = 0;
                u64 nb = move_board(b2, d, sc, tl, tr);
                if (nb == b2) continue;
                float v = chance_1ply_pwin(nb, W, tl, tr);
                if (v > best) best = v;
            }
            sum += 0.9f * best;
        }
        // 4-spawn (prob 0.1 / ne): prune to 1-ply if prob < p_cut
        {
            u64 b4 = a | (2ULL << (4 * i));
            float best = 0.0f;
            if (0.1f * inv_ne >= p_cut) {
                for (int d = 0; d < 4; d++) {
                    u32 sc = 0;
                    u64 nb = move_board(b4, d, sc, tl, tr);
                    if (nb == b4) continue;
                    float v = chance_1ply_pwin(nb, W, tl, tr);
                    if (v > best) best = v;
                }
            } else {
                best = max_1ply_pwin(b4, W, tl, tr);
            }
            sum += 0.1f * best;
        }
    }
    return sum * inv_ne;
}

__device__ __forceinline__ u32 board_sum(u64 b) {
    u32 ts = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xF);
        if (e > 0) ts += (1u << e);
    }
    return ts;
}

// Kernel 1: Self-Play Backward TD(lambda) Logistic Cross-Entropy Training!
extern "C" __global__ void train_episodes(
    float *__restrict__ W,
    const u64 *__restrict__ pool,
    int n_pool,
    const u16 *__restrict__ tl, const u16 *__restrict__ tr,
    u64 *__restrict__ traj_b,
    float *__restrict__ traj_p,
    u16 *__restrict__ traj_sc,
    int max_steps,
    u64 *__restrict__ rngs,
    int n_envs,
    int use_2ply,
    float lr,
    float lambda,
    float eps,
    float shape_w, // >0 during warmup: dense progress shaping on loss; 0.0 = pure exact P(win)
    int *__restrict__ stats // [0]=wins, [1]=total_moves
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= n_envs) return;

    u64 rng = rngs[id];
    u64 b = pool[(size_t)(rng_next(rng) % (u64)n_pool)];
    // Random symmetry augmentation of starting board!
    u64 sy[8];
    syms(b, sy);
    b = sy[rng_next(rng) & 7ULL];
    u32 start_sum = board_sum(b);

    u64 *tb = traj_b + (size_t)id * max_steps;
    float *tp = traj_p + (size_t)id * max_steps;
    u16 *tsc = traj_sc + (size_t)id * max_steps;

    int len = 0;
    int won = 0;

    for (int step = 0; step < max_steps; step++) {
        if (max_tile(b) >= GOAL_EXP) { won = 1; break; }

        int legal_n = 0;
        u64 legal_nb[4];
        u32 legal_sc[4];
        int best_i = 0;
        float best_v = -1.0f;

        #pragma unroll
        for (int d = 0; d < 4; d++) {
            u32 sc = 0;
            u64 nb = move_board(b, d, sc, tl, tr);
            if (nb == b) continue;
            float v;
            if (max_tile(nb) >= GOAL_EXP) {
                v = 2.0f;
            } else {
                v = (use_2ply && count_empty(nb) <= 3)
                    ? chance_1ply_pwin(nb, W, tl, tr)
                    : eval_pwin(nb, W);
            }
            legal_nb[legal_n] = nb;
            legal_sc[legal_n] = sc;
            if (v > best_v) { best_v = v; best_i = legal_n; }
            legal_n++;
        }
        if (legal_n == 0) break;

        // Epsilon-greedy exploration for better state-space coverage
        int pick = best_i;
        if (eps > 0.0f && legal_n > 1) {
            float u = (float)(rng_next(rng) & 0xFFFFu) * (1.0f / 65536.0f);
            if (u < eps) {
                pick = (int)(rng_next(rng) % (u64)legal_n);
            }
        }

        u64 nb = legal_nb[pick];
        u32 pick_sc = legal_sc[pick];
        if (max_tile(nb) >= GOAL_EXP) {
            won = 1;
            break;
        }

        // Record afterstate, its current predicted P(win), and exact merge score
        tb[len] = nb;
        tp[len] = eval_pwin(nb, W);
        tsc[len] = (u16)(pick_sc > 65535u ? 65535u : pick_sc);
        len++;

        b = spawn_tile(nb, rng);
    }

    // Backward TD(lambda) Logistic Cross-Entropy update!
    // Phase 1 (shape_w > 0): dense merge-score shaping (ZERO stalling incentive!)
    // Phase 2 (shape_w == 0): 100% pure exact unbiased P(win) (Z = 1.0 on win, 0.0 on death)!
    float G = won ? 1.0f : 0.0f;
    if (!won && shape_w > 0.0f) {
        u32 end_sum = board_sum(b);
        float goal_sum = (float)(1u << GOAL_EXP);
        float denom = (goal_sum > (float)start_sum + 64.0f) ? (goal_sum - (float)start_sum) : 64.0f;
        float prog = ((float)end_sum - (float)start_sum) / denom;
        if (prog < 0.0f) prog = 0.0f;
        if (prog > 0.90f) prog = 0.90f;
        G = shape_w * prog;
    }

    for (int t = len - 1; t >= 0; t--) {
        if (t < len - 1) {
            float r_step = (shape_w > 0.0f) ? (shape_w * (float)tsc[t + 1] * (1.0f / 4096.0f)) : 0.0f;
            G = (1.0f - lambda) * tp[t + 1] + lambda * G + r_step;
            if (G > 0.999f) G = 0.999f;
        }
        float err = G - tp[t];
        float delta = lr * err * (1.0f / 64.0f);
        update_board(tb[t], delta, W);
    }

    rngs[id] = rng;
    atomicAdd(&stats[0], won);
    atomicAdd(&stats[1], len);
}

// Kernel 2: Exact Held-Out Pool Evaluation at 1-ply, 2-ply, or Adaptive 2/3-ply!
extern "C" __global__ void eval_pool(
    const float *__restrict__ W,
    const u64 *__restrict__ pool,
    int n_pool,
    const u16 *__restrict__ tl, const u16 *__restrict__ tr,
    int n_games,
    u64 seed,
    int mode, // 1 = 1-ply, 2 = 2-ply, 3 = adaptive 2/3-ply (3-ply when empty <= 2)
    float p_cut,
    int *__restrict__ stats // [0]=wins, [1]=total_moves
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= n_games) return;

    u64 rng = seed ^ ((u64)(id + 1) * 0x9e3779b97f4a7c15ULL);
    u64 b = pool[id % n_pool];

    int won = 0;
    int moves = 0;
    for (int step = 0; step < 2048; step++) {
        if (max_tile(b) >= GOAL_EXP) { won = 1; break; }
        u32 ne = count_empty(b);
        u64 best_nb = b;
        float best_v = -1.0f;
        bool any = false;

        #pragma unroll
        for (int d = 0; d < 4; d++) {
            u32 sc = 0;
            u64 nb = move_board(b, d, sc, tl, tr);
            if (nb == b) continue;
            any = true;
            float v;
            if (max_tile(nb) >= GOAL_EXP) {
                v = 2.0f;
            } else if (mode == 1) {
                v = eval_pwin(nb, W);
            } else if (mode == 2) {
                v = chance_1ply_pwin(nb, W, tl, tr);
            } else {
                v = (ne <= 2) ? chance_2ply_pwin(nb, W, tl, tr, p_cut) : chance_1ply_pwin(nb, W, tl, tr);
            }
            if (v > best_v) { best_v = v; best_nb = nb; }
        }
        if (!any) break;
        moves++;
        if (max_tile(best_nb) >= GOAL_EXP) { won = 1; break; }
        b = spawn_tile(best_nb, rng);
    }

    atomicAdd(&stats[0], won);
    atomicAdd(&stats[1], moves);
}
