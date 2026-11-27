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
