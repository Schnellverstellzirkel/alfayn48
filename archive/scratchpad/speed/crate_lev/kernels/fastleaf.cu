#ifdef FAR_CB
// G2048_LEAFFAR (data agent, 2026-11-22): the far-row term of search::lv (src/repr_far.rs FAR_CU) on every value() below
template <typename T> __device__ __forceinline__ float leafv_(const T *__restrict__ W, u64 x) { return leaf_far(x, value(W, x)); }
#define value(W, x) leafv_(W, x)
#endif
// kernels/fastleaf.cu: the kernels of the GPU move server (src/fastgpu.rs), appended to td.cu and board.cuh at compile time.
// Copied on 2026-11-17 from the KERNEL text of src/gpuleaf.rs (speed agent): value of a leaf and the last chance layer
// of the 3-ply search, summed in double in the cell and tile order of Search::flast.

extern "C" __global__ void leaf_values(const float *__restrict__ W, const u64 *__restrict__ b, float *out, int n) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n) out[i] = value(W, b[i]);
}
// the search's chance(a, 1): mean over the new tile of the best (reward + V) over the legal moves,
// summed in double in the same cell and tile order as Search::chance_raw
extern "C" __global__ void chance1_values(const float *__restrict__ W, const u64 *__restrict__ b, float *out, int n) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i];
    int ne = 0;
    for (int c = 0; c < 16; c++) ne += ((a >> (4 * c)) & 0xF) == 0;
    if (ne == 0) { out[i] = value(W, a); return; }
    double sum = 0.0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            u64 s = a | ((u64)t << (4 * c));
            float best = 0.f; bool any = false;
            double msum = 0.0; int mcnt = 0; (void)msum; (void)mcnt;   // G2048_MAXLAM
            for (int d = 0; d < 4; d++) {
                u32 r = 0;
                u64 x = move_board(s, d, r, nullptr, nullptr);
                if (x == s) continue;
                float v = (float)r + value(W, x);
                msum += (double)v; mcnt++;
                if (!any || v > best) { best = v; any = true; }
            }
#ifdef MAXLAM
#ifdef MAXLAMLO
            { u64 lsum = 1ull << t; for (int q = 0; q < 16; q++) { u32 e = (u32)((a >> (4 * q)) & 15); if (e) lsum += 1ull << e; } if (lsum < MAXLAMLO) mcnt = 0; }
#endif
            if (any && mcnt > 0) best = (float)((double)best - MAXLAM * ((double)best - msum / (double)mcnt));
#endif
            sum += (t == 1 ? 0.9 : 0.1) * (double)best;
        }
    }
    out[i] = (float)(sum / ne);
}
// deduplicated version of chance1_values in three kernels: insert every child afterstate into a hash table
// (key 0 = empty slot; an afterstate always holds a tile), evaluate each distinct key once, then combine
__device__ __forceinline__ u32 hslot(u64 x, u32 mask) { return (u32)((x * 0x9E3779B97F4A7C15ULL) >> 40) & mask; }
extern "C" __global__ void ch_insert(const u64 *__restrict__ b, int n, unsigned long long *keys, u32 mask) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n * 32) return;
    u64 a = b[i >> 5]; int c = (i & 31) >> 1, t = (i & 1) + 1;
    if ((a >> (4 * c)) & 0xF) return;
    u64 s = a | ((u64)t << (4 * c));
    for (int d = 0; d < 4; d++) {
        u32 r = 0; u64 x = move_board(s, d, r, nullptr, nullptr);
        if (x == s) continue;
        u32 h = hslot(x, mask);
        while (true) {
            unsigned long long old = atomicCAS(&keys[h], 0ULL, (unsigned long long)x);
            if (old == 0ULL || old == x) break;
            h = (h + 1) & mask;
        }
    }
}
extern "C" __global__ void ch_value(const float *__restrict__ W, const unsigned long long *__restrict__ keys, float *vals, u32 size) {
    u32 i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= size) return;
    u64 x = keys[i];
    if (x) vals[i] = value(W, x);
}
// packed form of ch_value (2026-11-19): the hash table is about one tenth full, so in ch_value most threads of a group have
// nothing to read and the card overlaps few reads. ch_pack lists the slots that hold a key (in any order: a value is
// written to the slot of its key), ch_value_packed values the keys of the list with every thread at work.
extern "C" __global__ void ch_pack(const unsigned long long *__restrict__ keys, u32 size, u32 *list, u32 *count) {
    u32 i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= size) return;
    if (keys[i]) list[atomicAdd(count, 1u)] = i;
}
extern "C" __global__ void ch_value_packed(const float *__restrict__ W, const unsigned long long *__restrict__ keys, float *vals, const u32 *__restrict__ list, u32 m) {
    u32 j = blockIdx.x * blockDim.x + threadIdx.x;
    if (j >= m) return;
    u32 i = list[j];
    vals[i] = value(W, keys[i]);
}
// ordered form (2026-11-19): the leaves are valued in the order of the chance nodes of the request, so the leaves of one
// game (boards that share most of their cells, hence most of their table entries) are read close in time and find those
// entries in the cache of the card. ch_insert_o is ch_insert that also notes, for every leaf it is the first to put
// into the table, the slot it took (mine[4 * i + d] = slot + 1, else 0); ch_value_o walks that array.
extern "C" __global__ void ch_insert_o(const u64 *__restrict__ b, int n, unsigned long long *keys, u32 mask, u32 *mine) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n * 32) return;
    u64 a = b[i >> 5]; int c = (i & 31) >> 1, t = (i & 1) + 1;
    u32 got[4] = {0, 0, 0, 0};
    if (!((a >> (4 * c)) & 0xF)) {
        u64 s = a | ((u64)t << (4 * c));
        for (int d = 0; d < 4; d++) {
            u32 r = 0; u64 x = move_board(s, d, r, nullptr, nullptr);
            if (x == s) continue;
            u32 h = hslot(x, mask);
            while (true) {
                unsigned long long old = atomicCAS(&keys[h], 0ULL, (unsigned long long)x);
                if (old == 0ULL) { got[d] = (h + 1) | 0x80000000u; break; }   // the first to put this leaf into the table: it will be valued from here
                if (old == x) { got[d] = h + 1; break; }                       // held already: only its slot is noted (for ch_combine_o)
                h = (h + 1) & mask;
            }
        }
    }
    mine[4 * i] = got[0]; mine[4 * i + 1] = got[1]; mine[4 * i + 2] = got[2]; mine[4 * i + 3] = got[3];
}
extern "C" __global__ void ch_value_o(const float *__restrict__ W, const unsigned long long *__restrict__ keys, float *vals, const u32 *__restrict__ mine, u32 total) {
    u32 j = blockIdx.x * blockDim.x + threadIdx.x;
    if (j >= total) return;
    u32 s = mine[j];
    if (s & 0x80000000u) { u32 h = (s & 0x7FFFFFFFu) - 1; vals[h] = value(W, keys[h]); }
}
// ch_combine with the slots that ch_insert_o noted: the value of a leaf is read at its slot, without hashing it again
extern "C" __global__ void ch_combine_o(const float *__restrict__ W, const u64 *__restrict__ b, float *out, int n,
                                        const float *__restrict__ vals, const u32 *__restrict__ mine) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i];
    int ne = 0;
    for (int c = 0; c < 16; c++) ne += ((a >> (4 * c)) & 0xF) == 0;
    if (ne == 0) { out[i] = value(W, a); return; }
    double sum = 0.0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            u64 s = a | ((u64)t << (4 * c));
            const u32 *m = mine + 4 * ((size_t)i * 32 + c * 2 + (t - 1));
            float best = 0.f; bool any = false;
            double msum = 0.0; int mcnt = 0; (void)msum; (void)mcnt;   // G2048_MAXLAM
            for (int d = 0; d < 4; d++) {
                u32 r = 0;
                u64 x = move_board(s, d, r, nullptr, nullptr);
                if (x == s) continue;
                float v = (float)r + vals[(m[d] & 0x7FFFFFFFu) - 1];
                msum += (double)v; mcnt++;
                if (!any || v > best) { best = v; any = true; }
            }
#ifdef MAXLAM
#ifdef MAXLAMLO
            { u64 lsum = 1ull << t; for (int q = 0; q < 16; q++) { u32 e = (u32)((a >> (4 * q)) & 15); if (e) lsum += 1ull << e; } if (lsum < MAXLAMLO) mcnt = 0; }
#endif
            if (any && mcnt > 0) best = (float)((double)best - MAXLAM * ((double)best - msum / (double)mcnt));
#endif
            sum += (t == 1 ? 0.9 : 0.1) * (double)best;
        }
    }
    out[i] = (float)(sum / ne);
}
// dense form (2026-11-19 16:00): ch_insert_p is ch_insert_o that also notes the reward of every move (rew, so
// ch_combine_p computes no move) and appends the slots of the leaves it was the first to hold to a dense list, in
// groups of up to 4 by one atomicAdd; the groups follow the order in which the threads ran, which is close to the order
// of the request. ch_value_p values list[0 .. count): every lane of a warp has a leaf. The count stays on the card.
extern "C" __global__ void ch_insert_p(const u64 *__restrict__ b, int n, unsigned long long *keys, u32 mask, u32 *mine, u32 *rew,
                                       u32 *list, u32 *count) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n * 32) return;
    u64 a = b[i >> 5]; int c = (i & 31) >> 1, t = (i & 1) + 1;
    u32 got[4] = {0, 0, 0, 0}, rw[4] = {0, 0, 0, 0}, nw[4] = {0, 0, 0, 0}; u32 k = 0;
    if (!((a >> (4 * c)) & 0xF)) {
        u64 s = a | ((u64)t << (4 * c));
        for (int d = 0; d < 4; d++) {
            u32 r = 0; u64 x = move_board(s, d, r, nullptr, nullptr);
            if (x == s) continue;
            rw[d] = r;
            u32 h = hslot(x, mask);
            while (true) {
                unsigned long long old = atomicCAS(&keys[h], 0ULL, (unsigned long long)x);
                if (old == 0ULL) { got[d] = h + 1; nw[k++] = h; break; }
                if (old == x) { got[d] = h + 1; break; }
                h = (h + 1) & mask;
            }
        }
    }
    mine[4 * i] = got[0]; mine[4 * i + 1] = got[1]; mine[4 * i + 2] = got[2]; mine[4 * i + 3] = got[3];
    rew[4 * i] = rw[0]; rew[4 * i + 1] = rw[1]; rew[4 * i + 2] = rw[2]; rew[4 * i + 3] = rw[3];
    if (k) { u32 base = atomicAdd(count, k); for (u32 q = 0; q < k; q++) list[base + q] = nw[q]; }
}
// ch_insert_p with one thread per (chance node, new tile) that loops over the empty cells (2026-11-19 22:00): the form
// with a thread per (node, cell, tile) left the lanes of the occupied cells idle (on a board with two empty cells, 28
// of the 32 lanes of a node). Same table, same slots, same rewards; the list holds the same leaves in another order.
extern "C" __global__ void ch_insert_q(const u64 *__restrict__ b, int n, unsigned long long *keys, u32 mask, u32 *mine, u32 *rew,
                                       u32 *list, u32 *count) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n * 2) return;
    int node = i >> 1, t = (i & 1) + 1;
    u64 a = b[node]; u32 refs = 0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        u64 s = a | ((u64)t << (4 * c));
        size_t o = 4 * ((size_t)node * 32 + c * 2 + (t - 1));
        u32 nw[4]; u32 k = 0;
        for (int d = 0; d < 4; d++) {
            u32 r = 0; u64 x = move_board(s, d, r, nullptr, nullptr);
            if (x == s) { mine[o + d] = 0; rew[o + d] = 0; continue; }
            rew[o + d] = r;
            u32 h = hslot(x, mask);
            while (true) {
                unsigned long long old = atomicCAS(&keys[h], 0ULL, (unsigned long long)x);
                if (old == 0ULL) { mine[o + d] = h + 1; nw[k++] = h; break; }
                if (old == x) { mine[o + d] = h + 1; break; }
                h = (h + 1) & mask;
            }
            refs++;
        }
        if (k) { u32 base = atomicAdd(count, k); for (u32 q = 0; q < k; q++) list[base + q] = nw[q]; }
    }
    if (refs) atomicAdd(count + 1, refs);   // leaf references (legal moves), for the profile
}
extern "C" __global__ void ch_value_p(const float *__restrict__ W, const unsigned long long *__restrict__ keys, float *vals,
                                      const u32 *__restrict__ list, const u32 *__restrict__ count) {
    u32 j = blockIdx.x * blockDim.x + threadIdx.x;
    if (j >= count[0]) return;
    u32 h = list[j]; vals[h] = value(W, keys[h]);
}
extern "C" __global__ void ch_combine_p(const float *__restrict__ W, const u64 *__restrict__ b, float *out, int n,
                                        const float *__restrict__ vals, const u32 *__restrict__ mine, const u32 *__restrict__ rew) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i];
    int ne = 0;
    for (int c = 0; c < 16; c++) ne += ((a >> (4 * c)) & 0xF) == 0;
    if (ne == 0) { out[i] = value(W, a); return; }
    double sum = 0.0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            size_t o = 4 * ((size_t)i * 32 + c * 2 + (t - 1));
            float best = 0.f; bool any = false;
            double msum = 0.0; int mcnt = 0; (void)msum; (void)mcnt;   // G2048_MAXLAM
            for (int d = 0; d < 4; d++) {
                u32 m = mine[o + d];
                if (!m) continue;
                float v = (float)rew[o + d] + vals[m - 1];
                msum += (double)v; mcnt++;
                if (!any || v > best) { best = v; any = true; }
            }
#ifdef MAXLAM
#ifdef MAXLAMLO
            { u64 lsum = 1ull << t; for (int q = 0; q < 16; q++) { u32 e = (u32)((a >> (4 * q)) & 15); if (e) lsum += 1ull << e; } if (lsum < MAXLAMLO) mcnt = 0; }
#endif
            if (any && mcnt > 0) best = (float)((double)best - MAXLAM * ((double)best - msum / (double)mcnt));
#endif
            sum += (t == 1 ? 0.9 : 0.1) * (double)best;
        }
    }
    out[i] = (float)(sum / ne);
}
__device__ __forceinline__ float hget(u64 x, const unsigned long long *__restrict__ keys, const float *__restrict__ vals, u32 mask) {
    u32 h = hslot(x, mask);
    while (keys[h] != x) h = (h + 1) & mask;
    return vals[h];
}
extern "C" __global__ void ch_combine(const float *__restrict__ W, const u64 *__restrict__ b, float *out, int n,
                                      const unsigned long long *__restrict__ keys, const float *__restrict__ vals, u32 mask) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i];
    int ne = 0;
    for (int c = 0; c < 16; c++) ne += ((a >> (4 * c)) & 0xF) == 0;
    if (ne == 0) { out[i] = value(W, a); return; }
    double sum = 0.0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            u64 s = a | ((u64)t << (4 * c));
            float best = 0.f; bool any = false;
            double msum = 0.0; int mcnt = 0; (void)msum; (void)mcnt;   // G2048_MAXLAM
            for (int d = 0; d < 4; d++) {
                u32 r = 0;
                u64 x = move_board(s, d, r, nullptr, nullptr);
                if (x == s) continue;
                float v = (float)r + hget(x, keys, vals, mask);
                msum += (double)v; mcnt++;
                if (!any || v > best) { best = v; any = true; }
            }
#ifdef MAXLAM
#ifdef MAXLAMLO
            { u64 lsum = 1ull << t; for (int q = 0; q < 16; q++) { u32 e = (u32)((a >> (4 * q)) & 15); if (e) lsum += 1ull << e; } if (lsum < MAXLAMLO) mcnt = 0; }
#endif
            if (any && mcnt > 0) best = (float)((double)best - MAXLAM * ((double)best - msum / (double)mcnt));
#endif
            sum += (t == 1 ? 0.9 : 0.1) * (double)best;
        }
    }
    out[i] = (float)(sum / ne);
}
// the bucket order of the leaf list (2026-11-20, speed agent): ch_value_p reads the list in the bucket order of the tiles of a few
// cells of the boards (sort_bucket), so neighbouring lanes read the same rows of the tables. Histogram, scan, scatter; the count
// stays on the card. The order inside a bucket follows the atomics and changes only the speed: every leaf's value is its own.
// Warp-aggregated atomics: the lanes of a warp with the same bucket add once.
// the bucket of a board: the tiles of up to 7 cells, the first cell highest; spec = number of cells | cell k << (4 + 4 k)
// (since 03:58: cells 5, 6, 9, 10, the centre, which every symmetry maps onto itself; the CPU proxy gave 12.5 sectors per warp
// load against 14.9 for cells 4 to 7)
__device__ __forceinline__ u32 sort_bucket(u64 x, u32 spec) {
    u32 k = 0, nc = spec & 0xF;
    for (u32 q = 0; q < nc; q++) k = (k << 4) | (u32)((x >> (4 * ((spec >> (4 + 4 * q)) & 0xF))) & 0xF);
    return k;
}
extern "C" __global__ void ch_hist(const unsigned long long *__restrict__ keys, const u32 *__restrict__ list, const u32 *__restrict__ count, u32 *hist, u32 spec) {
    u32 j = blockIdx.x * blockDim.x + threadIdx.x;
    bool in = j < count[0]; u32 bk = in ? sort_bucket(keys[list[j]], spec) : 0xFFFFFFFFu;
    u32 peers = __match_any_sync(0xffffffffu, bk); int lane = threadIdx.x & 31;
    if (in && lane == __ffs(peers) - 1) atomicAdd(&hist[bk], (u32)__popc(peers));
}
// a scan of nb bins over nb / 1024 blocks: ch_scan_a makes each block's 1024 bins an exclusive scan and notes the block total;
// ch_scan_b adds the totals of the earlier blocks
extern "C" __global__ void ch_scan_a(u32 *hist, u32 *tot) {
    __shared__ u32 part[1024];
    int t = threadIdx.x; size_t i = (size_t)blockIdx.x * 1024 + t; u32 s = hist[i];
    part[t] = s; __syncthreads();
    for (int o = 1; o < 1024; o <<= 1) { u32 x = t >= o ? part[t - o] : 0u; __syncthreads(); part[t] += x; __syncthreads(); }
    hist[i] = part[t] - s; if (t == 1023) tot[blockIdx.x] = part[t];
}
extern "C" __global__ void ch_scan_b(u32 *hist, const u32 *__restrict__ tot) {
    __shared__ u32 add;
    if (threadIdx.x == 0) { u32 s = 0; for (u32 q = 0; q < blockIdx.x; q++) s += tot[q]; add = s; }
    __syncthreads();
    hist[(size_t)blockIdx.x * 1024 + threadIdx.x] += add;
}
extern "C" __global__ void ch_scatter(const unsigned long long *__restrict__ keys, const u32 *__restrict__ list, const u32 *__restrict__ count, u32 *off, u32 spec, u32 *out) {
    u32 j = blockIdx.x * blockDim.x + threadIdx.x;
    bool in = j < count[0]; u32 h = in ? list[j] : 0u; u32 bk = in ? sort_bucket(keys[h], spec) : 0xFFFFFFFFu;
    u32 peers = __match_any_sync(0xffffffffu, bk); int lane = threadIdx.x & 31; int leader = __ffs(peers) - 1;
    u32 base = 0; if (in && lane == leader) base = atomicAdd(&off[bk], (u32)__popc(peers));
    base = __shfl_sync(0xffffffffu, base, leader);
    if (in) out[base + __popc(peers & ((1u << lane) - 1u))] = h;
}
// the insert by (node, empty cell, tile) (2026-11-20, speed agent): ch_ecnt counts the empty cells of each node (into a buffer
// padded to a multiple of 1024 and zeroed), ch_scan_a and ch_scan_b make the offsets, ch_elist writes node << 4 | cell for every
// empty cell, and ch_insert_c runs one thread per entry and tile. Same table and slots as ch_insert_q up to the order of the
// probes; the leaf list holds the same leaves in another order. Appends to the list and the reference count are warp-aggregated.
extern "C" __global__ void ch_ecnt(const u64 *__restrict__ b, int n, u32 *cnt) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i]; u32 ne = 0;
    for (int c = 0; c < 16; c++) ne += ((a >> (4 * c)) & 0xF) == 0;
    cnt[i] = ne;
}
extern "C" __global__ void ch_elist(const u64 *__restrict__ b, int n, const u32 *__restrict__ off, u32 *el) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i]; u32 o = off[i];
    for (int c = 0; c < 16; c++) if (!((a >> (4 * c)) & 0xF)) el[o++] = ((u32)i << 4) | (u32)c;
}
extern "C" __global__ void ch_insert_c(const u64 *__restrict__ b, const u32 *__restrict__ el, int ne2, unsigned long long *keys, u32 mask,
                                       u32 *mine, u32 *rew, u32 *list, u32 *count) {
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
                if (old == 0ULL) { mine[o + d] = h + 1; nw[k++] = h; break; }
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
// ch_insert_cz (speed agent, 2026-11-20): ch_insert_c with the freeze of technique T1 (src/search.rs flast_g::<true>). fzm[node]:
// bits 0 to 15 = the frozen cells, bits 32 to 63 = the reward floor fzr; 0 = no freeze. A move of the board after the new tile is
// kept when it moves no frozen cell or its reward is fzr or more; when no legal move is kept, every legal move is. A dropped move
// is noted as an illegal one (mine 0), so ch_combine_p takes the maximum over the kept moves only, as flast_g does.
extern "C" __global__ void ch_insert_cz(const u64 *__restrict__ b, const u32 *__restrict__ el, int ne2, unsigned long long *keys, u32 mask,
                                        u32 *mine, u32 *rew, u32 *list, u32 *count, const u64 *__restrict__ fzm) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    bool in = i < ne2; u32 k = 0, refs = 0; u32 nw[4] = {0, 0, 0, 0};
    if (in) {
        u32 e = el[i >> 1]; int node = (int)(e >> 4), c = (int)(e & 15), t = (i & 1) + 1;
        u64 s = b[node] | ((u64)t << (4 * c));
        size_t o = 4 * ((size_t)node * 32 + c * 2 + (t - 1));
        u64 xs[4]; u32 rs[4]; u32 legal = 0, ok = 0;
        u64 m = fzm[node]; u64 fz = 0; u32 fzr = (u32)(m >> 32);
        for (int q = 0; q < 16; q++) if ((m >> q) & 1) fz |= 0xFULL << (4 * q);
        for (int d = 0; d < 4; d++) {
            u32 r = 0; u64 x = move_board(s, d, r, nullptr, nullptr); xs[d] = x; rs[d] = r;
            if (x == s) continue;
            legal |= 1u << d; if (((x ^ s) & fz) == 0 || r >= fzr) ok |= 1u << d;
        }
        if (fz == 0 || ok == 0) ok = legal;
        for (int d = 0; d < 4; d++) {
            u64 x = xs[d];
            if (!((ok >> d) & 1)) { mine[o + d] = 0; rew[o + d] = 0; continue; }
            rew[o + d] = rs[d];
            u32 h = hslot(x, mask);
            while (true) {
                unsigned long long old = atomicCAS(&keys[h], 0ULL, (unsigned long long)x);
                if (old == 0ULL) { mine[o + d] = h + 1; nw[k++] = h; break; }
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
    u32 rs2 = __reduce_add_sync(0xffffffffu, refs);
    if (lane == 0 && rs2) atomicAdd(count + 1, rs2);
}

// G2048_LEV bits 64 + 128 (architecture agent, 2026-11-24): chance nodes of depth 2 on the card. fzm[i] is the freeze word of
// ch_insert_cz with the flag of a depth-2 node in bit 31 (ignored here). d2_cnt counts the depth-1 children of each node (every
// (empty cell, tile, move) that the freeze keeps; when it keeps none, every legal move, as Search::fz_ok); ch_scan_a and ch_scan_b
// make the offsets; d2_list writes the children with their freeze word and notes in cref (1 + index among the children, 0 = no
// move) and crew, at the slots of ch_insert_cz (4 * (node * 32 + cell * 2 + tile - 1) + move); d2_comb sums a node from the values
// of its children, in the order and with the roundings of GS::ensure_tape: the best move with f32 r + v, strictly greater wins,
// 0.9 or 0.1 times the best in double, divided by the empty cells in double, then to float.
__device__ __forceinline__ u32 d2_ok(u64 s, u64 fz, u32 fzr, u64 *xs, u32 *rs) {
    u32 legal = 0, ok = 0;
    for (int d = 0; d < 4; d++) {
        u32 r = 0; u64 x = move_board(s, d, r, nullptr, nullptr); xs[d] = x; rs[d] = r;
        if (x == s) continue;
        legal |= 1u << d; if (((x ^ s) & fz) == 0 || r >= fzr) ok |= 1u << d;
    }
    if (fz == 0 || ok == 0) ok = legal;
    return ok;
}
__device__ __forceinline__ void d2_fz(u64 m, u64 &fz, u32 &fzr) { fz = 0; fzr = (u32)(m >> 32); for (int q = 0; q < 16; q++) if ((m >> q) & 1) fz |= 0xFULL << (4 * q); }
extern "C" __global__ void d2_cnt(const u64 *__restrict__ b, int n, const u64 *__restrict__ fzm, u32 *cnt) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i], fz; u32 fzr; d2_fz(fzm[i], fz, fzr);
    u32 tot = 0; u64 xs[4]; u32 rs[4];
    for (int c = 0; c < 16; c++) { if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) tot += __popc(d2_ok(a | ((u64)t << (4 * c)), fz, fzr, xs, rs)); }
    cnt[i] = tot;
}
extern "C" __global__ void d2_list(const u64 *__restrict__ b, int n, const u64 *__restrict__ fzm, const u32 *__restrict__ off,
                                   u64 *chb, u64 *chf, u32 *cref, u32 *crew, unsigned long long *ce) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 m = fzm[i], a = b[i], fz; u32 fzr; d2_fz(m, fz, fzr); u64 w0 = m & ~(1ULL << 31);
    u32 o = off[i]; u64 xs[4]; u32 rs[4]; unsigned long long esum = 0;
    for (int c = 0; c < 16; c++) { if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            u32 ok = d2_ok(a | ((u64)t << (4 * c)), fz, fzr, xs, rs);
            for (int d = 0; d < 4; d++) if ((ok >> d) & 1) { for (int q = 0; q < 16; q++) esum += ((xs[d] >> (4 * q)) & 0xF) == 0; }
            size_t base = 4 * ((size_t)i * 32 + c * 2 + (t - 1));
            for (int d = 0; d < 4; d++) {
                if ((ok >> d) & 1) { chb[o] = xs[d]; chf[o] = w0; cref[base + d] = o + 1; crew[base + d] = rs[d]; o++; }
                else { cref[base + d] = 0; crew[base + d] = 0; }
            }
        }
    }
    atomicAdd(ce, esum);   // the empty cells of the children: the size of the leaf table (G2048_LEV bit 256)
}
extern "C" __global__ void d2_comb(const u64 *__restrict__ b, int n, const float *__restrict__ vals, int n1,
                                   const u32 *__restrict__ cref, const u32 *__restrict__ crew, float *out) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i]; int ne = 0;
    for (int c = 0; c < 16; c++) ne += ((a >> (4 * c)) & 0xF) == 0;
    double sum = 0.0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            size_t base = 4 * ((size_t)i * 32 + c * 2 + (t - 1));
            float best = 0.f; bool any = false;
            for (int d = 0; d < 4; d++) {
                u32 m = cref[base + d];
                if (!m) continue;
                float v = (float)crew[base + d] + vals[n1 + m - 1];
                if (!any || v > best) { best = v; any = true; }
            }
            sum += (t == 1 ? 0.9 : 0.1) * (double)best;
        }
    }
    out[i] = (float)(sum / ne);
}

// G2048_LEV bit 512 (with 256): the children of the depth-2 nodes are made unique before the depth-1 pass. dd_ins puts each child
// board in a hash (slot in hs); dd_own keeps the first child of each board (atomicMax of nc - o); dd_rep maps a child to that first
// child when their freeze words are equal, else to itself (so equal boards under different freezes stay apart); ch_scan numbers the
// kept children; dd_put writes them after the depth-1 nodes and counts their empty cells; dd_map maps every child to its number.
extern "C" __global__ void dd_ins(const u64 *__restrict__ chb, int nc, unsigned long long *keys, u32 mask, u32 *hs) {
    int o = blockIdx.x * blockDim.x + threadIdx.x;
    if (o >= nc) return;
    u64 x = chb[o]; u32 h = hslot(x, mask);
    while (true) { unsigned long long old = atomicCAS(&keys[h], 0ULL, (unsigned long long)x); if (old == 0ULL || old == x) break; h = (h + 1) & mask; }
    hs[o] = h;
}
extern "C" __global__ void dd_own(int nc, const u32 *__restrict__ hs, u32 *own) {
    int o = blockIdx.x * blockDim.x + threadIdx.x;
    if (o >= nc) return;
    atomicMax(&own[hs[o]], (u32)(nc - o));
}
extern "C" __global__ void dd_rep(const u64 *__restrict__ chf, int nc, const u32 *__restrict__ hs, const u32 *__restrict__ own, u32 *rep, u32 *flag) {
    int o = blockIdx.x * blockDim.x + threadIdx.x;
    if (o >= nc) return;
    u32 w = (u32)nc - own[hs[o]]; u32 r = chf[w] == chf[o] ? w : (u32)o;
    rep[o] = r; flag[o] = r == (u32)o;
}
extern "C" __global__ void dd_put(const u64 *__restrict__ chb, const u64 *__restrict__ chf, int nc, const u32 *__restrict__ rep, const u32 *__restrict__ idx,
                                  u64 *outb, u64 *outf, u32 *map, unsigned long long *ce) {
    int o = blockIdx.x * blockDim.x + threadIdx.x;
    if (o >= nc || rep[o] != (u32)o) return;
    u32 q = idx[o]; u64 x = chb[o]; outb[q] = x; outf[q] = chf[o]; map[o] = q;
    unsigned long long e = 0; for (int c = 0; c < 16; c++) e += ((x >> (4 * c)) & 0xF) == 0;
    atomicAdd(ce, e);
}
extern "C" __global__ void dd_map(int nc, const u32 *__restrict__ rep, u32 *map) {
    int o = blockIdx.x * blockDim.x + threadIdx.x;
    if (o >= nc) return;
    u32 r = rep[o]; if (r != (u32)o) map[o] = map[r];
}
extern "C" __global__ void d2_comb2(const u64 *__restrict__ b, int n, const float *__restrict__ vals, int n1,
                                    const u32 *__restrict__ cref, const u32 *__restrict__ crew, const u32 *__restrict__ map, float *out) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i]; int ne = 0;
    for (int c = 0; c < 16; c++) ne += ((a >> (4 * c)) & 0xF) == 0;
    double sum = 0.0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            size_t base = 4 * ((size_t)i * 32 + c * 2 + (t - 1));
            float best = 0.f; bool any = false;
            for (int d = 0; d < 4; d++) {
                u32 m = cref[base + d];
                if (!m) continue;
                float v = (float)crew[base + d] + vals[n1 + map[m - 1]];
                if (!any || v > best) { best = v; any = true; }
            }
            sum += (t == 1 ? 0.9 : 0.1) * (double)best;
        }
    }
    out[i] = (float)(sum / ne);
}

// G2048_LEV bit 1024 (with 512 and 256), architecture agent 2026-11-24: one sync in the depth-2 block instead of three. The host
// sizes the buffers from a bound (8 per empty cell of each depth-2 node), nsum puts the children count and then the unique count
// into st[0] and st[1] on the card, the dd_*2 kernels read the count from st[0], and dd_put2 adds the empty cells into st[2]; the
// host downloads st once.
extern "C" __global__ void nsum(const u32 *__restrict__ tot, int nb, unsigned long long *out) {
    __shared__ unsigned long long s[1024]; int t = threadIdx.x;
    s[t] = t < nb ? (unsigned long long)tot[t] : 0ULL; __syncthreads();
    for (int o = 512; o > 0; o >>= 1) { if (t < o) s[t] += s[t + o]; __syncthreads(); }
    if (t == 0) *out = s[0];
}
extern "C" __global__ void dd_ins2(const u64 *__restrict__ chb, const unsigned long long *st, unsigned long long *keys, u32 mask, u32 *hs) {
    int o = blockIdx.x * blockDim.x + threadIdx.x; int nc = (int)st[0];
    if (o >= nc) return;
    u64 x = chb[o]; u32 h = hslot(x, mask);
    while (true) { unsigned long long old = atomicCAS(&keys[h], 0ULL, (unsigned long long)x); if (old == 0ULL || old == x) break; h = (h + 1) & mask; }
    hs[o] = h;
}
extern "C" __global__ void dd_own2(const unsigned long long *st, const u32 *__restrict__ hs, u32 *own) {
    int o = blockIdx.x * blockDim.x + threadIdx.x; int nc = (int)st[0];
    if (o >= nc) return;
    atomicMax(&own[hs[o]], (u32)(nc - o));
}
extern "C" __global__ void dd_rep2(const u64 *__restrict__ chf, const unsigned long long *st, const u32 *__restrict__ hs, const u32 *__restrict__ own, u32 *rep, u32 *flag) {
    int o = blockIdx.x * blockDim.x + threadIdx.x; int nc = (int)st[0];
    if (o >= nc) return;
    u32 w = (u32)nc - own[hs[o]]; u32 r = chf[w] == chf[o] ? w : (u32)o;
    rep[o] = r; flag[o] = r == (u32)o;
}
extern "C" __global__ void dd_put2(const u64 *__restrict__ chb, const u64 *__restrict__ chf, const unsigned long long *st, const u32 *__restrict__ rep, const u32 *__restrict__ idx,
                                   u64 *outb, u64 *outf, u32 *map, unsigned long long *ce) {
    int o = blockIdx.x * blockDim.x + threadIdx.x; int nc = (int)st[0];
    if (o >= nc || rep[o] != (u32)o) return;
    u32 q = idx[o]; u64 x = chb[o]; outb[q] = x; outf[q] = chf[o]; map[o] = q;
    unsigned long long e = 0; for (int c = 0; c < 16; c++) e += ((x >> (4 * c)) & 0xF) == 0;
    atomicAdd(ce, e);
}
extern "C" __global__ void dd_map2(const unsigned long long *st, const u32 *__restrict__ rep, u32 *map) {
    int o = blockIdx.x * blockDim.x + threadIdx.x; int nc = (int)st[0];
    if (o >= nc) return;
    u32 r = rep[o]; if (r != (u32)o) map[o] = map[r];
}
