#include "board.cuh"
typedef unsigned char u8;

#define UNI_LOW 0x1111111111111111ULL
#define UNI_MAX_FAMS 64
#define UNI_MAX_HOMES 32

struct FamMeta {
    u64 cs;
    u64 fm_off;
    u64 bm_off;
    u64 arr_off;
    u64 hs_off;
    u64 idx_off;
    u64 t_off;
    u64 pre_off_base;
    u64 pre_data_off;
    u64 ldata_off;
    u64 loff_base;
    int g;
    int k;
    int n;
    int nl;
    int m;
    int hmax;
    int hmax1;
    int hcap;
    int reg;
    int _pad;
    int w_arr[4];
    int list_base[4];
};

struct UniParams {
    u64 s;
    u64 scap;
    u64 hmask;
    int target;
    int dup;
    int reg;
    int n_home_w;
    int n_home_d;
    int exit_mode; // 0=flat outv, 1=outv*surv1, 2=lin(outv + c.lin_feats)
    float away;
    float vmin;
    float outv;
    float eps;
    float p2;
    float p4;
    float exit_c[4];
    u64 home_w_m[UNI_MAX_HOMES];
    u64 home_w_q[UNI_MAX_HOMES];
    u64 home_d_m[UNI_MAX_HOMES];
    u64 home_d_q[UNI_MAX_HOMES];
    const u16 *a_ptrs[UNI_MAX_FAMS];
    int a_h[UNI_MAX_FAMS]; // content layer h at tile sum s, or -1 if inactive
};

__device__ __forceinline__ float u16_to_f(u16 x) {
    return (float)x * (1.0f / 65535.0f);
}

__device__ __forceinline__ u16 f_to_u16(float x) {
    float c = fminf(fmaxf(x, 0.0f), 1.0f);
    return (u16)(c * 65535.0f + 0.5f);
}

__device__ __forceinline__ u64 pdep_nib_u(u64 c, u64 fm) {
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

__device__ __forceinline__ u64 pext_nib_u(u64 b, u64 fm) {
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

__device__ __forceinline__ u64 fsym_u(u64 b, int k) {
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

__device__ __forceinline__ u64 ge_mask_u(u64 b, int g) {
    u64 m = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if ((int)((b >> (4 * i)) & 0xFULL) >= g) m |= (0xFULL << (4 * i));
    }
    return m;
}

__device__ __forceinline__ bool has_u(u64 b, int v) {
    if (v >= 16) return false;
    u64 z = b ^ ((u64)v * UNI_LOW);
    u64 y = z | (z >> 1) | (z >> 2) | (z >> 3);
    return ((~y) & UNI_LOW) != 0ULL;
}

__device__ __forceinline__ bool adj_cells_u(int p1, int p2) {
    int dr = (p1 >> 2) - (p2 >> 2);
    if (dr < 0) dr = -dr;
    int dc = (p1 & 3) - (p2 & 3);
    if (dc < 0) dc = -dc;
    return (dr + dc) == 1;
}

__device__ __forceinline__ bool top4_border_u(const u8 *pos1, int top) {
    int p0 = (int)pos1[top], p1 = (int)pos1[top - 1], p2 = (int)pos1[top - 2], p3 = (int)pos1[top - 3];
    int r0 = p0 >> 2, c0 = p0 & 3;
    return ((r0 == 0 || r0 == 3) && (p1 >> 2) == r0 && (p2 >> 2) == r0 && (p3 >> 2) == r0)
        || ((c0 == 0 || c0 == 3) && (p1 & 3) == c0 && (p2 & 3) == c0 && (p3 & 3) == c0);
}

__device__ __forceinline__ bool doubled_t_u(u64 b, int v_signed, int target) {
    bool req_adj = (v_signed < 0);
    int v = req_adj ? -v_signed : v_signed;
    u8 cnt[16];
    u8 pos1[16];
    u8 pos2[16];
    #pragma unroll
    for (int i = 0; i < 16; i++) { cnt[i] = 0; pos1[i] = 0; pos2[i] = 0; }
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        int e = (int)((b >> (4 * i)) & 0xFULL);
        if (cnt[e] == 0) pos1[e] = (u8)i;
        else if (cnt[e] == 1) pos2[e] = (u8)i;
        cnt[e]++;
    }
    for (int w = v; w < target; w++) {
        if (cnt[w] == 2) {
            bool ok = true;
            for (int u = w + 1; u < target; u++) {
                if (cnt[u] != 1) { ok = false; break; }
            }
            if (!ok) continue;
            if (!req_adj) return true;
            int wa = (int)pos1[w], wb = (int)pos2[w];
            if (!adj_cells_u(wa, wb)) continue;
            if (w + 1 < target) {
                int pn = (int)pos1[w + 1];
                bool link_w = adj_cells_u(wa, pn) || adj_cells_u(wb, pn)
                    || (w == 10 && target == 15 && (adj_cells_u(wa, (int)pos1[14]) || adj_cells_u(wb, (int)pos1[14])) && top4_border_u(pos1, 14))
                    || (w == 11 && target == 16 && (adj_cells_u(wa, (int)pos1[15]) || adj_cells_u(wb, (int)pos1[15])) && top4_border_u(pos1, 15));
                if (!link_w) continue;
                bool chain_ok = true;
                for (int u = w + 1; u < target - 1; u++) {
                    int pu = (int)pos1[u];
                    int pnext = (int)pos1[u + 1];
                    bool link_ok = adj_cells_u(pu, pnext)
                        || (u == 10 && target == 15 && adj_cells_u(pu, (int)pos1[14]) && top4_border_u(pos1, 14))
                        || (u == 11 && target == 16 && adj_cells_u(pu, (int)pos1[15]) && top4_border_u(pos1, 15));
                    if (!link_ok) { chain_ok = false; break; }
                }
                if (!chain_ok) continue;
            }
            return true;
        }
    }
    return false;
}

__device__ __forceinline__ bool fits_u(u64 b, const u64 *ms, const u64 *qs, int n) {
    for (int i = 0; i < n; i++) {
        if ((b & ms[i]) == qs[i]) return true;
    }
    return false;
}

__device__ __forceinline__ bool has_pair_u(u64 c) {
    u64 h = c ^ (c >> 4);
    u64 hz = ~(h | (h >> 1) | (h >> 2) | (h >> 3)) & UNI_LOW & 0x0FFF0FFF0FFF0FFFULL;
    u64 v = c ^ (c >> 16);
    u64 vz = ~(v | (v >> 1) | (v >> 2) | (v >> 3)) & UNI_LOW & 0x0000FFFFFFFFFFFFULL;
    return (hz | vz) != 0ULL;
}

__device__ __forceinline__ float surv1_u(u64 b, float p2, float p4) {
    u64 z = ~(b | (b >> 1) | (b >> 2) | (b >> 3)) & UNI_LOW;
    int ne = __popcll(z);
    if (ne != 1) return 1.0f;
    int pos = (__ffsll((long long)z) - 1) >> 2;
    float s = 0.0f;
    if (has_pair_u(b | (1ULL << (4 * pos)))) s += p2;
    if (has_pair_u(b | (2ULL << (4 * pos)))) s += p4;
    return s;
}

__device__ __forceinline__ float eval_exit_u(u64 b, const UniParams &P) {
    if (P.exit_mode == 0) return P.outv;
    if (P.exit_mode == 1) return P.outv * surv1_u(b, P.p2, P.p4);
    // exit_mode == 2: clamp(outv + c . lin_feats(b), 0, 1)
    u64 z = ~(b | (b >> 1) | (b >> 2) | (b >> 3)) & UNI_LOW;
    int ne = __popcll(z);
    if (ne > 4) ne = 4;
    u32 mx = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 t = (u32)((b >> (4 * i)) & 0xFULL);
        if (t > mx) mx = t;
    }
    u32 t0 = (u32)(b & 0xFULL);
    u32 t3 = (u32)((b >> 12) & 0xFULL);
    u32 t12 = (u32)((b >> 48) & 0xFULL);
    u32 t15 = (u32)((b >> 60) & 0xFULL);
    float home = (t0 == mx || t3 == mx || t12 == mx || t15 == mx) ? 1.0f : 0.0f;
    int br = 0;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u32 prev = 0;
        bool inc = false, dec = false;
        #pragma unroll
        for (int j = 0; j < 4; j++) {
            int cell = (k < 4) ? (4 * k + j) : (4 * j + (k - 4));
            u32 v = (u32)((b >> (4 * cell)) & 0xFULL);
            if (v == 0) continue;
            if (prev != 0) {
                if (v > prev) inc = true;
                else if (v < prev) dec = true;
            }
            prev = v;
        }
        if (inc && dec) br++;
    }
    if (br > 3) br = 3;
    float s1 = surv1_u(b, P.p2, P.p4);
    float val = P.outv + P.exit_c[0] * (float)ne + P.exit_c[1] * home + P.exit_c[2] * (float)br + P.exit_c[3] * s1;
    return fminf(fmaxf(val, 0.0f), 1.0f);
}

__device__ __forceinline__ u64 mv_uni(u64 b, int d, bool &made_g, const u32 *__restrict__ rl, const u32 *__restrict__ rr) {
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
    made_g = (w >> 16) != 0;
    return (d >= 2) ? transpose(o) : o;
}

__device__ __forceinline__ u64 rank_uni(
    int h, u64 c, const FamMeta &F,
    const u16 *__restrict__ hs_all,
    const u32 *__restrict__ idx_all,
    const u64 *__restrict__ t_all,
    const u64 *__restrict__ pre_all,
    const u64 *__restrict__ pre_off
) {
    const u16 *hs = hs_all + F.hs_off;
    const u32 *ix = idx_all + F.idx_off;
    const u64 *ta = t_all + F.t_off;
    const u64 *pa = pre_all + F.pre_data_off;
    const u64 *po = pre_off + F.pre_off_base;
    int r = h;
    u64 k = 0;
    for (int j = F.m - 1; j >= 1; j--) {
        u32 p = (u32)((c >> (16 * j)) & 0xFFFFULL);
        int v = (int)__ldg(&hs[(size_t)j * 65536 + p]);
        u64 poff = po[j] + (u64)r * (u64)F.w_arr[j] + (u64)v;
        u64 pre_v = __ldg(&pa[poff]);
        u32 idx_v = __ldg(&ix[(size_t)j * 65536 + p]);
        u64 t_prev = __ldg(&ta[(size_t)(j - 1) * F.hmax1 + (r - v)]);
        k += pre_v + (u64)idx_v * t_prev;
        r -= v;
    }
    return k + (u64)__ldg(&ix[c & 0xFFFFULL]);
}

__device__ __forceinline__ u64 unrank_uni(
    int h, u64 p, const FamMeta &F,
    const u64 *__restrict__ t_all,
    const u64 *__restrict__ pre_all,
    const u64 *__restrict__ pre_off,
    const u16 *__restrict__ ldata_all,
    const u64 *__restrict__ loff_all
) {
    const u64 *ta = t_all + F.t_off;
    const u64 *pa = pre_all + F.pre_data_off;
    const u64 *po = pre_off + F.pre_off_base;
    const u16 *ld = ldata_all + F.ldata_off;
    const u64 *lo_arr = loff_all + F.loff_base;
    int r = h;
    u64 q = p;
    u64 c = 0;
    for (int j = F.m - 1; j >= 1; j--) {
        int wj = F.w_arr[j];
        u64 row_base = po[j] + (u64)r * (u64)wj;
        int lo = 0, hi = wj - 2;
        while (lo < hi) {
            int mid = (lo + hi + 1) >> 1;
            if (__ldg(&pa[row_base + mid]) <= q) lo = mid;
            else hi = mid - 1;
        }
        int v = lo;
        q -= __ldg(&pa[row_base + v]);
        u64 tt = __ldg(&ta[(size_t)(j - 1) * F.hmax1 + (r - v)]);
        u64 quot = q / tt;
        q %= tt;
        u64 loff = __ldg(&lo_arr[F.list_base[j] + v]);
        u16 pat = __ldg(&ld[loff + quot]);
        c |= ((u64)pat) << (16 * j);
        r -= v;
    }
    u64 loff0 = __ldg(&lo_arr[F.list_base[0] + r]);
    c |= (u64)__ldg(&ld[loff0 + q]);
    return c;
}

// 100%-Coalesced Pass A for family `fi` at content layer `h`:
// Each block handles ONE content index `p` across a tile of 256 arrangements `l`,
// computing unrank(h,p) and ne*rank_dev ONCE in shared memory and coalescing all HBM2e reads!
extern "C" __global__ void uni_pass_a_u16(
    int fi, int h, u64 len_h, int has_v1, int has_v2, float p2, float p4,
    const u16 *__restrict__ v1,
    const u16 *__restrict__ v2,
    u16 *__restrict__ a_out,
    const FamMeta *__restrict__ fams,
    const u16 *__restrict__ hs_all,
    const u32 *__restrict__ idx_all,
    const u64 *__restrict__ t_all,
    const u64 *__restrict__ pre_all,
    const u64 *__restrict__ pre_off,
    const u16 *__restrict__ ldata_all,
    const u64 *__restrict__ loff_all
) {
    FamMeta F = fams[fi];
    u64 nl = (u64)F.nl;
    if (nl == 1ULL) {
        u64 p = (u64)blockIdx.x * (u64)blockDim.x + (u64)threadIdx.x;
        if (p >= len_h) return;
        u64 c = unrank_uni(h, p, F, t_all, pre_all, pre_off, ldata_all, loff_all);
        int ne = 0;
        float acc2 = 0.0f, acc4 = 0.0f;
        for (int j = 0; j < F.n; j++) {
            if (((c >> (4 * j)) & 0xFULL) != 0ULL) continue;
            if (has_v1) {
                u64 p1 = rank_uni(h + 1, c | (1ULL << (4 * j)), F, hs_all, idx_all, t_all, pre_all, pre_off);
                acc2 += u16_to_f(__ldg(&v1[p1]));
            }
            if (has_v2) {
                u64 p2 = rank_uni(h + 2, c | (2ULL << (4 * j)), F, hs_all, idx_all, t_all, pre_all, pre_off);
                acc4 += u16_to_f(__ldg(&v2[p2]));
            }
            ne++;
        }
        if (ne == 0) {
            a_out[p] = 0;
            return;
        }
        float s2 = p2 / (float)ne;
        float s4 = p4 / (float)ne;
        a_out[p] = f_to_u16(acc2 * s2 + acc4 * s4);
        return;
    }
    if (nl < 32ULL) {
        int nli = (int)nl;
        int ppb = 256 / nli;
        if (ppb > 32) ppb = 32;
        __shared__ u64 s_p1[32][16];
        __shared__ u64 s_p2[32][16];
        __shared__ int s_ne[32];
        int tx = (int)threadIdx.x;
        u64 base_p = (u64)blockIdx.x * (u64)ppb;
        if (tx < ppb) {
            u64 pp = base_p + (u64)tx;
            if (pp < len_h) {
                u64 c = unrank_uni(h, pp, F, t_all, pre_all, pre_off, ldata_all, loff_all);
                int ne = 0;
                for (int j = 0; j < F.n; j++) {
                    if (((c >> (4 * j)) & 0xFULL) != 0ULL) continue;
                    s_p1[tx][ne] = has_v1 ? rank_uni(h + 1, c | (1ULL << (4 * j)), F, hs_all, idx_all, t_all, pre_all, pre_off) : 0ULL;
                    s_p2[tx][ne] = has_v2 ? rank_uni(h + 2, c | (2ULL << (4 * j)), F, hs_all, idx_all, t_all, pre_all, pre_off) : 0ULL;
                    ne++;
                }
                s_ne[tx] = ne;
            } else {
                s_ne[tx] = -1;
            }
        }
        __syncthreads();
        int total_t = ppb * nli;
        if (tx >= total_t) return;
        int slot = tx / nli;
        u64 l = (u64)(tx - slot * nli);
        u64 p = base_p + (u64)slot;
        int ne = s_ne[slot];
        if (ne < 0) return;
        if (ne == 0) {
            a_out[p * nl + l] = 0;
            return;
        }
        float acc2 = 0.0f, acc4 = 0.0f;
        for (int k = 0; k < ne; k++) {
            if (has_v1) acc2 += u16_to_f(__ldg(&v1[s_p1[slot][k] * nl + l]));
            if (has_v2) acc4 += u16_to_f(__ldg(&v2[s_p2[slot][k] * nl + l]));
        }
        float s2 = p2 / (float)ne;
        float s4 = p4 / (float)ne;
        a_out[p * nl + l] = f_to_u16(acc2 * s2 + acc4 * s4);
        return;
    }
    u64 bd = (u64)blockDim.x;
    u64 blocks_l = (nl + bd - 1ULL) / bd;
    u64 bid = (u64)blockIdx.x;
    u64 p = bid / blocks_l;
    if (p >= len_h) return;
    u64 l = (bid - p * blocks_l) * bd + (u64)threadIdx.x;

    __shared__ u64 s_p1[16];
    __shared__ u64 s_p2[16];
    __shared__ int s_ne;

    if (threadIdx.x == 0) {
        u64 c = unrank_uni(h, p, F, t_all, pre_all, pre_off, ldata_all, loff_all);
        int ne = 0;
        for (int j = 0; j < F.n; j++) {
            if (((c >> (4 * j)) & 0xFULL) != 0ULL) continue;
            s_p1[ne] = has_v1 ? rank_uni(h + 1, c | (1ULL << (4 * j)), F, hs_all, idx_all, t_all, pre_all, pre_off) : 0ULL;
            s_p2[ne] = has_v2 ? rank_uni(h + 2, c | (2ULL << (4 * j)), F, hs_all, idx_all, t_all, pre_all, pre_off) : 0ULL;
            ne++;
        }
        s_ne = ne;
    }
    __syncthreads();

    if (l >= nl) return;
    int ne = s_ne;
    if (ne == 0) {
        a_out[p * nl + l] = 0;
        return;
    }
    float acc2 = 0.0f, acc4 = 0.0f;
    for (int k = 0; k < ne; k++) {
        if (has_v1) acc2 += u16_to_f(__ldg(&v1[s_p1[k] * nl + l]));
        if (has_v2) acc4 += u16_to_f(__ldg(&v2[s_p2[k] * nl + l]));
    }
    float s2 = p2 / (float)ne;
    float s4 = p4 / (float)ne;
    a_out[p * nl + l] = f_to_u16(acc2 * s2 + acc4 * s4);
}

// 100%-Coalesced Multi-Family Pass V for family `fi` at content layer `h` (tile sum Pp->s):
// Computes unrank_uni(h, p) ONCE per 256-thread block in shared memory!
extern "C" __global__ void uni_pass_v_u16(
    int fi, int h, u64 len_h, int write_mk,
    const UniParams *__restrict__ Pp,
    u16 *__restrict__ v0_out,
    u8 *__restrict__ mk_out,
    const FamMeta *__restrict__ fams,
    const u32 *__restrict__ rl,
    const u32 *__restrict__ rr,
    const u64 *__restrict__ fm_all,
    const u64 *__restrict__ bm_all,
    const u64 *__restrict__ arr_all,
    const u8 *__restrict__ arr_safe_fi,
    const u64 *__restrict__ ht_keys,
    const u64 *__restrict__ ht_vals,
    const u16 *__restrict__ hs_all,
    const u32 *__restrict__ idx_all,
    const u64 *__restrict__ t_all,
    const u64 *__restrict__ pre_all,
    const u64 *__restrict__ pre_off,
    const u16 *__restrict__ ldata_all,
    const u64 *__restrict__ loff_all
) {
    const UniParams &P = *Pp;
    FamMeta F = fams[fi];
    u64 nl = (u64)F.nl;
    u64 p, l, c;
    if (nl == 1ULL) {
        p = (u64)blockIdx.x * (u64)blockDim.x + (u64)threadIdx.x;
        if (p >= len_h) return;
        l = 0ULL;
        c = unrank_uni(h, p, F, t_all, pre_all, pre_off, ldata_all, loff_all);
    } else if (nl < 32ULL) {
        int nli = (int)nl;
        int ppb = 256 / nli;
        if (ppb > 32) ppb = 32;
        __shared__ u64 s_c_multi[32];
        int tx = (int)threadIdx.x;
        u64 base_p = (u64)blockIdx.x * (u64)ppb;
        if (tx < ppb) {
            u64 pp = base_p + (u64)tx;
            if (pp < len_h) {
                s_c_multi[tx] = unrank_uni(h, pp, F, t_all, pre_all, pre_off, ldata_all, loff_all);
            }
        }
        __syncthreads();
        int total_t = ppb * nli;
        if (tx >= total_t) return;
        int slot = tx / nli;
        p = base_p + (u64)slot;
        if (p >= len_h) return;
        l = (u64)(tx - slot * nli);
        c = s_c_multi[slot];
    } else {
        u64 bd = (u64)blockDim.x;
        u64 blocks_l = (nl + bd - 1ULL) / bd;
        u64 bid = (u64)blockIdx.x;
        p = bid / blocks_l;
        if (p >= len_h) return;
        l = (bid - p * blocks_l) * bd + (u64)threadIdx.x;
        __shared__ u64 s_c;
        if (threadIdx.x == 0) {
            s_c = unrank_uni(h, p, F, t_all, pre_all, pre_off, ldata_all, loff_all);
        }
        __syncthreads();
        if (l >= nl) return;
        c = s_c;
    }
    u64 fm_l = __ldg(&fm_all[F.fm_off + l]);
    u64 bm_l = __ldg(&bm_all[F.bm_off + l]);
    u64 arr_l = __ldg(&arr_all[F.arr_off + l]);
    bool safe_l = (__ldg(&arr_safe_fi[l]) != 0);
    const u16 *af_self = P.a_ptrs[fi];

    u64 b = pdep_nib_u(c, fm_l) | arr_l;
    float best = 0.0f;
    float vals[4];

    #pragma unroll
    for (int d = 0; d < 4; d++) {
        bool made_g = false;
        u64 b2 = mv_uni(b, d, made_g, rl, rr);
        float v;
        if (b2 == b) {
            v = -1.0f;
        } else if (!made_g && safe_l && (b2 & bm_l) == arr_l) {
            u64 p2 = rank_uni(h, pext_nib_u(b2, fm_l), F, hs_all, idx_all, t_all, pre_all, pre_off);
            v = u16_to_f(__ldg(&af_self[p2 * nl + l]));
        } else if (has_u(b2, P.target)) {
            v = (P.n_home_w == 0 || fits_u(b2, P.home_w_m, P.home_w_q, P.n_home_w)) ? 1.0f : P.away;
        } else if (P.dup != 0 && doubled_t_u(b2, P.dup, P.target)) {
            v = (P.n_home_d == 0 || fits_u(b2, P.home_d_m, P.home_d_q, P.n_home_d)) ? 1.0f : P.away;
        } else {
            // Hash lookup in global SoA Uni table (16 MB -> L2 cached on A100!)
            u64 a = b2 & ge_mask_u(b2, F.g);
            u64 slot = (((a ^ ((u64)P.reg * 0xD6E8FEB86659FD93ULL)) * 0x9E3779B97F4A7C15ULL) >> 20) & P.hmask;
            bool found = false;
            u64 meta = 0;
            for (;;) {
                u64 kk = __ldg(&ht_keys[slot]);
                if (kk == a) {
                    u64 mm = __ldg(&ht_vals[slot]);
                    if ((int)(mm & 0xFFULL) == P.reg) { found = true; meta = mm; break; }
                }
                if (kk == 0xFFFFFFFFFFFFFFFFULL) break;
                slot = (slot + 1ULL) & P.hmask;
            }
            if (!found) {
                v = eval_exit_u(b2, P);
            } else {
                int f2 = (int)((meta >> 16) & 0xFFFFULL);
                u64 j2 = (meta >> 32);
                int t2 = (int)((meta >> 8) & 0xFFULL);
                int h2 = P.a_h[f2];
                const u16 *af2 = P.a_ptrs[f2];
                if (h2 < 0 || af2 == nullptr) {
                    v = 0.0f;
                } else {
                    FamMeta F2 = fams[f2];
                    u64 tb = (t2 == 0) ? b2 : fsym_u(b2, t2);
                    u64 fm2 = __ldg(&fm_all[F2.fm_off + j2]);
                    u64 p2 = rank_uni(h2, pext_nib_u(tb, fm2), F2, hs_all, idx_all, t_all, pre_all, pre_off);
                    v = u16_to_f(__ldg(&af2[p2 * (u64)F2.nl + j2]));
                }
            }
        }
        vals[d] = v;
        if (v > best) best = v;
    }

    u64 out_idx = p * nl + l;
    v0_out[out_idx] = f_to_u16(best);
    if (write_mk) {
        u8 m = 0;
        if (best > P.vmin) {
            u8 legal = 0;
            float thresh = best - P.eps;
            #pragma unroll
            for (int d = 0; d < 4; d++) {
                if (vals[d] >= 0.0f) {
                    legal |= (1u << d);
                    if (vals[d] >= thresh) m |= (1u << d);
                }
            }
            if (m == legal) m = 0;
        }
        mk_out[out_idx] = m;
    }
}
