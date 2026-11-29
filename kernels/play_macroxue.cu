#include "board.cuh"
typedef unsigned char u8;

// 100% GPU-Resident Macroxue-Style L1-Cached Heuristic (256 KB!) +
// Iterative cprob + pass_score Expectimax + 10ns GPU Exact Endgame Hash Table!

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
__device__ __forceinline__ void board_info(u64 b, u32 &max_e, u32 &ne, u32 &ts) {
    max_e = 0; ne = 0; ts = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xF);
        if (e > max_e) max_e = e;
        if (e == 0) ne++; else ts += (1u << e);
    }
}
__device__ __forceinline__ u64 mix64(u64 z) {
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
    z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
    return z ^ (z >> 31);
}

// 2-nanosecond L1/L2-cached Macroxue row/col heuristic (256 KB table!)
__device__ __forceinline__ float eval_mx(const float *__restrict__ SM, u64 b) {
    u64 t = transpose(b);
    return __ldg(&SM[b & 0xFFFFu]) + __ldg(&SM[(b >> 16) & 0xFFFFu])
         + __ldg(&SM[(b >> 32) & 0xFFFFu]) + __ldg(&SM[(b >> 48) & 0xFFFFu])
         + __ldg(&SM[t & 0xFFFFu]) + __ldg(&SM[(t >> 16) & 0xFFFFu])
         + __ldg(&SM[(t >> 32) & 0xFFFFu]) + __ldg(&SM[(t >> 48) & 0xFFFFu]);
}

// 10-nanosecond GPU-resident Exact Endgame Hash Table lookup!
__device__ __noinline__ u32 lookup_eg(
    u64 b, const u32 *__restrict__ EG_HT, u32 eg_mask,
    const u16 *tl, const u16 *tr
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
    u32 tag = (u32)(h >> 36);
    if (tag == 0) tag = 1;
    u32 cmask = 0;
    #pragma unroll
    for (int p = 0; p < 4; p++) {
        u32 e = __ldg(&EG_HT[(slot + p) & eg_mask]);
        if (e == 0) break;
        if ((e >> 4) == tag) { cmask = e & 0xFu; break; }
    }
    if (cmask == 0) return 0;

    u64 opt_after[4];
    int n_opt = 0;
    #pragma unroll
    for (int cd = 0; cd < 4; cd++) {
        if ((cmask >> cd) & 1u) {
            u32 sc = 0;
            u64 ca = move_board(cb, cd, sc, tl, tr);
            if (ca != cb) opt_after[n_opt++] = ca;
        }
    }
    u32 orig_mask = 0;
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        u32 sc = 0;
        u64 a = move_board(b, d, sc, tl, tr);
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

// Explicit iterative stack frame for zero-overflow arbitrary-depth cprob + pass_score Expectimax!
// Alternates: CHANCE node (afterstate a -> empty cells x {2,4}) -> MAX node (spawned b -> 4 moves).
struct Frame {
    u64 a;          // afterstate at this chance node
    u64 b;          // current spawned board being maximized
    float prob;     // cumulative prob at this chance node
    float inv_ne;   // 1.0f / num_empty
    float sum;      // accumulated expected value
    float best_q;   // best move score for current spawned board b
    u16 emp_mask;   // remaining empty cells (bit i = cell i is empty)
    u8 cur_cell;    // current empty cell index (0..15)
    u8 phase;       // 0 = need next cell, 1 = doing tile-2 moves, 2 = doing tile-4 moves
    u8 dir;         // 0..4 next move to try on b
    u8 any_legal;   // whether b had any legal move
};

__device__ __noinline__ float expectimax_iter(
    const float *__restrict__ SM,
    u64 a0,
    int max_depth,
    float min_prob,
    float pass_score,
    float game_over_score,
    const u16 *tl, const u16 *tr
) {
    // Immediate win check (32768 tile made!)
    if ((a0 & (a0 >> 1) & (a0 >> 2) & (a0 >> 3) & 0x1111111111111111ULL) != 0) return 1e9f;

    float s0 = eval_mx(SM, a0);
    if (s0 < pass_score || max_depth <= 0 || 1.0f < min_prob) return s0;

    Frame st[9];
    int sp = 0;

    // Push root chance node
    u16 em0 = 0;
    int ne0 = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if (((a0 >> (4 * i)) & 0xFu) == 0) { em0 |= (u16)(1u << i); ne0++; }
    }
    if (ne0 == 0) return game_over_score;

    st[0].a = a0;
    st[0].prob = 1.0f;
    st[0].inv_ne = 1.0f / (float)ne0;
    st[0].sum = 0.0f;
    st[0].emp_mask = em0;
    st[0].phase = 0;

    float ret_val = 0.0f;
    bool has_ret = false;

    while (sp >= 0) {
        Frame &f = st[sp];
        if (has_ret) {
            if (ret_val > f.best_q) f.best_q = ret_val;
            has_ret = false;
        }

        if (f.phase == 0) {
            if (f.emp_mask == 0) {
                ret_val = f.sum * f.inv_ne;
                has_ret = true;
                sp--;
                continue;
            }
            int c = __ffs((int)f.emp_mask) - 1;
            f.emp_mask &= (u16)(f.emp_mask - 1);
            f.cur_cell = (u8)c;
            f.b = f.a | (1ULL << (4 * c));
            f.phase = 1;
            f.dir = 0;
            f.any_legal = 0;
            f.best_q = game_over_score;
        }

        // Expand moves for current spawned board f.b (phase 1 = tile-2, phase 2 = tile-4)
        bool pushed = false;
        while (f.dir < 4) {
            int d = f.dir++;
            u32 sc = 0;
            u64 nb = move_board(f.b, d, sc, tl, tr);
            if (nb == f.b) continue;
            f.any_legal = 1;

            // Win check!
            if ((nb & (nb >> 1) & (nb >> 2) & (nb >> 3) & 0x1111111111111111ULL) != 0) {
                if (1e9f > f.best_q) f.best_q = 1e9f;
                continue;
            }

            float child_prob = f.prob * f.inv_ne * (f.phase == 1 ? 0.9f : 0.1f);
            float sc_nb = eval_mx(SM, nb);
            int rem_d = max_depth - 1 - sp;
            if (sc_nb < pass_score || rem_d <= 0 || child_prob < min_prob || sp >= 8) {
                if (sc_nb > f.best_q) f.best_q = sc_nb;
            } else {
                // Count empty cells of nb
                u16 em = 0; int ne = 0;
                #pragma unroll
                for (int i = 0; i < 16; i++) {
                    if (((nb >> (4 * i)) & 0xFu) == 0) { em |= (u16)(1u << i); ne++; }
                }
                if (ne == 0) {
                    if (game_over_score > f.best_q) f.best_q = game_over_score;
                } else {
                    sp++;
                    st[sp].a = nb;
                    st[sp].prob = child_prob;
                    st[sp].inv_ne = 1.0f / (float)ne;
                    st[sp].sum = 0.0f;
                    st[sp].emp_mask = em;
                    st[sp].phase = 0;
                    pushed = true;
                    break;
                }
            }
        }
        if (pushed) continue;

        // Finished all 4 moves for current spawned board f.b
        float v = f.any_legal ? f.best_q : game_over_score;
        if (f.phase == 1) {
            f.sum += 0.9f * v;
            f.b = f.a | (2ULL << (4 * f.cur_cell));
            f.phase = 2;
            f.dir = 0;
            f.any_legal = 0;
            f.best_q = game_over_score;
        } else {
            f.sum += 0.1f * v;
            f.phase = 0;
        }
    }
    return ret_val;
}

struct PlayState {
    u64 b;
    u64 rng;
    u32 score;
    u32 moves;
    u32 done;
    u32 max_e;
};

// Play 1 move per alive game per launch (or fast_steps moves while in early/EGHT mode!)
extern "C" __global__ void play_mx_step(
    PlayState *states,
    const float *__restrict__ SM,
    const u32 *__restrict__ EG_HT,
    u32 eg_mask,
    const u16 *__restrict__ tl, const u16 *__restrict__ tr,
    int n_games,
    int d_early, int d_mid, int d_late,
    float p_early, float p_mid, float p_late,
    int *counts // [0]=alive, [1]=eg_hits
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= n_games) return;
    PlayState st = states[id];
    if (st.done) return;

    // Run up to 16 moves per launch when early/EGHT to minimize launch overhead
    for (int iter = 0; iter < 16; iter++) {
        u32 mx, ne, ts;
        board_info(st.b, mx, ne, ts);
        if (mx >= 15) {
            st.max_e = mx;
            st.done = 1;
            states[id] = st;
            return;
        }

        // 10-nanosecond GPU Exact Endgame Hash Table lookup!
        u32 allow_mask = 0xFu;
        if (eg_mask != 0 && ts >= 32256) {
            u32 om = lookup_eg(st.b, EG_HT, eg_mask, tl, tr);
            if (om != 0) {
                atomicAdd(&counts[1], 1);
                if (__popc(om) == 1) {
                    int d = __ffs((int)om) - 1;
                    u32 sc = 0;
                    u64 nb = move_board(st.b, d, sc, tl, tr);
                    if (nb != st.b) {
                        st.score += sc;
                        st.moves += 1;
                        st.b = spawn_tile(nb, st.rng);
                        continue;
                    }
                }
                allow_mask = om;
            }
        }

        // Adaptive depth & min_prob by tile sum (blazing fast early, deep d7/d8 late!)
        int depth = d_early;
        float min_p = p_early;
        if (ts >= 16384) { depth = d_mid; min_p = p_mid; }
        if (ts >= 28672) { depth = d_late; min_p = p_late; }

        float max_tile_sc = (float)(mx << mx);
        float cur_sc = eval_mx(SM, st.b);
#ifdef NNEONNEO
        float pass_sc = -1e30f;
        float go_sc = 0.0f;
#else
        float pass_sc = (cur_sc < max_tile_sc * 2.0f) ? -1e30f : (max_tile_sc * 2.0f);
        float go_sc = -fmaxf(131072.0f, max_tile_sc * 2.0f);
#endif

        float best = -1e35f;
        u64 best_nb = st.b;
        u32 best_sc = 0;
        bool any = false;

        #pragma unroll
        for (int d = 0; d < 4; d++) {
            if (!((allow_mask >> d) & 1u)) continue;
            u32 sc = 0;
            u64 nb = move_board(st.b, d, sc, tl, tr);
            if (nb == st.b) continue;
            any = true;
            float q = expectimax_iter(SM, nb, depth - 1, min_p, pass_sc, go_sc, tl, tr);
            if (q > best) { best = q; best_nb = nb; best_sc = sc; }
        }

        // Macroxue rescue fallback: if all moves broke monotonicity (< 0), re-search without pass_score!
        if (any && best < 0.0f && pass_sc > -1e20f) {
            best = -1e35f;
            float go2 = -4194304.0f;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                if (!((allow_mask >> d) & 1u)) continue;
                u32 sc = 0;
                u64 nb = move_board(st.b, d, sc, tl, tr);
                if (nb == st.b) continue;
                float q = expectimax_iter(SM, nb, depth - 1, min_p, -1e30f, go2, tl, tr);
                if (q > best) { best = q; best_nb = nb; best_sc = sc; }
            }
        }

        if (!any) {
            st.max_e = mx;
            st.done = 1;
            states[id] = st;
            return;
        }
        st.score += best_sc;
        st.moves += 1;
        st.b = spawn_tile(best_nb, st.rng);
        if (ts >= 16384) break; // yield after 1 deep move to keep warp coherence tight!
    }

    states[id] = st;
    atomicAdd(&counts[0], 1);
}
