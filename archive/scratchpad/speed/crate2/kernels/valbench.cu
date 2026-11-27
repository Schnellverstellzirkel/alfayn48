// kernels/valbench.cu (speed agent, 2026-11-20): forms of the leaf value kernel for src/bin/valorder_bench.rs.
// Every form sums the 8 x NP weights in the order of value() (symmetry outer, tuple inner) in WT, so the values are the same bits.
// vb_dense: one thread per leaf over a dense key array (ch_value_p without the slot indirection).
extern "C" __global__ void vb_dense(const float *__restrict__ W, const u64 *__restrict__ keys, float *vals, int n) {
    int j = blockIdx.x * blockDim.x + threadIdx.x;
    if (j < n) vals[j] = value(W, keys[j]);
}
// vb_slot: the live form, keys and values at hash slots named by a list
extern "C" __global__ void vb_slot(const float *__restrict__ W, const u64 *__restrict__ keys, float *vals, const u32 *__restrict__ list, int n) {
    int j = blockIdx.x * blockDim.x + threadIdx.x;
    if (j >= n) return;
    u32 h = list[j]; vals[h] = value(W, keys[h]);
}
// vb_warp: one warp per leaf, lane l loads symmetry (l / NP) + 4 r for rounds r = 0, 1 and tuple l % NP (NP = 8 only);
// then every lane adds the 64 weights in the order of value() through shuffles
extern "C" __global__ void vb_warp(const float *__restrict__ W0, const u64 *__restrict__ keys, float *vals, int n) {
    int g = blockIdx.x * blockDim.x + threadIdx.x; int leaf = g >> 5, lane = g & 31;
    if (leaf >= n) return;
    u64 b = keys[leaf];
    const WT *W = W0 + (size_t)stage_of(b) * NP * T6;
    u64 s[8]; syms(b, s);
    int k = lane / NP, t = lane % NP;
    u64 x0 = s[0], x1 = s[4];   // selects with constant indices: a dynamic index would put s and o in local memory
    #pragma unroll
    for (int q = 1; q < 4; q++) if (q == k) { x0 = s[q]; x1 = s[q + 4]; }
    u32 o0[NP], o1[NP]; idx4(x0, o0); idx4(x1, o1);
    u32 i0 = o0[0], i1 = o1[0];
    #pragma unroll
    for (int p = 1; p < NP; p++) if (p == t) { i0 = o0[p]; i1 = o1[p]; }
    WT a0 = LOADW(&W[t * T6 + i0]), a1 = LOADW(&W[t * T6 + i1]);
    WT v = 0;
    #pragma unroll
    for (int kk = 0; kk < 8; kk++) {
        #pragma unroll
        for (int tt = 0; tt < NP; tt++) v += __shfl_sync(0xffffffffu, kk < 4 ? a0 : a1, (kk & 3) * NP + tt);
    }
    if (lane == 0) vals[leaf] = (float)v;
}
// vb_bcast: the bound of a perfect order: every lane of a warp values the key of the warp's first lane
extern "C" __global__ void vb_bcast(const float *__restrict__ W, const u64 *__restrict__ keys, float *vals, int n) {
    int j = blockIdx.x * blockDim.x + threadIdx.x;
    if (j < n) vals[j] = value(W, keys[j & ~31]);
}
// a bucket order of the leaf list by the low B bits of the board (cells 0 .. B/4 - 1), on the card: histogram, scan, scatter.
// The order inside a bucket depends on the atomics; it changes only the speed, since every leaf's value is its own.
extern "C" __global__ void vb_hist(const unsigned long long *__restrict__ keys, const u32 *__restrict__ list, int n, u32 *hist, u32 bmask) {
    int j = blockIdx.x * blockDim.x + threadIdx.x;
    if (j < n) atomicAdd(&hist[(u32)keys[list[j]] & bmask], 1u);
}
// one block of 1024 threads: exclusive prefix sum of nb bins (nb a multiple of 1024), in place
extern "C" __global__ void vb_scan(u32 *hist, int nb) {
    __shared__ u32 part[1024];
    int per = nb / 1024, t = threadIdx.x; u32 s = 0;
    for (int q = 0; q < per; q++) s += hist[t * per + q];
    part[t] = s; __syncthreads();
    for (int o = 1; o < 1024; o <<= 1) { u32 x = t >= o ? part[t - o] : 0u; __syncthreads(); part[t] += x; __syncthreads(); }
    u32 base = part[t] - s;
    for (int q = 0; q < per; q++) { u32 h = hist[t * per + q]; hist[t * per + q] = base; base += h; }
}
extern "C" __global__ void vb_scatter(const unsigned long long *__restrict__ keys, const u32 *__restrict__ list, int n, u32 *off, u32 bmask, u32 *out) {
    int j = blockIdx.x * blockDim.x + threadIdx.x;
    if (j >= n) return;
    u32 h = list[j]; out[atomicAdd(&off[(u32)keys[h] & bmask], 1u)] = h;
}
// bucket by bits sh .. sh + B - 1 of the board (bmask = 2^B - 1), plain atomics or warp-aggregated ones (agg = 1)
__device__ __forceinline__ u32 vb_bucket(u64 x, u32 sh, u32 bmask) { return (u32)(x >> sh) & bmask; }
extern "C" __global__ void vb_hist2(const unsigned long long *__restrict__ keys, const u32 *__restrict__ list, int n, u32 *hist, u32 sh, u32 bmask, int agg) {
    int j = blockIdx.x * blockDim.x + threadIdx.x;
    bool in = j < n; u32 bk = in ? vb_bucket(keys[list[j]], sh, bmask) : 0xFFFFFFFFu;
    if (!agg) { if (in) atomicAdd(&hist[bk], 1u); return; }
    u32 peers = __match_any_sync(0xffffffffu, bk); int lane = threadIdx.x & 31;
    if (in && lane == __ffs(peers) - 1) atomicAdd(&hist[bk], (u32)__popc(peers));
}
extern "C" __global__ void vb_scatter2(const unsigned long long *__restrict__ keys, const u32 *__restrict__ list, int n, u32 *off, u32 sh, u32 bmask, u32 *out, int agg) {
    int j = blockIdx.x * blockDim.x + threadIdx.x;
    bool in = j < n; u32 h = in ? list[j] : 0u; u32 bk = in ? vb_bucket(keys[h], sh, bmask) : 0xFFFFFFFFu;
    if (!agg) { if (in) out[atomicAdd(&off[bk], 1u)] = h; return; }
    u32 peers = __match_any_sync(0xffffffffu, bk); int lane = threadIdx.x & 31; int leader = __ffs(peers) - 1;
    u32 base = 0; if (in && lane == leader) base = atomicAdd(&off[bk], (u32)__popc(peers));
    base = __shfl_sync(0xffffffffu, base, leader);
    if (in) out[base + __popc(peers & ((1u << lane) - 1u))] = h;
}
// a scan of nb bins over nb / 1024 blocks: vb_scan_a makes each block's 1024 bins an exclusive scan and notes the block total;
// vb_scan_b adds the totals of the earlier blocks
extern "C" __global__ void vb_scan_a(u32 *hist, u32 *tot) {
    __shared__ u32 part[1024];
    int t = threadIdx.x; size_t i = (size_t)blockIdx.x * 1024 + t; u32 s = hist[i];
    part[t] = s; __syncthreads();
    for (int o = 1; o < 1024; o <<= 1) { u32 x = t >= o ? part[t - o] : 0u; __syncthreads(); part[t] += x; __syncthreads(); }
    hist[i] = part[t] - s; if (t == 1023) tot[blockIdx.x] = part[t];
}
extern "C" __global__ void vb_scan_b(u32 *hist, const u32 *__restrict__ tot) {
    __shared__ u32 add;
    if (threadIdx.x == 0) { u32 s = 0; for (u32 q = 0; q < blockIdx.x; q++) s += tot[q]; add = s; }
    __syncthreads();
    hist[(size_t)blockIdx.x * 1024 + threadIdx.x] += add;
}
// vb_group (speed agent, 2026-11-20 07:50): ch_value_p with the loads of a block regrouped. For each symmetry k, the block
// gathers its G * NP table addresses, orders them by a hash of the 32-byte sector (counting sort in shared memory, the
// tuples kept apart), loads them in that order (so the lanes of one warp load read the same sectors where they can),
// puts each value back at its (tuple, leaf) place, and every leaf adds its 8 values in the order of value(). Same sum
// order as value(), so the same bits; the order inside a bucket comes from atomics and changes nothing.
template <int G, int LG, bool SORT = true> __device__ __forceinline__ void vb_group_body(const WT *__restrict__ W0, const unsigned long long *__restrict__ keys,
                                                                       float *vals, const u32 *__restrict__ list, const u32 *__restrict__ count) {
    __shared__ u32 cnt[NP * G]; __shared__ unsigned short ord[NP * G]; __shared__ WT val[NP * G]; __shared__ u32 adr[NP * G]; __shared__ u32 wsum[G / 32];
    const u32 n = count[0]; const int tid = threadIdx.x; const u32 j = blockIdx.x * G + tid;
    if (blockIdx.x * G >= n) return;
    const bool live = j < n;
    u64 b = 0; u32 h = 0; if (live) { h = list[j]; b = keys[h]; }
#ifdef LATEONLY
    const u32 base = live ? (u32)((stage_of(b) - 1) * NP * T6) : 0u;
#else
    const u32 base = live ? (u32)(stage_of(b) * NP * T6) : 0u;
#endif
    u64 s[8]; syms(b, s);
    WT v = 0;
    const int lane = tid & 31, wid = tid >> 5;
    for (int k = 0; k < 8; k++) {
        u32 o[NP]; idx4(s[k], o);
        u32 bk[NP];
        #pragma unroll
        for (int t = 0; t < NP; t++) { u32 a = base + (u32)(t * T6) + o[t]; adr[t * G + tid] = a; bk[t] = SORT ? t * G + (((a >> 3) * 0x9E3779B1u) >> (32 - LG)) : t * G + tid; cnt[t * G + tid] = 0; }
        __syncthreads();
        if (live) {
            #pragma unroll
            for (int t = 0; t < NP; t++) atomicAdd(&cnt[bk[t]], 1u);
        }
        __syncthreads();
        // exclusive scan of cnt[0 .. NP * G): thread tid scans entries NP * tid .. NP * tid + NP - 1
        u32 loc[NP], tot = 0;
        #pragma unroll
        for (int q = 0; q < NP; q++) { loc[q] = tot; tot += cnt[NP * tid + q]; }
        u32 inc = tot;
        #pragma unroll
        for (int d = 1; d < 32; d <<= 1) { u32 y = __shfl_up_sync(0xffffffffu, inc, d); if (lane >= d) inc += y; }
        if (lane == 31) wsum[wid] = inc;
        __syncthreads();
        u32 wo = 0; for (int w = 0; w < wid; w++) wo += wsum[w];
        u32 ex = wo + inc - tot;
        __syncthreads();
        #pragma unroll
        for (int q = 0; q < NP; q++) cnt[NP * tid + q] = ex + loc[q];
        __syncthreads();
        if (live) {
            #pragma unroll
            for (int t = 0; t < NP; t++) { u32 p = atomicAdd(&cnt[bk[t]], 1u); ord[p] = (unsigned short)(t * G + tid); }
        }
        __syncthreads();
        u32 m = 0; for (int w = 0; w < G / 32; w++) m += wsum[w];
        #pragma unroll
        for (int q = 0; q < NP; q++) { u32 p = q * G + tid; if (p < m) { u32 it = ord[p]; val[it] = LOADW(&W0[adr[it]]); } }
        __syncthreads();
        #pragma unroll
        for (int t = 0; t < NP; t++) v += val[t * G + tid];
        __syncthreads();
    }
    if (live) vals[h] = (float)v;
}
extern "C" __global__ void __launch_bounds__(128) vb_group128(const WT *__restrict__ W, const unsigned long long *__restrict__ keys, float *vals, const u32 *__restrict__ list, const u32 *__restrict__ count) { vb_group_body<128, 7>(W, keys, vals, list, count); }
extern "C" __global__ void __launch_bounds__(256) vb_group256(const WT *__restrict__ W, const unsigned long long *__restrict__ keys, float *vals, const u32 *__restrict__ list, const u32 *__restrict__ count) { vb_group_body<256, 8>(W, keys, vals, list, count); }
extern "C" __global__ void __launch_bounds__(128) vb_group128n(const WT *__restrict__ W, const unsigned long long *__restrict__ keys, float *vals, const u32 *__restrict__ list, const u32 *__restrict__ count) { vb_group_body<128, 7, false>(W, keys, vals, list, count); }
// ch_insert_ch (speed agent, 2026-11-20 08:30): ch_insert_c that also counts each new leaf in the bucket histogram, so ch_hist
// (a gather of every leaf key) is not needed
extern "C" __global__ void ch_insert_ch(const u64 *__restrict__ b, const u32 *__restrict__ el, int ne2, unsigned long long *keys, u32 mask,
                                       u32 *mine, u32 *rew, u32 *list, u32 *count, u32 *hist, u32 spec) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    bool in = i < ne2; u32 k = 0, refs = 0; u32 nw[4] = {0, 0, 0, 0};
    if (in) {
        u32 e = el[i >> 1]; int node = (int)(e >> 4), c = (int)(e & 15), t = (i & 1) + 1;
        u64 s = b[node] | ((u64)t << (4 * c));
        size_t o = 4 * ((size_t)node * 32 + c * 2 + (t - 1));
        for (int d = 0; d < 4; d++) {
            u32 r = 0; u64 x = move_board(s, d, r, nullptr, nullptr);
            if (x == s) { mine[o + d] = 0; rew[o + d] = 0; continue; }
            rew[o + d] = r;
            u32 h = hslot(x, mask);
            while (true) {
                unsigned long long old = atomicCAS(&keys[h], 0ULL, (unsigned long long)x);
                if (old == 0ULL) { mine[o + d] = h + 1; nw[k++] = h; atomicAdd(&hist[sort_bucket(x, spec)], 1u); break; }
                if (old == x) { mine[o + d] = h + 1; break; }
                h = (h + 1) & mask;
            }
            refs++;
        }
    }
    int lane = threadIdx.x & 31; u32 x = k;
    for (int of = 1; of < 32; of <<= 1) { u32 y = __shfl_up_sync(0xffffffffu, x, of); if (lane >= of) x += y; }
    u32 total = __shfl_sync(0xffffffffu, x, 31), base = 0;
    if (lane == 31 && total) base = atomicAdd(count, total);
    base = __shfl_sync(0xffffffffu, base, 31);
    u32 st = base + x - k;
    for (u32 q = 0; q < k; q++) list[st + q] = nw[q];
    u32 rs = __reduce_add_sync(0xffffffffu, refs);
    if (lane == 0 && rs) atomicAdd(count + 1, rs);
}
// ch_lookup (speed agent, 2026-11-20 11:45, v19 candidate): the value cache across requests. The hash tables (keys, values) of the
// last requests are kept instead of being zeroed. For every new leaf of this request (list[0 .. count[0])), the kernel looks
// for its key in those tables, newest first; if one holds it, its value there is copied (the value of a leaf is its own, so it
// is the same bits), else the leaf goes to the miss list, which the bucket order and the value kernel then take. The old tables
// are only read here, so there is no race.
struct PrevT { const unsigned long long *k; const float *v; u32 mask; u32 on; };
__device__ __forceinline__ bool prev_find(const PrevT &p, u64 x, float &out) {
    if (!p.on) return false;
    u32 h = hslot(x, p.mask);
    while (true) { unsigned long long k = p.k[h]; if (k == x) { out = p.v[h]; return true; } if (k == 0ULL) return false; h = (h + 1) & p.mask; }
}
extern "C" __global__ void ch_lookup(const unsigned long long *__restrict__ keys, float *vals, const u32 *__restrict__ list, const u32 *__restrict__ count,
                                     PrevT p0, PrevT p1, PrevT p2, PrevT p3, u32 *miss, u32 *mcount) {
    u32 j = blockIdx.x * blockDim.x + threadIdx.x;
    bool in = j < count[0]; bool m = false; u32 h = 0;
    if (in) { h = list[j]; u64 x = keys[h]; float v;
        if (prev_find(p0, x, v) || prev_find(p1, x, v) || prev_find(p2, x, v) || prev_find(p3, x, v)) vals[h] = v; else m = true; }
    u32 b = __ballot_sync(0xffffffffu, m); int lane = threadIdx.x & 31; u32 base = 0;
    if (lane == 0 && b) base = atomicAdd(mcount, (u32)__popc(b));
    base = __shfl_sync(0xffffffffu, base, 0);
    if (m) miss[base + __popc(b & ((1u << lane) - 1u))] = h;
}
// Memory-level parallelism forms of ch_value_p (architecture agent, 2026-11-21). The same loads and the same sum in the same
// order (symmetry outer, tuple inner, one WT accumulator), but all 8 * NP loads are issued into registers before the first add,
// so more misses are in flight per thread. The launch bounds trade warps per SM for registers. Same bits as ch_value_p.
__device__ __forceinline__ float value_mlp(const WT *__restrict__ W0, u64 b) {
#ifdef LATEONLY
    const WT *W = W0 + (size_t)(stage_of(b) - 1) * NP * T6;
#else
    const WT *W = W0 + (size_t)stage_of(b) * NP * T6;
#endif
    u64 s[8]; syms(b, s);
    WT x[8 * NP];
    #pragma unroll
    for (int k = 0; k < 8; k++) { u32 o[NP]; idx4(s[k], o);
        #pragma unroll
        for (int t = 0; t < NP; t++) x[k * NP + t] = LOADW(&W[t * T6 + o[t]]); }
    WT v = 0;
    #pragma unroll
    for (int i = 0; i < 8 * NP; i++) v += x[i];
    return (float)v;
}
#define VB_MLP(NAME, MINB) extern "C" __global__ void __launch_bounds__(128, MINB) NAME(const float *__restrict__ W, \
    const unsigned long long *__restrict__ keys, float *vals, const u32 *__restrict__ list, const u32 *__restrict__ count) { \
    u32 j = blockIdx.x * blockDim.x + threadIdx.x; if (j >= count[0]) return; u32 h = list[j]; vals[h] = value_mlp(W, keys[h]); }
VB_MLP(vb_mlp4, 4)
VB_MLP(vb_mlp6, 6)
VB_MLP(vb_mlp8, 8)
VB_MLP(vb_mlp12, 12)
// the live form with only the launch bounds changed (to separate the bounds from the early loads)
#define VB_LB(NAME, MINB) extern "C" __global__ void __launch_bounds__(128, MINB) NAME(const float *__restrict__ W, \
    const unsigned long long *__restrict__ keys, float *vals, const u32 *__restrict__ list, const u32 *__restrict__ count) { \
    u32 j = blockIdx.x * blockDim.x + threadIdx.x; if (j >= count[0]) return; u32 h = list[j]; vals[h] = value(W, keys[h]); }
VB_LB(vb_lb8, 8)
