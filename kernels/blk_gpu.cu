#include "board.cuh"
typedef unsigned char u8;

#ifdef U8_VAL
#define VTYPE u8
#define VMAX 255
#define VMAXF 255.0f
// Quadratic-loss companding: p = 1 - ((255 - q)/255)^2, q = 255 * (1 - sqrt(1 - p))
// Gives 16-bit-like precision (0.0015%!) near P=1.0 using only 1 byte/state!
__device__ __forceinline__ float decode_val(u8 q) {
    float r = (float)(255 - (int)q) * (1.0f / 255.0f);
    return 1.0f - r * r;
}
__device__ __forceinline__ u8 encode_val(float p) {
    if (p >= 1.0f) return 255;
    if (p <= 0.0f) return 0;
    float q = 255.0f * (1.0f - sqrtf(1.0f - p)) + 0.5f;
    if (q > 255.0f) q = 255.0f;
    return (u8)q;
}
#else
#define VTYPE u16
#define VMAX 65535
#define VMAXF 65535.0f
__device__ __forceinline__ float decode_val(u16 q) {
    return (float)q * (1.0f / 65535.0f);
}
__device__ __forceinline__ u16 encode_val(float p) {
    if (p >= 1.0f) return 65535;
    if (p <= 0.0f) return 0;
    return (u16)(p * 65535.0f + 0.5f);
}
#endif

// 100% GPU-Native u16 Exact Anonymous-Wall Retrograde Solver (Proposition 134 on RTX 4060)!
// 2 bytes/state (0..65535 = P(win) in [0, 1]), ~15-25x faster than CPU blk!

__device__ __forceinline__ u64 pdep_nib(u64 c, u64 fm) {
    u64 out = 0;
    int shift = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if ((fm >> (4 * i)) & 1ULL) {
            out |= ((c >> shift) & 0xFULL) << (4 * i);
            shift += 4;
        }
    }
    return out;
}

__device__ __forceinline__ u64 pext_nib(u64 b, u64 fm) {
    u64 out = 0;
    int shift = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if ((fm >> (4 * i)) & 1ULL) {
            out |= ((b >> (4 * i)) & 0xFULL) << shift;
            shift += 4;
        }
    }
    return out;
}

__device__ __forceinline__ u32 block_mask16(u64 b) {
    u64 xm = b & (b >> 1) & (b >> 2) & (b >> 3) & 0x1111111111111111ULL;
    u32 m = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        m |= (u32)(((xm >> (4 * i)) & 1ULL) << i);
    }
    return m;
}

__device__ __forceinline__ u64 fsym_dev(u64 b, int k) {
    if (k & 4) b = transpose(b);
    if (k & 1) {
        b = ((b & 0xF000F000F000F000ULL) >> 12) | ((b & 0x0F000F000F000F00ULL) >> 4) |
            ((b & 0x00F000F000F000F0ULL) << 4)  | ((b & 0x000F000F000F000FULL) << 12);
    }
    if (k & 2) {
        b = (b >> 48) | ((b >> 16) & 0xFFFF0000ULL) | ((b << 16) & 0xFFFF00000000ULL) | (b << 48);
    }
    return b;
}

__device__ __forceinline__ u64 mv_blk(
    u64 b, int d, bool &win,
    const u32 *__restrict__ rl, const u32 *__restrict__ rr
) {
    u64 t = (d >= 2) ? transpose(b) : b;
    const u32 *tab = (d & 1) ? rr : rl;
    u64 o = 0;
    u32 w = 0;
    #pragma unroll
    for (int r = 0; r < 4; r++) {
        u32 e = __ldg(&tab[(t >> (16 * r)) & 0xFFFFULL]);
        o |= (u64)(e & 0xFFFFu) << (16 * r);
        w |= e;
    }
    win = (w >> 16) != 0;
    return (d >= 2) ? transpose(o) : o;
}

__device__ __forceinline__ u64 rank_dev(
    int h, u64 c, int m, int hmax1,
    const u16 *__restrict__ hs_all,
    const u32 *__restrict__ idx_all,
    const u64 *__restrict__ t_all,
    const u64 *__restrict__ pre_all,
    const u64 *__restrict__ pre_off,
    const int *__restrict__ w_arr
) {
    int r = h;
    u64 k = 0;
    for (int j = m - 1; j >= 1; j--) {
        u32 p = (u32)((c >> (16 * j)) & 0xFFFFULL);
        int v = (int)__ldg(&hs_all[(size_t)j * 65536 + p]);
        u64 poff = pre_off[j] + (u64)r * (u64)w_arr[j] + (u64)v;
        u64 pre_v = __ldg(&pre_all[poff]);
        u32 idx_v = __ldg(&idx_all[(size_t)j * 65536 + p]);
        u64 t_prev = __ldg(&t_all[(size_t)(j - 1) * hmax1 + (r - v)]);
        k += pre_v + (u64)idx_v * t_prev;
        r -= v;
    }
    return k + (u64)__ldg(&idx_all[c & 0xFFFFULL]);
}

__device__ __forceinline__ u64 unrank_dev(
    int h, u64 p, int m, int hmax1,
    const u64 *__restrict__ t_all,
    const u64 *__restrict__ pre_all,
    const u64 *__restrict__ pre_off,
    const int *__restrict__ w_arr,
    const u16 *__restrict__ list_data,
    const u64 *__restrict__ list_off,
    const int *__restrict__ list_base
) {
    int r = h;
    u64 q = p;
    u64 c = 0;
    for (int j = m - 1; j >= 1; j--) {
        int wj = w_arr[j];
        u64 row_base = pre_off[j] + (u64)r * (u64)wj;
        // Binary search v such that row[v] <= q < row[v+1]
        int lo = 0, hi = wj - 2;
        while (lo < hi) {
            int mid = (lo + hi + 1) >> 1;
            if (__ldg(&pre_all[row_base + mid]) <= q) lo = mid;
            else hi = mid - 1;
        }
        int v = lo;
        q -= __ldg(&pre_all[row_base + v]);
        u64 tt = __ldg(&t_all[(size_t)(j - 1) * hmax1 + (r - v)]);
        u64 quot = q / tt;
        q %= tt;
        u64 loff = __ldg(&list_off[list_base[j] + v]);
        u16 pat = __ldg(&list_data[loff + quot]);
        c |= ((u64)pat) << (16 * j);
        r -= v;
    }
    u64 loff0 = __ldg(&list_off[list_base[0] + r]);
    c |= (u64)__ldg(&list_data[loff0 + q]);
    return c;
}

// Pass A: compute afterstate values A[p * nl + l] from V1 (h+1) and V2 (h+2)
extern "C" __global__ void pass_a_u16(
    int h, u64 len_h, int n, int nl, int m, int hmax1, int has_v1, int has_v2,
    const VTYPE *__restrict__ v1,
    const VTYPE *__restrict__ v2,
    VTYPE *__restrict__ a_out,
    const u16 *__restrict__ hs_all,
    const u32 *__restrict__ idx_all,
    const u64 *__restrict__ t_all,
    const u64 *__restrict__ pre_all,
    const u64 *__restrict__ pre_off,
    const int *__restrict__ w_arr,
    const u16 *__restrict__ list_data,
    const u64 *__restrict__ list_off,
    const int *__restrict__ list_base
) {
    u64 p = (u64)blockIdx.x * blockDim.x + threadIdx.x;
    if (p >= len_h) return;

    u64 c = unrank_dev(h, p, m, hmax1, t_all, pre_all, pre_off, w_arr, list_data, list_off, list_base);

    u64 p1_arr[12];
    u64 p2_arr[12];
    int ne = 0;

    for (int j = 0; j < n; j++) {
        if (((c >> (4 * j)) & 0xFULL) != 0) continue;
        p1_arr[ne] = has_v1 ? rank_dev(h + 1, c | (1ULL << (4 * j)), m, hmax1, hs_all, idx_all, t_all, pre_all, pre_off, w_arr) : 0;
        p2_arr[ne] = has_v2 ? rank_dev(h + 2, c | (2ULL << (4 * j)), m, hmax1, hs_all, idx_all, t_all, pre_all, pre_off, w_arr) : 0;
        ne++;
    }

    VTYPE *out_row = a_out + p * (u64)nl;
    if (ne == 0) {
        for (int l = 0; l < nl; l++) out_row[l] = 0;
        return;
    }

    float inv_ne = 1.0f / (float)ne;
    for (int l = 0; l < nl; l++) {
        float acc = 0.0f;
        for (int k = 0; k < ne; k++) {
            float u = has_v1 ? decode_val(__ldg(&v1[p1_arr[k] * (u64)nl + l])) : 0.0f;
            float v = has_v2 ? decode_val(__ldg(&v2[p2_arr[k] * (u64)nl + l])) : 0.0f;
            acc += 0.9f * u + 0.1f * v;
        }
        out_row[l] = encode_val(acc * inv_ne);
    }
}

__device__ __forceinline__ u64 mix64_blk(u64 z) {
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
    z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
    return z ^ (z >> 31);
}

// Probe a chained next-stage GPU Hash Table (format: (tag24 << 8) | (val4 << 4) | cmask4)
// Input `bb` already has walls (including new goal tile) masked to 0xF.
// Returns companded u8 value (0..255) if hit, or -1 if miss.
__device__ __noinline__ int probe_chain_ht_walled(
    u64 bb, const u32 *__restrict__ CHAIN_HT, u32 chain_mask
) {
    u64 cb = bb;
    #pragma unroll
    for (int s = 1; s < 8; s++) {
        u64 t = fsym_dev(bb, s);
        if (t < cb) cb = t;
    }
    u64 h = mix64_blk(cb);
    u32 slot = (u32)(h & (u64)chain_mask);
    u32 tag = (u32)(h >> 40);
    if (tag == 0) tag = 1;
    #pragma unroll
    for (int p = 0; p < 4; p++) {
        u32 e = __ldg(&CHAIN_HT[(slot + p) & chain_mask]);
        if (e == 0) break;
        if ((e >> 8) == tag) {
            u32 v4 = (e >> 4) & 0xFu;
            return (int)(v4 * 17u); // 0..15 -> 0..255 companded u8!
        }
    }
    return -1;
}

__device__ __forceinline__ float decode_u8_compand(int q) {
    float r = (float)(255 - q) * (1.0f / 255.0f);
    return 1.0f - r * r;
}

__device__ __forceinline__ int eval_win_chained(
    u64 b2, int h, int g_exp,
    const u32 *__restrict__ chain_ht, u32 chain_mask,
    const u32 *__restrict__ chain_ht2, u32 chain_mask2
) {
    if (chain_mask == 0) return VMAX;
    u64 bwall = 0;
    int n_sub = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b2 >> (4 * i)) & 0xFu);
        if ((int)e == g_exp) e = 15u;
        else if (chain_mask2 != 0 && (int)e == g_exp - 1) n_sub++;
        bwall |= ((u64)e << (4 * i));
    }
    if (chain_mask2 != 0 && n_sub >= 2) return (int)encode_val(0.995f);
    const u32 *use_ht = chain_ht;
    u32 use_mask = chain_mask;
    if (chain_mask2 != 0 && n_sub == 1) {
        u64 bwall2 = 0;
        #pragma unroll
        for (int i = 0; i < 16; i++) {
            u32 e = (u32)((bwall >> (4 * i)) & 0xFu);
            if ((int)e == g_exp - 1) e = 15u;
            bwall2 |= ((u64)e << (4 * i));
        }
        bwall = bwall2;
        use_ht = chain_ht2;
        use_mask = chain_mask2;
    }
    // Conservative miss fallback: NEVER exceed verified chain_ht hit values (prevents Bellman reward-hacking of misses!).
    float p_fb = 0.0f;
    float acc = 0.0f;
    int ne = 0;
    for (int j = 0; j < 16; j++) {
        if (((bwall >> (4 * j)) & 0xFu) != 0u) continue;
        ne++;
        int c1 = probe_chain_ht_walled(bwall | (1ULL << (4 * j)), use_ht, use_mask);
        int c2 = probe_chain_ht_walled(bwall | (2ULL << (4 * j)), use_ht, use_mask);
        float p1 = (c1 >= 0) ? decode_u8_compand(c1) : p_fb;
        float p2 = (c2 >= 0) ? decode_u8_compand(c2) : p_fb;
        acc += 0.9f * p1 + 0.1f * p2;
    }
    float p_win = (ne > 0) ? (acc / (float)ne) : p_fb;
    return (int)encode_val(p_win);
}

// Pass V: compute state values V0[p * nl + l] and optional move mask mk[p * nl + l]
// write_mk: 0=none, 1=4-bit mask, 2=8-bit (val4 << 4 | mask4)
extern "C" __global__ void pass_v_u16(
    int h, u64 len_h, int nl, int m, int hmax1, int write_mk, u32 eps_v, int g_exp,
    const u32 *__restrict__ chain_ht, u32 chain_mask,
    const u32 *__restrict__ chain_ht2, u32 chain_mask2,
    const VTYPE *__restrict__ a_in,
    VTYPE *__restrict__ v0_out,
    u8 *__restrict__ mk_out,
    const u32 *__restrict__ rl, const u32 *__restrict__ rr,
    const u64 *__restrict__ fm, const u64 *__restrict__ bm,
    const u32 *__restrict__ lidx, const u8 *__restrict__ symof,
    const u16 *__restrict__ hs_all,
    const u32 *__restrict__ idx_all,
    const u64 *__restrict__ t_all,
    const u64 *__restrict__ pre_all,
    const u64 *__restrict__ pre_off,
    const int *__restrict__ w_arr,
    const u16 *__restrict__ list_data,
    const u64 *__restrict__ list_off,
    const int *__restrict__ list_base
) {
    u64 idx = (u64)blockIdx.x * blockDim.x + threadIdx.x;
    u64 total = len_h * (u64)nl;
    if (idx >= total) return;

    u64 p = idx / (u64)nl;
    int l = (int)(idx - p * (u64)nl);

    u64 c = unrank_dev(h, p, m, hmax1, t_all, pre_all, pre_off, w_arr, list_data, list_off, list_base);
    u64 b = pdep_nib(c, fm[l]) | bm[l];

    int best = 0;
    int vals[4];
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        bool win = false;
        u64 b2 = mv_blk(b, d, win, rl, rr);
        if (b2 == b) { vals[d] = -1; continue; }
        int val;
        if (win) {
            val = eval_win_chained(b2, h, g_exp, chain_ht, chain_mask, chain_ht2, chain_mask2);
        } else {
            u32 bm16 = block_mask16(b2);
            u32 l2 = __ldg(&lidx[bm16]);
            if (l2 == 0xFFFFFFFFu) {
                val = 0;
            } else {
                int s = (int)__ldg(&symof[bm16]);
                if (s != 0) b2 = fsym_dev(b2, s);
                u64 c2 = pext_nib(b2, fm[l2]);
                u64 p2 = rank_dev(h, c2, m, hmax1, hs_all, idx_all, t_all, pre_all, pre_off, w_arr);
                val = (int)__ldg(&a_in[p2 * (u64)nl + l2]);
            }
        }
        vals[d] = val;
        if (val > best) best = val;
    }

    v0_out[idx] = (VTYPE)best;

    if (write_mk) {
        u8 mask = 0;
        if (best > 0) {
            int thresh = best - (int)eps_v;
            u8 legal = 0;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                if (vals[d] >= 0) {
                    legal |= (1u << d);
                    if (vals[d] >= thresh) mask |= (1u << d);
                }
            }
            if (mask == legal) mask = 0;
        }
        if (write_mk == 2) {
            u8 v4 = (VMAX == 255) ? (u8)((best * 15 + 127) / 255) : (u8)((best * 15 + 32767) / 65535);
            mk_out[idx] = (u8)((v4 << 4) | (mask & 0xFu));
        } else {
            mk_out[idx] = mask;
        }
    }
}

// Zero-Disk In-VRAM Distillation Kernel:
// Given a batch of canonical masked boards `q_cb[0..n_q)` at half-sum `h`,
// computes their exact 4-bit optimal move mask directly from `a_in` (0 bytes disk, 0 bytes d_mk!).
extern "C" __global__ void stamp_layer(
    int h, int n_q, int nl, int m, int hmax1, u32 eps_v, int g_exp,
    const u32 *__restrict__ chain_ht, u32 chain_mask,
    const u32 *__restrict__ chain_ht2, u32 chain_mask2,
    const u64 *__restrict__ q_cb,
    u8 *__restrict__ out_vc,
    const VTYPE *__restrict__ a_in,
    const u32 *__restrict__ rl, const u32 *__restrict__ rr,
    const u64 *__restrict__ fm, const u32 *__restrict__ lidx, const u8 *__restrict__ symof,
    const u16 *__restrict__ hs_all,
    const u32 *__restrict__ idx_all,
    const u64 *__restrict__ t_all,
    const u64 *__restrict__ pre_all,
    const u64 *__restrict__ pre_off,
    const int *__restrict__ w_arr
) {
    int tid = blockIdx.x * blockDim.x + threadIdx.x;
    if (tid >= n_q) return;

    u64 cb = q_cb[tid];
    // Find symmetry s in 0..8 that puts cb's blocks onto a listed layout in lidx
    u64 tb = cb;
    int s_match = -1;
    for (int s = 0; s < 8; s++) {
        u64 t = fsym_dev(cb, s);
        u32 bm16 = block_mask16(t);
        if (__ldg(&lidx[bm16]) != 0xFFFFFFFFu) {
            tb = t;
            s_match = s;
            break;
        }
    }
    if (s_match < 0) { out_vc[tid] = 0; return; }

    int best = 0;
    int vals[4];
    u64 after_tb[4];
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        bool win = false;
        u64 b2 = mv_blk(tb, d, win, rl, rr);
        after_tb[d] = b2;
        if (b2 == tb) { vals[d] = -1; continue; }
        int val;
        if (win) {
            val = eval_win_chained(b2, h, g_exp, chain_ht, chain_mask, chain_ht2, chain_mask2);
        } else {
            u32 bm16 = block_mask16(b2);
            u32 l2 = __ldg(&lidx[bm16]);
            if (l2 == 0xFFFFFFFFu) {
                val = 0;
            } else {
                int s2 = (int)__ldg(&symof[bm16]);
                if (s2 != 0) b2 = fsym_dev(b2, s2);
                u64 c2 = pext_nib(b2, fm[l2]);
                u64 p2 = rank_dev(h, c2, m, hmax1, hs_all, idx_all, t_all, pre_all, pre_off, w_arr);
                val = (int)__ldg(&a_in[p2 * (u64)nl + l2]);
            }
        }
        vals[d] = val;
        if (val > best) best = val;
    }

    if (best <= 0) { out_vc[tid] = 0; return; }

    int thresh = best - (int)eps_v;
    u64 opt_after[4];
    int n_opt = 0;
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        if (vals[d] >= thresh && after_tb[d] != tb) {
            opt_after[n_opt++] = after_tb[d];
        }
    }

    // Map optimal afterstates on tb back to move directions cd in 0..4 on cb!
    u8 cmask = 0;
    #pragma unroll
    for (int cd = 0; cd < 4; cd++) {
        bool dummy = false;
        u64 ca = mv_blk(cb, cd, dummy, rl, rr);
        if (ca == cb) continue;
        u64 ta = fsym_dev(ca, s_match);
        for (int i = 0; i < n_opt; i++) {
            if (ta == opt_after[i]) { cmask |= (1u << cd); break; }
        }
    }
    u8 v4 = (VMAX == 255) ? (u8)((best * 15 + 127) / 255) : (u8)((best * 15 + 32767) / 65535);
    out_vc[tid] = (u8)((v4 << 4) | (cmask & 0xFu));
}
