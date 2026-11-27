// cardtree.cu (architecture agent, 2026-11-23, idea 1 step 4): the walk of src/cardtree.rs on the card, G2048_CARDTREE=2.
// One table holds every node of a request, keyed by (afterstate, meta, freeze word): meta = pkey | depth << 32, and a depth-1
// node is (afterstate, 1 | 1 << 32, freeze word), as Tree's l1 map. A slot is claimed with atomicCAS on its state word (0 empty,
// 1 being written, 2 ready); the claimer takes the next id of its list and writes the node there. A node's id is its place in
// its list: the main list (depth 2 and more, levels in contiguous ranges) or the depth-1 list (CT_L1 set). The value of a node
// does not depend on which of its parents claimed it (the key holds what its subtree reads, as in src/cardtree.rs), so the
// order of the claims changes nothing but the ids. The up pass finds each child again by its key (no child lists are kept).
#define CT_L1 0x80000000u
#define CT_META1 (1ull | (1ull << 32))
__device__ __forceinline__ u32 ct_ne(u64 a) { u32 n = 0; for (int c = 0; c < 16; c++) n += ((a >> (4 * c)) & 0xF) == 0; return n; }
__device__ __forceinline__ u32 ct_cut(u32 depth, float prob, float cp) { return (depth > 1 && cp > 0.f && prob < cp) ? 1u : depth; }
__device__ __forceinline__ u32 ct_pkey(u64 a, u32 depth, float prob, float cp) {
    if (depth < 3 || !(cp > 0.f)) return depth;
    if (depth == 3) { float ne = (float)ct_ne(a); return 3u | ((u32)(prob * 0.9f / ne < cp) << 8) | ((u32)(prob * 0.1f / ne < cp) << 9); }
    if (depth >= 8 || !(prob <= 1.f)) return 0xFFFFFFFFu;
    return __float_as_uint(prob) | ((depth - 4) << 30);
}
__device__ __forceinline__ u64 ct_meta(u64 a, u32 c, float prob, float cp) { return c == 1 ? CT_META1 : ((u64)ct_pkey(a, c, prob, cp) | ((u64)c << 32)); }
__device__ __forceinline__ u32 ct_slot(u64 a, u64 meta, u64 fw, u32 mask) {
    return (u32)(((a ^ (meta * 0xD6E8FEB86659FD93ULL) ^ (fw * 0xA24BAED4963EE407ULL)) * 0x9E3779B97F4A7C15ULL) >> 32) & mask;
}
struct CtTab { u32 *st; u64 *k0; u64 *k1; u64 *k2; u32 *ix; u32 mask; };
struct CtList { u64 *a; u64 *fw; float *p; float *cp; u64 *l1a; u64 *l1fw; u32 *cnt; u32 *err; u32 *lv; u32 lvcap; };
// cnt words: [0] main nodes, [1] depth-1 nodes, [2] error, [3] empty cells of the depth-1 nodes, [4 + d] empty cells of the main nodes of
// depth d, [12 + d] main nodes of depth d (their ids in lv[d * lvcap ..]); so a level needs one read of the counts and no scan total
__device__ u32 ct_insert(const CtTab &T, const CtList &L, u64 a, u64 meta, u64 fw, float prob, float cp) {
    if ((u32)meta == 0xFFFFFFFFu) { atomicOr(L.err, 1u); }
    u32 h = ct_slot(a, meta, fw, T.mask);
    for (u32 probe = 0; ; probe++) {
        if (probe > T.mask) { atomicOr(L.err, 2u); return 0; }
        u32 s = atomicCAS(&T.st[h], 0u, 1u);
        if (s == 0u) {
            T.k0[h] = a; T.k1[h] = meta; T.k2[h] = fw;
            bool one = meta == CT_META1; u32 id = atomicAdd(&L.cnt[one ? 1 : 0], 1u), tag;
            u32 ne = ct_ne(a);
            if (one) { L.l1a[id] = a; L.l1fw[id] = fw; tag = id | CT_L1; atomicAdd(&L.cnt[3], ne); }
            else { L.a[id] = a; L.fw[id] = fw; L.p[id] = prob; L.cp[id] = cp; tag = id; u32 d = (u32)(meta >> 32);
                atomicAdd(&L.cnt[4 + d], ne); u32 k = atomicAdd(&L.cnt[12 + d], 1u); L.lv[(size_t)d * L.lvcap + k] = id; }
            T.ix[h] = tag; __threadfence(); atomicExch(&T.st[h], 2u); return tag;
        }
        while (((volatile u32 *)T.st)[h] != 2u) {}
        __threadfence();
        if (((volatile u64 *)T.k0)[h] == a && ((volatile u64 *)T.k1)[h] == meta && ((volatile u64 *)T.k2)[h] == fw) return ((volatile u32 *)T.ix)[h];
        h = (h + 1) & T.mask;
    }
}
__device__ __forceinline__ u32 ct_find(const u32 *__restrict__ st, const u64 *__restrict__ k0, const u64 *__restrict__ k1, const u64 *__restrict__ k2,
                                       const u32 *__restrict__ ix, u32 mask, u64 a, u64 meta, u64 fw, u32 *err) {
    u32 h = ct_slot(a, meta, fw, mask);
    for (u32 probe = 0; probe <= mask; probe++) {
        if (st[h] == 0u) break;
        if (k0[h] == a && k1[h] == meta && k2[h] == fw) return ix[h];
        h = (h + 1) & mask;
    }
    atomicOr(err, 4u); return 0;
}
// the moves of board s (after the new tile) that node freeze word fw keeps, as GS::fz_ok
__device__ __forceinline__ u32 ct_moves(u64 s, u64 fw, u64 *xs, u32 *rs) {
    u64 fz = 0; u32 fzr = (u32)(fw >> 32);
    if (fw) for (int q = 0; q < 16; q++) if ((fw >> q) & 1) fz |= 0xFULL << (4 * q);
    u32 legal = 0, ok = 0;
    for (int d = 0; d < 4; d++) {
        u32 r = 0; u64 x = move_board(s, d, r, nullptr, nullptr); xs[d] = x; rs[d] = r;
        if (x == s) continue;
        legal |= 1u << d; if (fz == 0 || ((x ^ s) & fz) == 0 || r >= fzr) ok |= 1u << d;
    }
    return ok ? ok : legal;
}
#define CT_TAB_ARGS u32 *st, u64 *k0, u64 *k1, u64 *k2, u32 *ix, u32 mask
#define CT_LIST_ARGS u64 *la, u64 *lfw, float *lp, float *lcp, u64 *l1a, u64 *l1fw, u32 *cnt, u32 *err, u32 *lv, u32 lvcap
#define CT_MAKE CtTab T = {st, k0, k1, k2, ix, mask}; CtList L = {la, lfw, lp, lcp, l1a, l1fw, cnt, err, lv, lvcap};
// the roots whose cut depth is dsel (quads as src/cardtree.rs quad); rid[i] = the root's id
extern "C" __global__ void ct_roots(const u64 *__restrict__ q, int n, u32 dsel, u32 *rid, CT_TAB_ARGS, CT_LIST_ARGS) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    CT_MAKE
    u64 a = q[4 * i], w1 = q[4 * i + 1], fw = q[4 * i + 2]; float prob = __uint_as_float((u32)(w1 >> 32)), cp = __uint_as_float((u32)q[4 * i + 3]);
    u32 d = ct_cut((u32)(w1 & 0xFF), prob, cp);
    if (dsel != 0 && d != dsel) return;
    rid[i] = ct_insert(T, L, a, ct_meta(a, d, prob, cp), fw, prob, cp);
}
// the empty cells of the main-list nodes start .. start + n (into cnt2, padded and zeroed), then ch_scan_a / ch_scan_b, then ct_elist
extern "C" __global__ void ct_ecnt(const u64 *__restrict__ la, const u32 *__restrict__ lvd, u32 start, int n, u32 *cnt2) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    cnt2[i] = ct_ne(la[lvd ? lvd[i] : start + i]);
}
extern "C" __global__ void ct_elist(const u64 *__restrict__ la, const u32 *__restrict__ lvd, u32 start, int n, const u32 *__restrict__ off, u32 *el) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = la[lvd ? lvd[i] : start + i]; u32 o = off[i];
    for (int c = 0; c < 16; c++) if (!((a >> (4 * c)) & 0xF)) el[o++] = ((u32)i << 4) | (u32)c;
}
// the down pass of level d: one thread per (node, empty cell, tile); the children go into the table (depth d - 1 or, cut, 1)
extern "C" __global__ void ct_expand(const u32 *__restrict__ lvd, const u32 *__restrict__ el, int ne2, u32 d, CT_TAB_ARGS, CT_LIST_ARGS) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= ne2) return;
    CT_MAKE
    u32 e = el[i >> 1]; u32 node = lvd[e >> 4]; int c = (int)(e & 15), t = (i & 1) + 1;
    u64 a = la[node], fw = lfw[node]; float prob = lp[node], cp = lcp[node];
    float pq = prob * (t == 1 ? 0.9f : 0.1f) / (float)ct_ne(a);
    u64 s = a | ((u64)t << (4 * c));
    u64 xs[4]; u32 rs[4]; u32 ok = ct_moves(s, fw, xs, rs);
    u32 c2 = ct_cut(d - 1, pq, cp);
    for (int q = 0; q < 4; q++) { if (!((ok >> q) & 1)) continue; ct_insert(T, L, xs[q], ct_meta(xs[q], c2, pq, cp), fw, pq, cp); }
}
// the up pass of level d: the value of each main-list node start .. start + n, as tree_up
extern "C" __global__ void ct_combine(const u32 *__restrict__ lvd, int n, u32 d, const u32 *__restrict__ st, const u64 *__restrict__ k0, const u64 *__restrict__ k1,
                                      const u64 *__restrict__ k2, const u32 *__restrict__ ix, u32 mask, const u64 *__restrict__ la, const u64 *__restrict__ lfw,
                                      const float *__restrict__ lp, const float *__restrict__ lcp, float *val, const float *__restrict__ v1, u32 *err) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u32 j = lvd[i];
    u64 a = la[j], fw = lfw[j]; float prob = lp[j], cp = lcp[j];
    u32 ne = ct_ne(a); double sum = 0.0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            u64 s = a | ((u64)t << (4 * c));
            float pq = prob * (t == 1 ? 0.9f : 0.1f) / (float)ne;
            u32 c2 = ct_cut(d - 1, pq, cp);
            u64 xs[4]; u32 rs[4]; u32 ok = ct_moves(s, fw, xs, rs);
            float best = 0.f; bool any = false;
            double msum = 0.0; int mcnt = 0; (void)msum; (void)mcnt;   // G2048_MAXLAM
            for (int q = 0; q < 4; q++) {
                if (!((ok >> q) & 1)) continue;
                u32 id = ct_find(st, k0, k1, k2, ix, mask, xs[q], ct_meta(xs[q], c2, pq, cp), fw, err);
                float cv = (id & CT_L1) ? v1[id & ~CT_L1] : val[id];
                float v = (float)rs[q] + cv;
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
    val[j] = (float)(sum / ne);
}
extern "C" __global__ void ct_answer(const u32 *__restrict__ rid, int n, const float *__restrict__ val, const float *__restrict__ v1, float *out) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u32 id = rid[i]; out[i] = (id & CT_L1) ? v1[id & ~CT_L1] : val[id];
}
// a larger table: every ready slot of the old one into the new one, the same ids
extern "C" __global__ void ct_rehash(const u32 *__restrict__ ost, const u64 *__restrict__ ok0, const u64 *__restrict__ ok1, const u64 *__restrict__ ok2,
                                     const u32 *__restrict__ oix, u32 osize, u32 *st, u64 *k0, u64 *k1, u64 *k2, u32 *ix, u32 mask) {
    u32 i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= osize || ost[i] != 2u) return;
    u64 a = ok0[i], m = ok1[i], fw = ok2[i]; u32 h = ct_slot(a, m, fw, mask);
    while (atomicCAS(&st[h], 0u, 2u) != 0u) h = (h + 1) & mask;
    k0[h] = a; k1[h] = m; k2[h] = fw; ix[h] = oix[i];
}
extern "C" __global__ void ct_copy32(const u32 *__restrict__ src, u32 *dst, u32 n) { u32 i = blockIdx.x * blockDim.x + threadIdx.x; if (i < n) dst[i] = src[i]; }
