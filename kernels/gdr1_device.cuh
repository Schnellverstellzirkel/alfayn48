// kernels/gdr1_device.cuh
// Zero-Tag GPU Direct-Rank Tablebase (GDR1) CUDA Device Lookup.
// 1 byte/state, 0 hash collisions, 16x-17x smaller than VHT2, L2-resident index & ranker.
// Compiles cleanly under both NVRTC/NVCC (GPU) and g++ with a tiny shim (CPU bit-exact unit test).

#ifndef GDR1_DEVICE_CUH
#define GDR1_DEVICE_CUH

struct Gdr1GpuMeta {
    unsigned int g;
    unsigned int smin;
    unsigned int smax;
    unsigned int nfams;
    unsigned int hcap;
    unsigned int hmask;
    unsigned int total_arrs;
    unsigned int all_smin;
    const unsigned long long *__restrict__ hkeys; // [hmask + 1]
    const unsigned int       *__restrict__ hvals; // [hmask + 1]
    const unsigned int       *__restrict__ fam_cs;      // [nfams]
    const unsigned int       *__restrict__ fam_nfree;   // [nfams]
    const unsigned int       *__restrict__ fam_nl;      // [nfams]
    const unsigned int       *__restrict__ fam_nl_core; // [nfams]
    const unsigned int       *__restrict__ fam_fm_base; // [nfams]
    const unsigned long long *__restrict__ fam_loff;    // [nfams * (hcap + 1)]
    const unsigned long long *__restrict__ arr_fm;      // [total_arrs]
    // Shared L2-resident combinadic ranker tables (indexed by chunk len 1..4 & n_free 1..12)
    const unsigned short     *__restrict__ hs_chunk;    // [4 * 65536] (chunk len 1..4 -> row len-1)
    const unsigned int       *__restrict__ idx_chunk;   // [4 * 65536]
    const unsigned int       *__restrict__ r_m;         // [17] chunks m = (n+3)/4
    const unsigned int       *__restrict__ r_w;         // [17 * 4] stride w[j] for n_free, chunk j
    const unsigned int       *__restrict__ r_t_off;     // [17 * 4] offset into r_t_pool
    const unsigned int       *__restrict__ r_pre_off;   // [17 * 4] offset into r_pre_pool
    const unsigned long long *__restrict__ r_t_pool;    // flat u64 pool
    const unsigned long long *__restrict__ r_pre_pool;  // flat u64 pool
    const unsigned char      *__restrict__ data;        // [data_bytes] dense 1B/state
};

__device__ __forceinline__ unsigned long long gdr1_transpose_u64(unsigned long long x) {
    unsigned long long a1 = x & 0xF0F00F0FF0F00F0FULL;
    unsigned long long a2 = x & 0x0000F0F00000F0F0ULL;
    unsigned long long a3 = x & 0x0F0F00000F0F0000ULL;
    unsigned long long a  = a1 | (a2 << 12) | (a3 >> 12);
    unsigned long long b1 = a & 0xFF00FF0000FF00FFULL;
    unsigned long long b2 = a & 0x00FF00FF00000000ULL;
    unsigned long long b3 = a & 0x00000000FF00FF00ULL;
    return b1 | (b2 >> 24) | (b3 << 24);
}

__device__ __forceinline__ unsigned long long gdr1_flip_h_u64(unsigned long long x) {
    return ((x & 0x000F000F000F000FULL) << 12)
         | ((x & 0x00F000F000F000F0ULL) << 4)
         | ((x & 0x0F000F000F000F00ULL) >> 4)
         | ((x & 0xF000F000F000F000ULL) >> 12);
}

__device__ __forceinline__ unsigned long long gdr1_flip_v_u64(unsigned long long x) {
    return ((x & 0x000000000000FFFFULL) << 48)
         | ((x & 0x00000000FFFF0000ULL) << 16)
         | ((x & 0x0000FFFF00000000ULL) >> 16)
         | ((x & 0xFFFF000000000000ULL) >> 48);
}

// Matches Rust `blkt::fsym(b, s)` bit-for-bit for s in 0..8:
// s bit 2 -> transpose, s bit 1 -> flip_v, s bit 0 -> flip_h (verified in blkt.rs)
__device__ __forceinline__ unsigned long long gdr1_fsym_u64(unsigned long long b, unsigned int s) {
    unsigned long long x = (s & 4u) ? gdr1_transpose_u64(b) : b;
    if (s & 2u) x = gdr1_flip_v_u64(x);
    if (s & 1u) x = gdr1_flip_h_u64(x);
    return x;
}

__device__ __forceinline__ unsigned long long gdr1_ge_mask(unsigned long long b, unsigned int g) {
    unsigned long long m = 0ULL;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        unsigned int e = (unsigned int)((b >> (4 * i)) & 0xFu);
        if (e >= g) m |= (0xFULL << (4 * i));
    }
    return m;
}

// GPU equivalent of x86 `_pext_u64(tb, fm)` specialized for 4-bit nibble masks `fm`
__device__ __forceinline__ unsigned long long gdr1_pext_nibbles(unsigned long long tb, unsigned long long fm) {
    unsigned long long out = 0ULL;
    unsigned int sh = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        if ((fm >> (4 * i)) & 1ULL) {
            out |= (((tb >> (4 * i)) & 0xFULL) << sh);
            sh += 4u;
        }
    }
    return out;
}

__device__ __forceinline__ unsigned long long gdr1_rank_u64(
    const Gdr1GpuMeta &meta,
    unsigned int n_free,
    unsigned int h,
    unsigned long long c
) {
    unsigned int m = __ldg(&meta.r_m[n_free]);
    // Last chunk length = ((n_free - 1) & 3) + 1; all earlier chunks have length 4
    unsigned int last_len = ((n_free - 1u) & 3u) + 1u;
    if (m == 1u) {
        return (unsigned long long)__ldg(&meta.idx_chunk[(last_len - 1u) * 65536u + (unsigned int)(c & 0xFFFFULL)]);
    }
    if (m == 2u) {
        unsigned int p1 = (unsigned int)((c >> 16) & 0xFFFFULL);
        unsigned int v1 = (unsigned int)__ldg(&meta.hs_chunk[(last_len - 1u) * 65536u + p1]);
        unsigned int w1 = __ldg(&meta.r_w[n_free * 4u + 1u]);
        unsigned int pre1_off = __ldg(&meta.r_pre_off[n_free * 4u + 1u]);
        unsigned int t0_off   = __ldg(&meta.r_t_off[n_free * 4u + 0u]);
        unsigned long long k = __ldg(&meta.r_pre_pool[pre1_off + h * w1 + v1])
            + (unsigned long long)__ldg(&meta.idx_chunk[(last_len - 1u) * 65536u + p1])
              * __ldg(&meta.r_t_pool[t0_off + (h - v1)]);
        return k + (unsigned long long)__ldg(&meta.idx_chunk[3u * 65536u + (unsigned int)(c & 0xFFFFULL)]);
    }
    unsigned int r = h;
    unsigned long long k = 0ULL;
    for (int j = (int)m - 1; j >= 1; j--) {
        unsigned int clen = (j == (int)m - 1) ? last_len : 4u;
        unsigned int pj = (unsigned int)((c >> (16 * j)) & 0xFFFFULL);
        unsigned int vj = (unsigned int)__ldg(&meta.hs_chunk[(clen - 1u) * 65536u + pj]);
        unsigned int wj = __ldg(&meta.r_w[n_free * 4u + (unsigned int)j]);
        unsigned int pre_off = __ldg(&meta.r_pre_off[n_free * 4u + (unsigned int)j]);
        unsigned int t_off   = __ldg(&meta.r_t_off[n_free * 4u + (unsigned int)(j - 1)]);
        k += __ldg(&meta.r_pre_pool[pre_off + r * wj + vj])
           + (unsigned long long)__ldg(&meta.idx_chunk[(clen - 1u) * 65536u + pj])
             * __ldg(&meta.r_t_pool[t_off + (r - vj)]);
        r -= vj;
    }
    return k + (unsigned long long)__ldg(&meta.idx_chunk[3u * 65536u + (unsigned int)(c & 0xFFFFULL)]);
}

// Exact zero-collision GDR1 probe returning quantized `q_out` (and optionally log survival prob)
__device__ __forceinline__ bool gdr1_probe_q_u64(
    const Gdr1GpuMeta &meta,
    unsigned long long b,
    unsigned char &q_out
) {
    unsigned int ts = 0u;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        unsigned int e = (unsigned int)((b >> (4 * i)) & 0xFu);
        if (e) ts += (1u << e);
    }
    if (ts < meta.smin || ts > meta.smax) return false;
    unsigned long long a = b & gdr1_ge_mask(b, meta.g);
    unsigned int p = (unsigned int)((a * 0x9E3779B97F4A7C15ULL) >> 20) & meta.hmask;
    unsigned int val = 0u;
    while (true) {
        unsigned long long k = __ldg(&meta.hkeys[p]);
        if (k == a) { val = __ldg(&meta.hvals[p]); break; }
        if (k == 0xFFFFFFFFFFFFFFFFULL) return false;
        p = (p + 1u) & meta.hmask;
    }
    unsigned int f   = val >> 20;
    unsigned int l   = (val >> 3) & 0x1FFFFu;
    unsigned int inv = val & 7u;
    unsigned int cs  = __ldg(&meta.fam_cs[f]);
    unsigned int stride = (ts >= meta.all_smin) ? __ldg(&meta.fam_nl[f]) : __ldg(&meta.fam_nl_core[f]);
    if (l >= stride || ts < cs) return false;
    unsigned int h = (ts - cs) >> 1;
    if (h > meta.hcap) return false;
    unsigned long long loff = __ldg(&meta.fam_loff[(unsigned long long)f * (meta.hcap + 1u) + h]);
    if (loff == 0xFFFFFFFFFFFFFFFFULL) return false;
    unsigned long long tb = (inv == 0u) ? b : gdr1_fsym_u64(b, inv);
    unsigned int fm_base = __ldg(&meta.fam_fm_base[f]);
    unsigned long long fm = __ldg(&meta.arr_fm[fm_base + l]);
    unsigned long long c = gdr1_pext_nibbles(tb, fm);
    unsigned int n_free = __ldg(&meta.fam_nfree[f]);
    unsigned long long rk = gdr1_rank_u64(meta, n_free, h, c);
    q_out = __ldg(&meta.data[loff + rk * (unsigned long long)stride + (unsigned long long)l]);
    return true;
}

__device__ __forceinline__ bool gdr1_probe_log_s_u64(
    const Gdr1GpuMeta &meta,
    unsigned long long b_eff,
    float &log_s_out
) {
    unsigned char q = 0u;
    if (!gdr1_probe_q_u64(meta, b_eff, q)) return false;
    if (q == 255u) {
        log_s_out = 0.0f;
    } else if (q == 0u) {
        log_s_out = -30.0f;
    } else {
        float d = (255.0f - (float)q) * (1.0f / 255.0f);
        float p = 1.0f - d * d;
        log_s_out = (p > 1e-13f) ? fmaxf(-30.0f, __logf(p)) : -30.0f;
    }
    return true;
}
#endif // GDR1_DEVICE_CUH
