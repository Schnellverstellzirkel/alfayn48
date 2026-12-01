#include "board.cuh"
#include "sro_common.cuh"

// Cascade-RG Footprint-Grouped GPU Retrograde Solver (M2B / M3 / M4)
// Reuses sro_mix64, sro_canon_board_sym, sro_fsym, base_policy_d0_dev,
// decode_quad_u8_f32 from sro_common.cuh, and transpose from board.cuh.

static constexpr u64 RG_INVALID_OFF = 0xFFFFFFFFFFFFFFFFULL;

__device__ __forceinline__ u8 encode_quad_u8_dev(float p) {
    if (p >= 1.0f) return 255u;
    if (p <= 0.0f) return 0u;
    float q = 255.0f * (1.0f - sqrtf(1.0f - p)) + 0.5f;
    if (q > 255.0f) q = 255.0f;
    return (u8)q;
}

__device__ __forceinline__ u64 pdep_nib(u64 c, u64 fm) {
    u64 out = 0ULL;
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
    u64 out = 0ULL;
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

__device__ __forceinline__ u32 block_mask16_dev(u64 b) {
    u64 xm = b & (b >> 1) & (b >> 2) & (b >> 3) & 0x1111111111111111ULL;
    u32 m = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        m |= (u32)(((xm >> (4 * i)) & 1ULL) << i);
    }
    return m;
}

__device__ __forceinline__ u64 mv_real_dev(
    u64 b, int d, bool &win,
    const u32 *__restrict__ rl, const u32 *__restrict__ rr
) {
    u64 t = (d >= 2) ? transpose(b) : b;
    const u32 *tab = (d & 1) ? rr : rl;
    u64 o = 0ULL;
    u32 w = 0u;
    #pragma unroll
    for (int r = 0; r < 4; r++) {
        u32 e = __ldg(&tab[(t >> (16 * r)) & 0xFFFFULL]);
        o |= (u64)(e & 0xFFFFu) << (16 * r);
        w |= e;
    }
    win = (w >> 16) != 0u;
    return (d >= 2) ? transpose(o) : o;
}

__device__ __forceinline__ void giant_stats_dev(
    u64 b, int g_exp, u64 &a_out, u32 &g_sum_out, u32 &dup_mask_out
) {
    u64 a = 0ULL;
    u32 gs = 0u;
    u32 seen = 0u;
    u32 dup = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b >> (4 * i)) & 0xFULL);
        if ((int)e >= g_exp) {
            a |= ((u64)e) << (4 * i);
            gs += (1u << e);
            u32 bit = 1u << e;
            if (seen & bit) dup |= bit;
            seen |= bit;
        }
    }
    a_out = a;
    g_sum_out = gs;
    dup_mask_out = dup;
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
    u64 k = 0ULL;
    for (int j = m - 1; j >= 1; j--) {
        u32 p = (u32)((c >> (16 * j)) & 0xFFFFULL);
        int v = (int)__ldg(&hs_all[(size_t)j * 65536ULL + p]);
        u64 poff = __ldg(&pre_off[j]) + (u64)r * (u64)__ldg(&w_arr[j]) + (u64)v;
        u64 pre_v = __ldg(&pre_all[poff]);
        u32 idx_v = __ldg(&idx_all[(size_t)j * 65536ULL + p]);
        u64 t_prev = __ldg(&t_all[(size_t)(j - 1) * (size_t)hmax1 + (size_t)(r - v)]);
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
    u64 c = 0ULL;
    for (int j = m - 1; j >= 1; j--) {
        int wj = __ldg(&w_arr[j]);
        u64 row_base = __ldg(&pre_off[j]) + (u64)r * (u64)wj;
        int lo = 0, hi = wj - 2;
        while (lo < hi) {
            int mid = (lo + hi + 1) >> 1;
            if (__ldg(&pre_all[row_base + (u64)mid]) <= q) lo = mid;
            else hi = mid - 1;
        }
        int v = lo;
        q -= __ldg(&pre_all[row_base + (u64)v]);
        u64 tt = __ldg(&t_all[(size_t)(j - 1) * (size_t)hmax1 + (size_t)(r - v)]);
        u64 quot = q / tt;
        q %= tt;
        u64 loff = __ldg(&list_off[__ldg(&list_base[j]) + v]);
        u16 pat = __ldg(&list_data[loff + quot]);
        c |= ((u64)pat) << (16 * j);
        r -= v;
    }
    u64 loff0 = __ldg(&list_off[__ldg(&list_base[0]) + r]);
    c |= (u64)__ldg(&list_data[loff0 + q]);
    return c;
}

__device__ __forceinline__ bool ht_find_dev(
    u64 a2,
    const u64 *__restrict__ ht_keys,
    const u64 *__restrict__ ht_vals,
    u64 hmask,
    u32 &f2,
    u32 &l2_local,
    u32 &s_inv
) {
    if (ht_keys == nullptr || hmask == 0ULL) return false;
    u64 slot = sro_mix64(a2) & hmask;
    for (;;) {
        u64 k = __ldg(&ht_keys[slot]);
        if (k == a2) {
            u64 v = __ldg(&ht_vals[slot]);
            f2 = (u32)(v & 0xFFFFULL);
            l2_local = (u32)((v >> 16) & 0xFFFFFFFFULL);
            s_inv = (u32)((v >> 48) & 0xFFULL);
            return true;
        }
        if (k == 0ULL) return false;
        slot = (slot + 1ULL) & hmask;
    }
}

__device__ __forceinline__ float surv1_dev(u64 b) {
    const u64 LOW = 0x1111111111111111ULL;
    u64 z = ~(b | (b >> 1) | (b >> 2) | (b >> 3)) & LOW;
    int emp = __popcll(z);
    if (emp != 1) return 1.0f;
    int pos = (__ffsll((long long)z) - 1) >> 2;
    auto has_pair = [&](u64 c) -> bool {
        u64 h = c ^ (c >> 4);
        u64 hz = ~(h | (h >> 1) | (h >> 2) | (h >> 3)) & LOW & 0x0FFF0FFF0FFF0FFFULL;
        u64 v = c ^ (c >> 16);
        u64 vz = ~(v | (v >> 1) | (v >> 2) | (v >> 3)) & LOW & 0x0000FFFFFFFFFFFFULL;
        return (hz | vz) != 0ULL;
    };
    float s = 0.0f;
    if (has_pair(b | (1ULL << (4 * pos)))) s += 0.9f;
    if (has_pair(b | (2ULL << (4 * pos)))) s += 0.1f;
    return s;
}

__device__ __forceinline__ float rho_topo_dev(u64 b2, int g_exp, bool has_anon) {
    u32 t[16];
    u32 mx = 0u;
    int emp = 0;
    u32 giant_cells[16];
    u32 giant_exps[16];
    int ng = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b2 >> (4 * i)) & 0xFULL);
        t[i] = e;
        if (e == 0u) emp++;
        if (e > mx) mx = e;
        if ((int)e >= g_exp) {
            giant_cells[ng] = (u32)i;
            giant_exps[ng] = e;
            ng++;
        }
    }
    int home = (t[0] == mx || t[3] == mx || t[12] == mx || t[15] == mx) ? 1 : 0;
    int br = 0;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u32 p = 0u;
        bool inc = false, dec = false;
        #pragma unroll
        for (int j = 0; j < 4; j++) {
            u32 v = t[(k < 4) ? (4 * k + j) : (4 * j + (k - 4))];
            if (v == 0u) continue;
            if (p != 0u) {
                if (v > p) inc = true;
                else if (v < p) dec = true;
            }
            p = v;
        }
        if (inc && dec) br++;
    }
    if (br > 3) br = 3;

    for (int i = 1; i < ng; i++) {
        u32 ke = giant_exps[i];
        u32 kc = giant_cells[i];
        int j = i - 1;
        while (j >= 0 && giant_exps[j] < ke) {
            giant_exps[j + 1] = giant_exps[j];
            giant_cells[j + 1] = giant_cells[j];
            j--;
        }
        giant_exps[j + 1] = ke;
        giant_cells[j + 1] = kc;
    }
    float frac_adj = 1.0f;
    if (ng > 1) {
        int adj = 0;
        for (int i = 0; i + 1 < ng; i++) {
            int r0 = (int)(giant_cells[i] >> 2), c0 = (int)(giant_cells[i] & 3u);
            int r1 = (int)(giant_cells[i + 1] >> 2), c1 = (int)(giant_cells[i + 1] & 3u);
            int dr = (r0 > r1) ? (r0 - r1) : (r1 - r0);
            int dc = (c0 > c1) ? (c0 - c1) : (c1 - c0);
            if (dr + dc == 1) adj++;
        }
        frac_adj = (float)adj / (float)(ng - 1);
    }

    float hi = has_anon ? 0.86f : 0.35f;
    float rho = hi - 0.25f * (float)(1 - home) - 0.05f * (float)br
              - 0.10f * (1.0f - frac_adj) - 0.04f * (float)(emp == 1 ? 1 : 0);
    if (rho < 0.15f) rho = 0.15f;
    if (rho > hi) rho = hi;
    return rho;
}

struct RgAnonSlot {
    const u8 *u1;
    const u8 *u2;
    const u64 *fm;
    const u32 *lidx;
    const u8 *symof;
    const u16 *hs;
    const u32 *idx;
    const u64 *t;
    const u64 *pre;
    const u64 *pre_off;
    const int *w;
    int active;
    int g;
    int k;
    int h;
    int nl;
    int m;
    int hmax1;
    int _pad;
};

struct RgAnonCtx {
    RgAnonSlot slots[2];
    u64 dir_perm_u64;
};

__device__ __forceinline__ u64 sro_canon_board_sym_stab(u64 b, u32 &best_k, bool &has_stab) {
    u64 best = b;
    best_k = 0u;
    has_stab = false;
    #pragma unroll
    for (int s = 1; s < 8; s++) {
        u64 t = sro_fsym(b, s);
        if (t < best) {
            best = t;
            best_k = (u32)s;
            has_stab = false;
        } else if (t == best) {
            has_stab = true;
        }
    }
    return best;
}

__device__ __noinline__ bool eval_anon_afterstate_dev(
    u64 b2,
    int g_anon,
    int k_anon,
    int expected_h_anon,
    int nl_anon,
    int m_anon,
    int hmax1_anon,
    const u8 *__restrict__ u_v1,
    const u8 *__restrict__ u_v2,
    const u64 *__restrict__ anon_fm,
    const u32 *__restrict__ anon_lidx,
    const u8 *__restrict__ anon_symof,
    const u16 *__restrict__ anon_hs,
    const u32 *__restrict__ anon_idx,
    const u64 *__restrict__ anon_t,
    const u64 *__restrict__ anon_pre,
    const u64 *__restrict__ anon_pre_off,
    const int *__restrict__ anon_w,
    float &out_val
) {
    u64 bb = 0ULL;
    int nb = 0;
    u32 seen = 0u;
    int h_anon = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 e = (u32)((b2 >> (4 * i)) & 0xFULL);
        if ((int)e >= g_anon) {
            if ((seen >> e) & 1u) return false;
            seen |= (1u << e);
            nb++;
            bb |= 0xFULL << (4 * i);
        } else {
            bb |= ((u64)e) << (4 * i);
            if (e > 0u) h_anon += (1 << (e - 1));
        }
    }
    if (nb != k_anon || h_anon != expected_h_anon) return false;

    u32 bm16 = block_mask16_dev(bb);
    u32 l = __ldg(&anon_lidx[bm16]);
    if (l == 0xFFFFFFFFu) return false;
    int s = (int)__ldg(&anon_symof[bm16]);
    u64 tb = (s == 0) ? bb : sro_fsym(bb, s);
    u64 c = pext_nib(tb, __ldg(&anon_fm[l]));
    int n_anon = 16 - k_anon;

    int ne = 0;
    float acc = 0.0f;
    for (int j = 0; j < n_anon; j++) {
        if (((c >> (4 * j)) & 0xFULL) != 0ULL) continue;
        ne++;
        float v1 = 0.0f;
        if (u_v1 != nullptr) {
            u64 p1 = rank_dev(h_anon + 1, c | (1ULL << (4 * j)), m_anon, hmax1_anon,
                              anon_hs, anon_idx, anon_t, anon_pre, anon_pre_off, anon_w);
            v1 = decode_quad_u8_f32(__ldg(&u_v1[p1 * (u64)nl_anon + (u64)l]));
        }
        float v2 = 0.0f;
        if (u_v2 != nullptr) {
            u64 p2 = rank_dev(h_anon + 2, c | (2ULL << (4 * j)), m_anon, hmax1_anon,
                              anon_hs, anon_idx, anon_t, anon_pre, anon_pre_off, anon_w);
            v2 = decode_quad_u8_f32(__ldg(&u_v2[p2 * (u64)nl_anon + (u64)l]));
        }
        acc += 0.9f * v1 + 0.1f * v2;
    }
    out_val = (ne == 0) ? 0.0f : (acc / (float)ne);
    return true;
}

__device__ __noinline__ void eval_pml_exit_noinline(
    u64 b2, int g_exp,
    const RgAnonCtx *__restrict__ anon_ctx,
    float &out_v_plus, float &out_v_pml
) {
    float v_plus_exit = 0.0f;
    bool has_anon_hit = false;
    if (anon_ctx != nullptr) {
        const RgAnonSlot &s0 = anon_ctx->slots[0];
        if (s0.active) {
            float v0 = 0.0f;
            if (eval_anon_afterstate_dev(
                    b2, s0.g, s0.k, s0.h, s0.nl, s0.m, s0.hmax1,
                    s0.u1, s0.u2, s0.fm, s0.lidx, s0.symof,
                    s0.hs, s0.idx, s0.t, s0.pre, s0.pre_off, s0.w, v0)) {
                v_plus_exit = v0;
                has_anon_hit = true;
            }
        }
        const RgAnonSlot &s1 = anon_ctx->slots[1];
        if (s1.active) {
            float v1 = 0.0f;
            if (eval_anon_afterstate_dev(
                    b2, s1.g, s1.k, s1.h, s1.nl, s1.m, s1.hmax1,
                    s1.u1, s1.u2, s1.fm, s1.lidx, s1.symof,
                    s1.hs, s1.idx, s1.t, s1.pre, s1.pre_off, s1.w, v1)) {
                if (!has_anon_hit || v1 < v_plus_exit) v_plus_exit = v1;
                has_anon_hit = true;
            }
        }
    }
    if (!has_anon_hit) {
        v_plus_exit = surv1_dev(b2);
    }
    float rho = rho_topo_dev(b2, g_exp, has_anon_hit);
    out_v_plus = v_plus_exit;
    out_v_pml = fminf(fmaxf(v_plus_exit * rho, 0.0f), v_plus_exit);
}

__device__ __noinline__ void compute_cmask_and_delta_noinline(
    u64 b_fp, u8 opt_mask,
    u64 ab0, u64 ab1, u64 ab2, u64 ab3,
    u64 dir_perm_u64,
    const u32 *__restrict__ rl, const u32 *__restrict__ rr,
    u8 &out_cmask4, u8 &out_blunder_delta
) {
    u32 best_k = 0u;
    bool has_stab = false;
    u64 cb = sro_canon_board_sym_stab(b_fp, best_k, has_stab);
    u8 cmask4 = 0u;
    if (!has_stab) {
        u32 perm = (u32)((dir_perm_u64 >> (8u * best_k)) & 0xFFu);
        #pragma unroll
        for (int d = 0; d < 4; d++) {
            if ((opt_mask >> d) & 1u) {
                u32 cd = (perm >> (2u * (u32)d)) & 3u;
                cmask4 |= (u8)(1u << cd);
            }
        }
    } else {
        u64 after_b[4] = { ab0, ab1, ab2, ab3 };
        u64 opt_after[4];
        int n_opt = 0;
        #pragma unroll
        for (int d = 0; d < 4; d++) {
            if ((opt_mask >> d) & 1u) {
                opt_after[n_opt++] = sro_fsym(after_b[d], (int)best_k);
            }
        }
        #pragma unroll
        for (int cd = 0; cd < 4; cd++) {
            bool dw = false;
            u64 ca = mv_real_dev(cb, cd, dw, rl, rr);
            if (ca == cb) continue;
            for (int i = 0; i < n_opt; i++) {
                if (ca == opt_after[i]) {
                    cmask4 |= (u8)(1u << cd);
                    break;
                }
            }
        }
        if (cmask4 == 0u) {
            for (int cd = 0; cd < 4; cd++) {
                bool dw = false;
                if (mv_real_dev(cb, cd, dw, rl, rr) != cb) { cmask4 = (u8)(1u << cd); break; }
            }
        }
    }
    out_cmask4 = cmask4;
    u8 d0 = base_policy_d0_dev(cb);
    if (d0 == 0xFFu || ((cmask4 >> d0) & 1u)) {
        out_blunder_delta = 0u;
    } else {
        u32 best_cd = (u32)(__ffs((int)cmask4) - 1);
        out_blunder_delta = (u8)((best_cd - (u32)d0) & 3u);
    }
}

// ---------------------------------------------------------------------------
// Pass A: Tier 1 / Tier 2 Super-Batch (footprints chunk_start..chunk_start+chunk_count)
// chunk_is16: 1 = uint4 (16B), 0 = u32 (4B), 2 = scalar u8 (1..3B, zero-pad)
// ---------------------------------------------------------------------------
extern "C" __global__ void pass_a_all_fp(
    int h, u64 len_h, u64 len_h1, u64 len_h2,
    int n, int m, int hmax1, int has_v1, int has_v2,
    u32 chunk_start, u32 chunk_count,
    u64 v1_base_sub, u64 v2_base_sub,
    const u16 *__restrict__ chunk_fp,
    const u32 *__restrict__ chunk_off,
    const u8  *__restrict__ chunk_is16,
    const u32 *__restrict__ fp_stride,
    const u64 *__restrict__ fp_off_h,
    const u64 *__restrict__ fp_off_h1,
    const u64 *__restrict__ fp_off_h2,
    const u8 *__restrict__ v1_plus, const u8 *__restrict__ v1_minus, const u8 *__restrict__ v1_pml,
    const u8 *__restrict__ v2_plus, const u8 *__restrict__ v2_minus, const u8 *__restrict__ v2_pml,
    u8 *__restrict__ a_plus, u8 *__restrict__ a_minus, u8 *__restrict__ a_pml,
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
    u64 tid = (u64)blockIdx.x * blockDim.x + threadIdx.x;
    u64 total_threads = len_h * (u64)chunk_count;
    if (tid >= total_threads) return;

    u64 p = tid / (u64)chunk_count;
    u32 gc = chunk_start + (u32)(tid - p * (u64)chunk_count);
    u32 f = (u32)__ldg(&chunk_fp[gc]);
    u64 off_h = __ldg(&fp_off_h[f]);
    if (off_h == RG_INVALID_OFF) return;

    u32 byte_off = __ldg(&chunk_off[gc]);
    u8 is16 = __ldg(&chunk_is16[gc]);
    u64 s_f = (u64)__ldg(&fp_stride[f]);
    u64 out_addr = off_h + p * s_f + (u64)byte_off;

    u64 off_h1 = has_v1 ? __ldg(&fp_off_h1[f]) : RG_INVALID_OFF;
    u64 off_h2 = has_v2 ? __ldg(&fp_off_h2[f]) : RG_INVALID_OFF;
    bool use_v1 = has_v1 && (off_h1 != RG_INVALID_OFF);
    bool use_v2 = has_v2 && (off_h2 != RG_INVALID_OFF);
    u64 rel_off_h1 = use_v1 ? (off_h1 - v1_base_sub) : 0ULL;
    u64 rel_off_h2 = use_v2 ? (off_h2 - v2_base_sub) : 0ULL;

    u64 c = unrank_dev(h, p, m, hmax1, t_all, pre_all, pre_off, w_arr, list_data, list_off, list_base);
    u32 p1_arr[14];
    u32 p2_arr[14];
    int ne = 0;
    for (int j = 0; j < n; j++) {
        if (((c >> (4 * j)) & 0xFULL) != 0ULL) continue;
        p1_arr[ne] = use_v1 ? (u32)rank_dev(h + 1, c | (1ULL << (4 * j)), m, hmax1, hs_all, idx_all, t_all, pre_all, pre_off, w_arr) : 0u;
        p2_arr[ne] = use_v2 ? (u32)rank_dev(h + 2, c | (2ULL << (4 * j)), m, hmax1, hs_all, idx_all, t_all, pre_all, pre_off, w_arr) : 0u;
        ne++;
    }

    if (ne == 0) {
        if (is16 == 1u) {
            uint4 z = make_uint4(0u, 0u, 0u, 0u);
            *((uint4 *)(a_plus + out_addr)) = z;
            *((uint4 *)(a_minus + out_addr)) = z;
            *((uint4 *)(a_pml + out_addr)) = z;
        } else if (is16 == 0u) {
            *((u32 *)(a_plus + out_addr)) = 0u;
            *((u32 *)(a_minus + out_addr)) = 0u;
            *((u32 *)(a_pml + out_addr)) = 0u;
        } else {
            for (u64 i = 0; i < s_f; i++) {
                a_plus[out_addr + i] = 0u;
                a_minus[out_addr + i] = 0u;
                a_pml[out_addr + i] = 0u;
            }
        }
        return;
    }

    float inv_ne = 1.0f / (float)ne;
    const u8 *v1_ch[3] = { v1_plus, v1_minus, v1_pml };
    const u8 *v2_ch[3] = { v2_plus, v2_minus, v2_pml };
    u8 *a_ch[3] = { a_plus, a_minus, a_pml };

    if (is16 == 1u) {
        for (int ch = 0; ch < 3; ch++) {
            float acc[16];
            #pragma unroll
            for (int i = 0; i < 16; i++) acc[i] = 0.0f;
            const u8 *vp1 = v1_ch[ch];
            const u8 *vp2 = v2_ch[ch];
            for (int k = 0; k < ne; k++) {
                if (use_v1) {
                    uint4 u4 = __ldg((const uint4 *)(vp1 + rel_off_h1 + (u64)p1_arr[k] * s_f + (u64)byte_off));
                    u32 ws[4] = { u4.x, u4.y, u4.z, u4.w };
                    #pragma unroll
                    for (int w = 0; w < 4; w++) {
                        u32 ww = ws[w];
                        acc[4 * w + 0] += 0.9f * decode_quad_u8_f32((u8)(ww & 0xFFu));
                        acc[4 * w + 1] += 0.9f * decode_quad_u8_f32((u8)((ww >> 8) & 0xFFu));
                        acc[4 * w + 2] += 0.9f * decode_quad_u8_f32((u8)((ww >> 16) & 0xFFu));
                        acc[4 * w + 3] += 0.9f * decode_quad_u8_f32((u8)((ww >> 24) & 0xFFu));
                    }
                }
                if (use_v2) {
                    uint4 v4 = __ldg((const uint4 *)(vp2 + rel_off_h2 + (u64)p2_arr[k] * s_f + (u64)byte_off));
                    u32 ws[4] = { v4.x, v4.y, v4.z, v4.w };
                    #pragma unroll
                    for (int w = 0; w < 4; w++) {
                        u32 ww = ws[w];
                        acc[4 * w + 0] += 0.1f * decode_quad_u8_f32((u8)(ww & 0xFFu));
                        acc[4 * w + 1] += 0.1f * decode_quad_u8_f32((u8)((ww >> 8) & 0xFFu));
                        acc[4 * w + 2] += 0.1f * decode_quad_u8_f32((u8)((ww >> 16) & 0xFFu));
                        acc[4 * w + 3] += 0.1f * decode_quad_u8_f32((u8)((ww >> 24) & 0xFFu));
                    }
                }
            }
            u32 out_w[4];
            #pragma unroll
            for (int w = 0; w < 4; w++) {
                u32 b0 = (u32)encode_quad_u8_dev(acc[4 * w + 0] * inv_ne);
                u32 b1 = (u32)encode_quad_u8_dev(acc[4 * w + 1] * inv_ne);
                u32 b2 = (u32)encode_quad_u8_dev(acc[4 * w + 2] * inv_ne);
                u32 b3 = (u32)encode_quad_u8_dev(acc[4 * w + 3] * inv_ne);
                out_w[w] = b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
            }
            *((uint4 *)(a_ch[ch] + out_addr)) = make_uint4(out_w[0], out_w[1], out_w[2], out_w[3]);
        }
    } else if (is16 == 0u) {
        for (int ch = 0; ch < 3; ch++) {
            float acc[4] = { 0.0f, 0.0f, 0.0f, 0.0f };
            const u8 *vp1 = v1_ch[ch];
            const u8 *vp2 = v2_ch[ch];
            for (int k = 0; k < ne; k++) {
                if (use_v1) {
                    u32 u = __ldg((const u32 *)(vp1 + rel_off_h1 + (u64)p1_arr[k] * s_f + (u64)byte_off));
                    acc[0] += 0.9f * decode_quad_u8_f32((u8)(u & 0xFFu));
                    acc[1] += 0.9f * decode_quad_u8_f32((u8)((u >> 8) & 0xFFu));
                    acc[2] += 0.9f * decode_quad_u8_f32((u8)((u >> 16) & 0xFFu));
                    acc[3] += 0.9f * decode_quad_u8_f32((u8)((u >> 24) & 0xFFu));
                }
                if (use_v2) {
                    u32 v = __ldg((const u32 *)(vp2 + rel_off_h2 + (u64)p2_arr[k] * s_f + (u64)byte_off));
                    acc[0] += 0.1f * decode_quad_u8_f32((u8)(v & 0xFFu));
                    acc[1] += 0.1f * decode_quad_u8_f32((u8)((v >> 8) & 0xFFu));
                    acc[2] += 0.1f * decode_quad_u8_f32((u8)((v >> 16) & 0xFFu));
                    acc[3] += 0.1f * decode_quad_u8_f32((u8)((v >> 24) & 0xFFu));
                }
            }
            u32 b0 = (u32)encode_quad_u8_dev(acc[0] * inv_ne);
            u32 b1 = (u32)encode_quad_u8_dev(acc[1] * inv_ne);
            u32 b2 = (u32)encode_quad_u8_dev(acc[2] * inv_ne);
            u32 b3 = (u32)encode_quad_u8_dev(acc[3] * inv_ne);
            *((u32 *)(a_ch[ch] + out_addr)) = b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
        }
    } else {
        for (int ch = 0; ch < 3; ch++) {
            float acc[3] = { 0.0f, 0.0f, 0.0f };
            const u8 *vp1 = v1_ch[ch];
            const u8 *vp2 = v2_ch[ch];
            for (int k = 0; k < ne; k++) {
                if (use_v1) {
                    u64 b1 = rel_off_h1 + (u64)p1_arr[k] * s_f;
                    for (u64 i = 0; i < s_f; i++) acc[i] += 0.9f * decode_quad_u8_f32(__ldg(&vp1[b1 + i]));
                }
                if (use_v2) {
                    u64 b2 = rel_off_h2 + (u64)p2_arr[k] * s_f;
                    for (u64 i = 0; i < s_f; i++) acc[i] += 0.1f * decode_quad_u8_f32(__ldg(&vp2[b2 + i]));
                }
            }
            for (u64 i = 0; i < s_f; i++) {
                a_ch[ch][out_addr + i] = encode_quad_u8_dev(acc[i] * inv_ne);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Pass A: Tier 2/3 Single-Footprint / P-Sliced Kernel (1 or 3 channels)
// ---------------------------------------------------------------------------
extern "C" __global__ void pass_a_one_fp(
    int h, u64 p_lo, u64 p_hi,
    int n, int m, int hmax1, int has_v1, int has_v2,
    u32 stride_f, u32 num_ch,
    const u8 *__restrict__ v1_0, const u8 *__restrict__ v1_1, const u8 *__restrict__ v1_2,
    const u8 *__restrict__ v2_0, const u8 *__restrict__ v2_1, const u8 *__restrict__ v2_2,
    u8 *__restrict__ a_0, u8 *__restrict__ a_1, u8 *__restrict__ a_2,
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
    int mode_vec = (stride_f >= 16u) ? 1 : ((stride_f >= 4u) ? 0 : 2);
    u32 chunks_f = (mode_vec == 1) ? (stride_f >> 4) : ((mode_vec == 0) ? (stride_f >> 2) : 1u);
    u64 tid = (u64)blockIdx.x * blockDim.x + threadIdx.x;
    u64 np = p_hi - p_lo;
    if (tid >= np * (u64)chunks_f) return;

    u64 p_rel = tid / (u64)chunks_f;
    u32 chunk = (u32)(tid - p_rel * (u64)chunks_f);
    u64 p = p_lo + p_rel;
    u64 s_f = (u64)stride_f;
    u64 byte_off = (mode_vec == 1) ? ((u64)chunk << 4) : ((mode_vec == 0) ? ((u64)chunk << 2) : 0ULL);
    u64 out_addr = p * s_f + byte_off;

    u64 c = unrank_dev(h, p, m, hmax1, t_all, pre_all, pre_off, w_arr, list_data, list_off, list_base);
    u32 p1_arr[14];
    u32 p2_arr[14];
    int ne = 0;
    for (int j = 0; j < n; j++) {
        if (((c >> (4 * j)) & 0xFULL) != 0ULL) continue;
        p1_arr[ne] = has_v1 ? (u32)rank_dev(h + 1, c | (1ULL << (4 * j)), m, hmax1, hs_all, idx_all, t_all, pre_all, pre_off, w_arr) : 0u;
        p2_arr[ne] = has_v2 ? (u32)rank_dev(h + 2, c | (2ULL << (4 * j)), m, hmax1, hs_all, idx_all, t_all, pre_all, pre_off, w_arr) : 0u;
        ne++;
    }

    const u8 *v1_ch[3] = { v1_0, v1_1, v1_2 };
    const u8 *v2_ch[3] = { v2_0, v2_1, v2_2 };
    u8 *a_ch[3] = { a_0, a_1, a_2 };

    if (ne == 0) {
        for (u32 ch = 0; ch < num_ch; ch++) {
            if (mode_vec == 1) *((uint4 *)(a_ch[ch] + out_addr)) = make_uint4(0u, 0u, 0u, 0u);
            else if (mode_vec == 0) *((u32 *)(a_ch[ch] + out_addr)) = 0u;
            else { for (u64 i = 0; i < s_f; i++) a_ch[ch][out_addr + i] = 0u; }
        }
        return;
    }

    float inv_ne = 1.0f / (float)ne;
    if (mode_vec == 1) {
        for (u32 ch = 0; ch < num_ch; ch++) {
            float acc[16];
            #pragma unroll
            for (int i = 0; i < 16; i++) acc[i] = 0.0f;
            const u8 *vp1 = v1_ch[ch];
            const u8 *vp2 = v2_ch[ch];
            for (int k = 0; k < ne; k++) {
                if (has_v1) {
                    uint4 u4 = __ldg((const uint4 *)(vp1 + (u64)p1_arr[k] * s_f + byte_off));
                    u32 ws[4] = { u4.x, u4.y, u4.z, u4.w };
                    #pragma unroll
                    for (int w = 0; w < 4; w++) {
                        u32 ww = ws[w];
                        acc[4 * w + 0] += 0.9f * decode_quad_u8_f32((u8)(ww & 0xFFu));
                        acc[4 * w + 1] += 0.9f * decode_quad_u8_f32((u8)((ww >> 8) & 0xFFu));
                        acc[4 * w + 2] += 0.9f * decode_quad_u8_f32((u8)((ww >> 16) & 0xFFu));
                        acc[4 * w + 3] += 0.9f * decode_quad_u8_f32((u8)((ww >> 24) & 0xFFu));
                    }
                }
                if (has_v2) {
                    uint4 v4 = __ldg((const uint4 *)(vp2 + (u64)p2_arr[k] * s_f + byte_off));
                    u32 ws[4] = { v4.x, v4.y, v4.z, v4.w };
                    #pragma unroll
                    for (int w = 0; w < 4; w++) {
                        u32 ww = ws[w];
                        acc[4 * w + 0] += 0.1f * decode_quad_u8_f32((u8)(ww & 0xFFu));
                        acc[4 * w + 1] += 0.1f * decode_quad_u8_f32((u8)((ww >> 8) & 0xFFu));
                        acc[4 * w + 2] += 0.1f * decode_quad_u8_f32((u8)((ww >> 16) & 0xFFu));
                        acc[4 * w + 3] += 0.1f * decode_quad_u8_f32((u8)((ww >> 24) & 0xFFu));
                    }
                }
            }
            u32 out_w[4];
            #pragma unroll
            for (int w = 0; w < 4; w++) {
                u32 b0 = (u32)encode_quad_u8_dev(acc[4 * w + 0] * inv_ne);
                u32 b1 = (u32)encode_quad_u8_dev(acc[4 * w + 1] * inv_ne);
                u32 b2 = (u32)encode_quad_u8_dev(acc[4 * w + 2] * inv_ne);
                u32 b3 = (u32)encode_quad_u8_dev(acc[4 * w + 3] * inv_ne);
                out_w[w] = b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
            }
            *((uint4 *)(a_ch[ch] + out_addr)) = make_uint4(out_w[0], out_w[1], out_w[2], out_w[3]);
        }
    } else if (mode_vec == 0) {
        for (u32 ch = 0; ch < num_ch; ch++) {
            float acc[4] = { 0.0f, 0.0f, 0.0f, 0.0f };
            const u8 *vp1 = v1_ch[ch];
            const u8 *vp2 = v2_ch[ch];
            for (int k = 0; k < ne; k++) {
                if (has_v1) {
                    u32 u = __ldg((const u32 *)(vp1 + (u64)p1_arr[k] * s_f + byte_off));
                    acc[0] += 0.9f * decode_quad_u8_f32((u8)(u & 0xFFu));
                    acc[1] += 0.9f * decode_quad_u8_f32((u8)((u >> 8) & 0xFFu));
                    acc[2] += 0.9f * decode_quad_u8_f32((u8)((u >> 16) & 0xFFu));
                    acc[3] += 0.9f * decode_quad_u8_f32((u8)((u >> 24) & 0xFFu));
                }
                if (has_v2) {
                    u32 v = __ldg((const u32 *)(vp2 + (u64)p2_arr[k] * s_f + byte_off));
                    acc[0] += 0.1f * decode_quad_u8_f32((u8)(v & 0xFFu));
                    acc[1] += 0.1f * decode_quad_u8_f32((u8)((v >> 8) & 0xFFu));
                    acc[2] += 0.1f * decode_quad_u8_f32((u8)((v >> 16) & 0xFFu));
                    acc[3] += 0.1f * decode_quad_u8_f32((u8)((v >> 24) & 0xFFu));
                }
            }
            u32 b0 = (u32)encode_quad_u8_dev(acc[0] * inv_ne);
            u32 b1 = (u32)encode_quad_u8_dev(acc[1] * inv_ne);
            u32 b2 = (u32)encode_quad_u8_dev(acc[2] * inv_ne);
            u32 b3 = (u32)encode_quad_u8_dev(acc[3] * inv_ne);
            *((u32 *)(a_ch[ch] + out_addr)) = b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
        }
    } else {
        for (u32 ch = 0; ch < num_ch; ch++) {
            float acc[3] = { 0.0f, 0.0f, 0.0f };
            const u8 *vp1 = v1_ch[ch];
            const u8 *vp2 = v2_ch[ch];
            for (int k = 0; k < ne; k++) {
                if (has_v1) {
                    u64 b1 = (u64)p1_arr[k] * s_f;
                    for (u64 i = 0; i < s_f; i++) acc[i] += 0.9f * decode_quad_u8_f32(__ldg(&vp1[b1 + i]));
                }
                if (has_v2) {
                    u64 b2 = (u64)p2_arr[k] * s_f;
                    for (u64 i = 0; i < s_f; i++) acc[i] += 0.1f * decode_quad_u8_f32(__ldg(&vp2[b2 + i]));
                }
            }
            for (u64 i = 0; i < s_f; i++) {
                a_ch[ch][out_addr + i] = encode_quad_u8_dev(acc[i] * inv_ne);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Shared Core State Evaluator for pass_v & eval_records_at_h
// ---------------------------------------------------------------------------
__device__ __forceinline__ void eval_state_dev(
    u64 b_fp,
    int h, int g_exp, u32 cur_g_sum, u32 cur_dup_mask,
    int cur_m, int cur_hmax1,
    const u8 *__restrict__ a_plus, const u8 *__restrict__ a_minus, const u8 *__restrict__ a_pml,
    const u64 *__restrict__ cur_ht_keys, const u64 *__restrict__ cur_ht_vals, u64 cur_ht_mask,
    const u64 *__restrict__ cur_fp_fm, const u32 *__restrict__ cur_fp_stride, const u64 *__restrict__ cur_fp_off_h,
    const u16 *__restrict__ cur_hs, const u32 *__restrict__ cur_idx, const u64 *__restrict__ cur_t,
    const u64 *__restrict__ cur_pre, const u64 *__restrict__ cur_pre_off, const int *__restrict__ cur_w,
    // Next rung / Zipper transition
    int has_next, u32 next_g_sum, u32 next_dup_mask, int h_next, int next_m, int next_hmax1,
    const u8 *__restrict__ next_av_plus, const u8 *__restrict__ next_av_minus, const u8 *__restrict__ next_av_pml,
    const u64 *__restrict__ next_ht_keys, const u64 *__restrict__ next_ht_vals, u64 next_ht_mask,
    const u64 *__restrict__ next_fp_fm, const u32 *__restrict__ next_fp_stride, const u64 *__restrict__ next_fp_off_hnext,
    const u16 *__restrict__ next_hs, const u32 *__restrict__ next_idx, const u64 *__restrict__ next_t,
    const u64 *__restrict__ next_pre, const u64 *__restrict__ next_pre_off, const int *__restrict__ next_w,
    // AnonTable PML context pointer (2 slots)
    const RgAnonCtx *__restrict__ anon_ctx,
    const u32 *__restrict__ rl, const u32 *__restrict__ rr,
    int v_mode_override, // 0=normal(3ch), 1=v_plus_only_in_all, 2=v_minus_only_in_all
    int need_cmask,      // 0=none, 1=full cmask4+delta (eval_rec), 2=delta only (skip if opt_mask==legal_mask)
    u8 &out_q_lo, u8 &out_q_pml, u8 &out_q_hi, u8 &out_cmask4, u8 &out_blunder_delta
) {
    float vp[4], vm[4], vpml[4];
    u64 after_b[4];
    u8 legal_mask = 0u;

    #pragma unroll 1
    for (int d = 0; d < 4; d++) {
        bool win = false;
        u64 b2 = mv_real_dev(b_fp, d, win, rl, rr);
        after_b[d] = b2;
        if (b2 == b_fp) {
            vp[d] = -1.0f;
            vm[d] = -1.0f;
            vpml[d] = -1.0f;
            continue;
        }
        legal_mask |= (u8)(1u << d);
        if (win) {
            vp[d] = 1.0f;
            vm[d] = 1.0f;
            vpml[d] = 1.0f;
            continue;
        }

        u64 a2 = 0ULL;
        u32 gs2 = 0u, dm2 = 0u;
        giant_stats_dev(b2, g_exp, a2, gs2, dm2);

        bool resolved = false;
        if (gs2 == cur_g_sum && dm2 == cur_dup_mask) {
            u32 f2 = 0u, l2 = 0u, s_inv = 0u;
            if (ht_find_dev(a2, cur_ht_keys, cur_ht_vals, cur_ht_mask, f2, l2, s_inv)) {
                u64 off2 = __ldg(&cur_fp_off_h[f2]);
                if (off2 != RG_INVALID_OFF) {
                    u64 tb2 = (s_inv == 0u) ? b2 : sro_fsym(b2, (int)s_inv);
                    u64 c2 = pext_nib(tb2, __ldg(&cur_fp_fm[f2]));
                    u64 p2 = rank_dev(h, c2, cur_m, cur_hmax1, cur_hs, cur_idx, cur_t, cur_pre, cur_pre_off, cur_w);
                    u64 idx2 = off2 + p2 * (u64)__ldg(&cur_fp_stride[f2]) + (u64)l2;
                    vp[d]   = decode_quad_u8_f32(__ldg(&a_plus[idx2]));
                    vm[d]   = decode_quad_u8_f32(__ldg(&a_minus[idx2]));
                    vpml[d] = decode_quad_u8_f32(__ldg(&a_pml[idx2]));
                    resolved = true;
                }
            }
        } else if (has_next && gs2 == next_g_sum && dm2 == next_dup_mask && h_next >= 0) {
            u32 f2 = 0u, l2 = 0u, s_inv = 0u;
            if (ht_find_dev(a2, next_ht_keys, next_ht_vals, next_ht_mask, f2, l2, s_inv)) {
                u64 off2 = __ldg(&next_fp_off_hnext[f2]);
                if (off2 != RG_INVALID_OFF) {
                    u64 tb2 = (s_inv == 0u) ? b2 : sro_fsym(b2, (int)s_inv);
                    u64 c2 = pext_nib(tb2, __ldg(&next_fp_fm[f2]));
                    u64 p2 = rank_dev(h_next, c2, next_m, next_hmax1, next_hs, next_idx, next_t, next_pre, next_pre_off, next_w);
                    u64 idx2 = off2 + p2 * (u64)__ldg(&next_fp_stride[f2]) + (u64)l2;
                    vp[d]   = decode_quad_u8_f32(__ldg(&next_av_plus[idx2]));
                    vm[d]   = decode_quad_u8_f32(__ldg(&next_av_minus[idx2]));
                    vpml[d] = decode_quad_u8_f32(__ldg(&next_av_pml[idx2]));
                    resolved = true;
                }
            }
        }

        if (!resolved) {
            // PML Exit!
            float v_minus_exit = 0.0f;
            float v_plus_exit = 0.0f;
            float v_pml_exit = 0.0f;
            eval_pml_exit_noinline(
                b2, g_exp, anon_ctx,
                v_plus_exit, v_pml_exit
            );
            if (v_mode_override == 1) {
                vm[d] = v_plus_exit;
                vpml[d] = v_plus_exit;
                vp[d] = v_plus_exit;
            } else if (v_mode_override == 2) {
                vm[d] = v_minus_exit;
                vpml[d] = v_minus_exit;
                vp[d] = v_minus_exit;
            } else {
                vm[d] = v_minus_exit;
                vp[d] = v_plus_exit;
                vpml[d] = v_pml_exit;
            }
        }
    }

    if (legal_mask == 0u) {
        out_q_lo = 0u;
        out_q_pml = 0u;
        out_q_hi = 0u;
        out_cmask4 = 0u;
        out_blunder_delta = 0u;
        return;
    }

    float best_p = 0.0f, best_m = 0.0f, best_pml = 0.0f;
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        if ((legal_mask >> d) & 1u) {
            if (vp[d] > best_p) best_p = vp[d];
            if (vm[d] > best_m) best_m = vm[d];
            if (vpml[d] > best_pml) best_pml = vpml[d];
        }
    }
    best_pml = fminf(fmaxf(best_pml, best_m), best_p);

    u8 q_lo  = encode_quad_u8_dev(best_m);
    u8 q_hi  = encode_quad_u8_dev(best_p);
    u8 q_pml = encode_quad_u8_dev(best_pml);
    if (q_pml < q_lo) q_pml = q_lo;
    if (q_pml > q_hi) q_pml = q_hi;
    out_q_lo = q_lo;
    out_q_pml = q_pml;
    out_q_hi = q_hi;

    if (!need_cmask) {
        out_cmask4 = 0u;
        out_blunder_delta = 0u;
        return;
    }

    // Cert(b): bit d set iff V-(b_d) >= max_{d' != d, legal} V+(b_{d'})
    u8 cert_mask = 0u;
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        if (!((legal_mask >> d) & 1u)) continue;
        float other_max_vp = -1.0f;
        #pragma unroll
        for (int dp = 0; dp < 4; dp++) {
            if (dp != d && ((legal_mask >> dp) & 1u)) {
                if (vp[dp] > other_max_vp) other_max_vp = vp[dp];
            }
        }
        if (vm[d] >= other_max_vp) {
            cert_mask |= (u8)(1u << d);
        }
    }

    u8 opt_mask = cert_mask;
    if (opt_mask == 0u) {
        float thresh = best_pml - 1e-4f;
        #pragma unroll
        for (int d = 0; d < 4; d++) {
            if (((legal_mask >> d) & 1u) && vpml[d] >= thresh) {
                opt_mask |= (u8)(1u << d);
            }
        }
        if (opt_mask == 0u) {
            // Guaranteed fallback to strict argmax
            int best_d = 0;
            float bv = -2.0f;
            for (int d = 0; d < 4; d++) {
                if (((legal_mask >> d) & 1u) && vpml[d] > bv) {
                    bv = vpml[d];
                    best_d = d;
                }
            }
            opt_mask = (u8)(1u << best_d);
        }
    }

    if (need_cmask == 2 && opt_mask == legal_mask) {
        out_cmask4 = 0u;
        out_blunder_delta = 0u;
        return;
    }

    compute_cmask_and_delta_noinline(
        b_fp, opt_mask, after_b[0], after_b[1], after_b[2], after_b[3],
        anon_ctx->dir_perm_u64,
        rl, rr, out_cmask4, out_blunder_delta
    );
}

// ---------------------------------------------------------------------------
// Fast Value-Only State Evaluator (Pass 2: zero cmask / base_policy / arrays)
// ---------------------------------------------------------------------------
__device__ __forceinline__ void eval_state_fast_dev(
    u64 b_fp,
    int h, int g_exp, u32 cur_g_sum, u32 cur_dup_mask,
    int cur_m, int cur_hmax1,
    const u8 *__restrict__ a_plus, const u8 *__restrict__ a_minus, const u8 *__restrict__ a_pml,
    const u64 *__restrict__ cur_ht_keys, const u64 *__restrict__ cur_ht_vals, u64 cur_ht_mask,
    const u64 *__restrict__ cur_fp_fm, const u32 *__restrict__ cur_fp_stride, const u64 *__restrict__ cur_fp_off_h,
    const u16 *__restrict__ cur_hs, const u32 *__restrict__ cur_idx, const u64 *__restrict__ cur_t,
    const u64 *__restrict__ cur_pre, const u64 *__restrict__ cur_pre_off, const int *__restrict__ cur_w,
    int has_next, u32 next_g_sum, u32 next_dup_mask, int h_next, int next_m, int next_hmax1,
    const u8 *__restrict__ next_av_plus, const u8 *__restrict__ next_av_minus, const u8 *__restrict__ next_av_pml,
    const u64 *__restrict__ next_ht_keys, const u64 *__restrict__ next_ht_vals, u64 next_ht_mask,
    const u64 *__restrict__ next_fp_fm, const u32 *__restrict__ next_fp_stride, const u64 *__restrict__ next_fp_off_hnext,
    const u16 *__restrict__ next_hs, const u32 *__restrict__ next_idx, const u64 *__restrict__ next_t,
    const u64 *__restrict__ next_pre, const u64 *__restrict__ next_pre_off, const int *__restrict__ next_w,
    const RgAnonCtx *__restrict__ anon_ctx,
    const u32 *__restrict__ rl, const u32 *__restrict__ rr,
    int v_mode_override,
    u8 &out_q_lo, u8 &out_q_pml, u8 &out_q_hi
) {
    float best_p = 0.0f, best_m = 0.0f, best_pml = 0.0f;
    u8 legal_mask = 0u;

    #pragma unroll 1
    for (int d = 0; d < 4; d++) {
        bool win = false;
        u64 b2 = mv_real_dev(b_fp, d, win, rl, rr);
        if (b2 == b_fp) continue;
        legal_mask = 1u;
        float vpd, vmd, vpmld;
        if (win) {
            vpd = 1.0f; vmd = 1.0f; vpmld = 1.0f;
        } else {
            u64 a2 = 0ULL;
            u32 gs2 = 0u, dm2 = 0u;
            giant_stats_dev(b2, g_exp, a2, gs2, dm2);
            bool resolved = false;
            if (gs2 == cur_g_sum && dm2 == cur_dup_mask) {
                u32 f2 = 0u, l2 = 0u, s_inv = 0u;
                if (ht_find_dev(a2, cur_ht_keys, cur_ht_vals, cur_ht_mask, f2, l2, s_inv)) {
                    u64 off2 = __ldg(&cur_fp_off_h[f2]);
                    if (off2 != RG_INVALID_OFF) {
                        u64 tb2 = (s_inv == 0u) ? b2 : sro_fsym(b2, (int)s_inv);
                        u64 c2 = pext_nib(tb2, __ldg(&cur_fp_fm[f2]));
                        u64 p2 = rank_dev(h, c2, cur_m, cur_hmax1, cur_hs, cur_idx, cur_t, cur_pre, cur_pre_off, cur_w);
                        u64 idx2 = off2 + p2 * (u64)__ldg(&cur_fp_stride[f2]) + (u64)l2;
                        vpd   = decode_quad_u8_f32(__ldg(&a_plus[idx2]));
                        vmd   = decode_quad_u8_f32(__ldg(&a_minus[idx2]));
                        vpmld = decode_quad_u8_f32(__ldg(&a_pml[idx2]));
                        resolved = true;
                    }
                }
            } else if (has_next && gs2 == next_g_sum && dm2 == next_dup_mask && h_next >= 0) {
                u32 f2 = 0u, l2 = 0u, s_inv = 0u;
                if (ht_find_dev(a2, next_ht_keys, next_ht_vals, next_ht_mask, f2, l2, s_inv)) {
                    u64 off2 = __ldg(&next_fp_off_hnext[f2]);
                    if (off2 != RG_INVALID_OFF) {
                        u64 tb2 = (s_inv == 0u) ? b2 : sro_fsym(b2, (int)s_inv);
                        u64 c2 = pext_nib(tb2, __ldg(&next_fp_fm[f2]));
                        u64 p2 = rank_dev(h_next, c2, next_m, next_hmax1, next_hs, next_idx, next_t, next_pre, next_pre_off, next_w);
                        u64 idx2 = off2 + p2 * (u64)__ldg(&next_fp_stride[f2]) + (u64)l2;
                        vpd   = decode_quad_u8_f32(__ldg(&next_av_plus[idx2]));
                        vmd   = decode_quad_u8_f32(__ldg(&next_av_minus[idx2]));
                        vpmld = decode_quad_u8_f32(__ldg(&next_av_pml[idx2]));
                        resolved = true;
                    }
                }
            }
            if (!resolved) {
                float v_plus_exit = 0.0f, v_pml_exit = 0.0f;
                eval_pml_exit_noinline(b2, g_exp, anon_ctx, v_plus_exit, v_pml_exit);
                if (v_mode_override == 1) {
                    vmd = v_plus_exit; vpmld = v_plus_exit; vpd = v_plus_exit;
                } else if (v_mode_override == 2) {
                    vmd = 0.0f; vpmld = 0.0f; vpd = 0.0f;
                } else {
                    vmd = 0.0f; vpd = v_plus_exit; vpmld = v_pml_exit;
                }
            }
        }
        if (vpd > best_p) best_p = vpd;
        if (vmd > best_m) best_m = vmd;
        if (vpmld > best_pml) best_pml = vpmld;
    }

    if (legal_mask == 0u) {
        out_q_lo = 0u; out_q_pml = 0u; out_q_hi = 0u;
        return;
    }
    best_pml = fminf(fmaxf(best_pml, best_m), best_p);
    u8 q_lo  = encode_quad_u8_dev(best_m);
    u8 q_hi  = encode_quad_u8_dev(best_p);
    u8 q_pml = encode_quad_u8_dev(best_pml);
    if (q_pml < q_lo) q_pml = q_lo;
    if (q_pml > q_hi) q_pml = q_hi;
    out_q_lo = q_lo;
    out_q_pml = q_pml;
    out_q_hi = q_hi;
}

// ---------------------------------------------------------------------------
// Pass V: Compute V0[3ch] (for active footprints/arrs, sliced over p in [p_lo, p_hi))
// and optional blunder delta stream (2-bit delta in 0..3)
// ---------------------------------------------------------------------------
extern "C" __global__ void pass_v_chunked(
    int h, u64 p_lo, u64 p_hi,
    int g_exp, u32 cur_g_sum, u32 cur_dup_mask,
    int cur_m, int cur_hmax1, u32 active_arrs,
    const u16 *__restrict__ active_arr_fp,
    const u16 *__restrict__ active_arr_local,
    const u64 *__restrict__ cur_fp_alpha_flat,
    const u64 *__restrict__ cur_fp_fm,
    const u32 *__restrict__ cur_fp_stride,
    const u64 *__restrict__ cur_fp_off_h,
    const u64 *__restrict__ cur_ht_keys, const u64 *__restrict__ cur_ht_vals, u64 cur_ht_mask,
    const u8 *__restrict__ a_plus, const u8 *__restrict__ a_minus, const u8 *__restrict__ a_pml,
    u8 *__restrict__ v0_plus, u8 *__restrict__ v0_minus, u8 *__restrict__ v0_pml,
    int v0_is_psliced,
    int write_delta,
    u8 *__restrict__ out_delta, // packed 4 states/byte ((n_states + 3) / 4 bytes) when write_delta != 0
    const u16 *__restrict__ cur_hs, const u32 *__restrict__ cur_idx, const u64 *__restrict__ cur_t,
    const u64 *__restrict__ cur_pre, const u64 *__restrict__ cur_pre_off, const int *__restrict__ cur_w,
    const u16 *__restrict__ cur_ldata, const u64 *__restrict__ cur_loff, const int *__restrict__ cur_lbase,
    int has_next, u32 next_g_sum, u32 next_dup_mask, int h_next, int next_m, int next_hmax1,
    const u8 *__restrict__ next_av_plus, const u8 *__restrict__ next_av_minus, const u8 *__restrict__ next_av_pml,
    const u64 *__restrict__ next_ht_keys, const u64 *__restrict__ next_ht_vals, u64 next_ht_mask,
    const u64 *__restrict__ next_fp_fm, const u32 *__restrict__ next_fp_stride, const u64 *__restrict__ next_fp_off_hnext,
    const u16 *__restrict__ next_hs, const u32 *__restrict__ next_idx, const u64 *__restrict__ next_t,
    const u64 *__restrict__ next_pre, const u64 *__restrict__ next_pre_off, const int *__restrict__ next_w,
    const RgAnonCtx *__restrict__ anon_ctx,
    const u32 *__restrict__ rl, const u32 *__restrict__ rr,
    int v_mode_override
) {
    u64 tid = (u64)blockIdx.x * blockDim.x + threadIdx.x;
    u64 np = p_hi - p_lo;
    u64 total = np * (u64)active_arrs;
    bool active = (tid < total);
    u32 my_b = 0u;

    u64 p_rel = active ? (tid / (u64)active_arrs) : 0ULL;
    u32 arr_idx = active ? (u32)(tid - p_rel * (u64)active_arrs) : 0u;
    u64 p = p_lo + p_rel;
    u32 lane = threadIdx.x & 31u;
    u64 prev_p = __shfl_up_sync(0xFFFFFFFFu, p, 1);
    bool need_unrank = active && (lane == 0u || p != prev_p);
    u64 c_raw = need_unrank
        ? unrank_dev(h, p, cur_m, cur_hmax1, cur_t, cur_pre, cur_pre_off, cur_w, cur_ldata, cur_loff, cur_lbase)
        : 0ULL;
    u32 m_unrank = __ballot_sync(0xFFFFFFFFu, need_unrank);
    u32 prefix = m_unrank & (0xFFFFFFFFu >> (31u - lane));
    int src_lane = (prefix != 0u) ? (31 - __clz(prefix)) : 0;
    u64 c = __shfl_sync(0xFFFFFFFFu, c_raw, src_lane);

    if (active) {
        u32 f = (u32)__ldg(&active_arr_fp[arr_idx]);
        u32 l_local = (u32)__ldg(&active_arr_local[arr_idx]);
        u64 fm_f = __ldg(&cur_fp_fm[f]);
        u64 alpha = __ldg(&cur_fp_alpha_flat[arr_idx]);
        u64 b_fp = pdep_nib(c, fm_f) | alpha;

        u8 q_lo = 0u, q_pml = 0u, q_hi = 0u, cmask4 = 0u, bdelta = 0u;
        eval_state_dev(
            b_fp, h, g_exp, cur_g_sum, cur_dup_mask, cur_m, cur_hmax1,
            a_plus, a_minus, a_pml,
            cur_ht_keys, cur_ht_vals, cur_ht_mask,
            cur_fp_fm, cur_fp_stride, cur_fp_off_h,
            cur_hs, cur_idx, cur_t, cur_pre, cur_pre_off, cur_w,
            has_next, next_g_sum, next_dup_mask, h_next, next_m, next_hmax1,
            next_av_plus, next_av_minus, next_av_pml,
            next_ht_keys, next_ht_vals, next_ht_mask,
            next_fp_fm, next_fp_stride, next_fp_off_hnext,
            next_hs, next_idx, next_t, next_pre, next_pre_off, next_w,
            anon_ctx,
            rl, rr, v_mode_override, write_delta ? 2 : 0,
            q_lo, q_pml, q_hi, cmask4, bdelta
        );

        if (v0_is_psliced) {
            v0_plus[tid]  = q_hi;
            v0_minus[tid] = q_lo;
            v0_pml[tid]   = q_pml;
        } else {
            u64 out_idx = __ldg(&cur_fp_off_h[f]) + p * (u64)__ldg(&cur_fp_stride[f]) + (u64)l_local;
            v0_plus[out_idx]  = q_hi;
            v0_minus[out_idx] = q_lo;
            v0_pml[out_idx]   = q_pml;
        }
        my_b = (u32)(bdelta & 3u);
    }

    if (write_delta) {
        u32 lane = threadIdx.x & 31u;
        u32 b0 = my_b;
        u32 b1 = __shfl_down_sync(0xFFFFFFFFu, my_b, 1);
        u32 b2 = __shfl_down_sync(0xFFFFFFFFu, my_b, 2);
        u32 b3 = __shfl_down_sync(0xFFFFFFFFu, my_b, 3);
        if (active && (lane & 3u) == 0u) {
            out_delta[tid >> 2] = (u8)((b0 & 3u) | ((b1 & 3u) << 2) | ((b2 & 3u) << 4) | ((b3 & 3u) << 6));
        }
    }
}

extern "C" __global__ void pass_v_fast(
    int h, u64 p_lo, u64 p_hi,
    int g_exp, u32 cur_g_sum, u32 cur_dup_mask,
    int cur_m, int cur_hmax1, u32 active_arrs,
    const u16 *__restrict__ active_arr_fp,
    const u16 *__restrict__ active_arr_local,
    const u64 *__restrict__ cur_fp_alpha_flat,
    const u64 *__restrict__ cur_fp_fm,
    const u32 *__restrict__ cur_fp_stride,
    const u64 *__restrict__ cur_fp_off_h,
    const u64 *__restrict__ cur_ht_keys, const u64 *__restrict__ cur_ht_vals, u64 cur_ht_mask,
    const u8 *__restrict__ a_plus, const u8 *__restrict__ a_minus, const u8 *__restrict__ a_pml,
    u8 *__restrict__ v0_plus, u8 *__restrict__ v0_minus, u8 *__restrict__ v0_pml,
    int v0_is_psliced,
    const u16 *__restrict__ cur_hs, const u32 *__restrict__ cur_idx, const u64 *__restrict__ cur_t,
    const u64 *__restrict__ cur_pre, const u64 *__restrict__ cur_pre_off, const int *__restrict__ cur_w,
    const u16 *__restrict__ cur_ldata, const u64 *__restrict__ cur_loff, const int *__restrict__ cur_lbase,
    int has_next, u32 next_g_sum, u32 next_dup_mask, int h_next, int next_m, int next_hmax1,
    const u8 *__restrict__ next_av_plus, const u8 *__restrict__ next_av_minus, const u8 *__restrict__ next_av_pml,
    const u64 *__restrict__ next_ht_keys, const u64 *__restrict__ next_ht_vals, u64 next_ht_mask,
    const u64 *__restrict__ next_fp_fm, const u32 *__restrict__ next_fp_stride, const u64 *__restrict__ next_fp_off_hnext,
    const u16 *__restrict__ next_hs, const u32 *__restrict__ next_idx, const u64 *__restrict__ next_t,
    const u64 *__restrict__ next_pre, const u64 *__restrict__ next_pre_off, const int *__restrict__ next_w,
    const RgAnonCtx *__restrict__ anon_ctx,
    const u32 *__restrict__ rl, const u32 *__restrict__ rr,
    int v_mode_override
) {
    u64 tid = (u64)blockIdx.x * blockDim.x + threadIdx.x;
    u64 np = p_hi - p_lo;
    u64 total = np * (u64)active_arrs;
    bool active = (tid < total);

    u64 p_rel = active ? (tid / (u64)active_arrs) : 0ULL;
    u32 arr_idx = active ? (u32)(tid - p_rel * (u64)active_arrs) : 0u;
    u64 p = p_lo + p_rel;
    u32 lane = threadIdx.x & 31u;
    u64 prev_p = __shfl_up_sync(0xFFFFFFFFu, p, 1);
    bool need_unrank = active && (lane == 0u || p != prev_p);
    u64 c_raw = need_unrank
        ? unrank_dev(h, p, cur_m, cur_hmax1, cur_t, cur_pre, cur_pre_off, cur_w, cur_ldata, cur_loff, cur_lbase)
        : 0ULL;
    u32 m_unrank = __ballot_sync(0xFFFFFFFFu, need_unrank);
    u32 prefix = m_unrank & (0xFFFFFFFFu >> (31u - lane));
    int src_lane = (prefix != 0u) ? (31 - __clz(prefix)) : 0;
    u64 c = __shfl_sync(0xFFFFFFFFu, c_raw, src_lane);

    if (!active) return;

    u32 f = (u32)__ldg(&active_arr_fp[arr_idx]);
    u32 l_local = (u32)__ldg(&active_arr_local[arr_idx]);
    u64 fm_f = __ldg(&cur_fp_fm[f]);
    u64 alpha = __ldg(&cur_fp_alpha_flat[arr_idx]);
    u64 b_fp = pdep_nib(c, fm_f) | alpha;

    u8 q_lo = 0u, q_pml = 0u, q_hi = 0u;
    eval_state_fast_dev(
        b_fp, h, g_exp, cur_g_sum, cur_dup_mask, cur_m, cur_hmax1,
        a_plus, a_minus, a_pml,
        cur_ht_keys, cur_ht_vals, cur_ht_mask,
        cur_fp_fm, cur_fp_stride, cur_fp_off_h,
        cur_hs, cur_idx, cur_t, cur_pre, cur_pre_off, cur_w,
        has_next, next_g_sum, next_dup_mask, h_next, next_m, next_hmax1,
        next_av_plus, next_av_minus, next_av_pml,
        next_ht_keys, next_ht_vals, next_ht_mask,
        next_fp_fm, next_fp_stride, next_fp_off_hnext,
        next_hs, next_idx, next_t, next_pre, next_pre_off, next_w,
        anon_ctx, rl, rr, v_mode_override,
        q_lo, q_pml, q_hi
    );

    if (v0_is_psliced) {
        v0_plus[tid]  = q_hi;
        v0_minus[tid] = q_lo;
        v0_pml[tid]   = q_pml;
    } else {
        u64 out_idx = __ldg(&cur_fp_off_h[f]) + p * (u64)__ldg(&cur_fp_stride[f]) + (u64)l_local;
        v0_plus[out_idx]  = q_hi;
        v0_minus[out_idx] = q_lo;
        v0_pml[out_idx]   = q_pml;
    }
}

// ---------------------------------------------------------------------------
// Pass 2 Export Kernel: evaluate exact RungRecords for a batch of canonical boards q_cb[0..n_q) at h
// Outputs packed u32: (q_pml) | (q_lo << 8) | (q_hi << 16) | (cmask4 << 24)
// ---------------------------------------------------------------------------
extern "C" __global__ void eval_records_at_h(
    int h, u32 n_q,
    int g_exp, u32 cur_g_sum, u32 cur_dup_mask,
    int cur_m, int cur_hmax1,
    const u64 *__restrict__ q_cb,
    u32 *__restrict__ out_packed,
    const u64 *__restrict__ cur_fp_fm,
    const u32 *__restrict__ cur_fp_stride,
    const u64 *__restrict__ cur_fp_off_h,
    const u64 *__restrict__ cur_ht_keys, const u64 *__restrict__ cur_ht_vals, u64 cur_ht_mask,
    const u8 *__restrict__ a_plus, const u8 *__restrict__ a_minus, const u8 *__restrict__ a_pml,
    const u16 *__restrict__ cur_hs, const u32 *__restrict__ cur_idx, const u64 *__restrict__ cur_t,
    const u64 *__restrict__ cur_pre, const u64 *__restrict__ cur_pre_off, const int *__restrict__ cur_w,
    int has_next, u32 next_g_sum, u32 next_dup_mask, int h_next, int next_m, int next_hmax1,
    const u8 *__restrict__ next_av_plus, const u8 *__restrict__ next_av_minus, const u8 *__restrict__ next_av_pml,
    const u64 *__restrict__ next_ht_keys, const u64 *__restrict__ next_ht_vals, u64 next_ht_mask,
    const u64 *__restrict__ next_fp_fm, const u32 *__restrict__ next_fp_stride, const u64 *__restrict__ next_fp_off_hnext,
    const u16 *__restrict__ next_hs, const u32 *__restrict__ next_idx, const u64 *__restrict__ next_t,
    const u64 *__restrict__ next_pre, const u64 *__restrict__ next_pre_off, const int *__restrict__ next_w,
    const RgAnonCtx *__restrict__ anon_ctx,
    const u32 *__restrict__ rl, const u32 *__restrict__ rr,
    int v_mode_override
) {
    u32 tid = blockIdx.x * blockDim.x + threadIdx.x;
    if (tid >= n_q) return;

    u64 cb = q_cb[tid];
    u64 a = 0ULL;
    u32 gs = 0u, dm = 0u;
    giant_stats_dev(cb, g_exp, a, gs, dm);
    if (gs != cur_g_sum || dm != cur_dup_mask) {
        out_packed[tid] = 0u;
        return;
    }
    u32 f = 0u, l_local = 0u, s_inv = 0u;
    if (!ht_find_dev(a, cur_ht_keys, cur_ht_vals, cur_ht_mask, f, l_local, s_inv)) {
        out_packed[tid] = 0u;
        return;
    }
    if (__ldg(&cur_fp_off_h[f]) == RG_INVALID_OFF) {
        out_packed[tid] = 0u;
        return;
    }
    u64 b_fp = (s_inv == 0u) ? cb : sro_fsym(cb, (int)s_inv);

    u8 q_lo = 0u, q_pml = 0u, q_hi = 0u, cmask4 = 0u, bdelta = 0u;
    eval_state_dev(
        b_fp, h, g_exp, cur_g_sum, cur_dup_mask, cur_m, cur_hmax1,
        a_plus, a_minus, a_pml,
        cur_ht_keys, cur_ht_vals, cur_ht_mask,
        cur_fp_fm, cur_fp_stride, cur_fp_off_h,
        cur_hs, cur_idx, cur_t, cur_pre, cur_pre_off, cur_w,
        has_next, next_g_sum, next_dup_mask, h_next, next_m, next_hmax1,
        next_av_plus, next_av_minus, next_av_pml,
        next_ht_keys, next_ht_vals, next_ht_mask,
        next_fp_fm, next_fp_stride, next_fp_off_hnext,
        next_hs, next_idx, next_t, next_pre, next_pre_off, next_w,
        anon_ctx,
        rl, rr, v_mode_override, 1,
        q_lo, q_pml, q_hi, cmask4, bdelta
    );
    out_packed[tid] = (u32)q_pml | ((u32)q_lo << 8) | ((u32)q_hi << 16) | ((u32)cmask4 << 24);
}
