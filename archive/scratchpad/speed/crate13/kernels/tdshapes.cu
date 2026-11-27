// tdshapes.cu: afterstate TD(0) with temporal coherence for the tables of src/bin/tdlines.rs (any shapes of 4 to 6 cells,
// stages by largest tile and by tile sum, larger shapes per stage), one game per thread, shared weights (speed agent,
// 2026-11-18; host: src/bin/gputd.rs). The learning rule is the trainer's: after the move to afterstate x (the best of
// reward + value), the afterstate before it learns toward reward + value(x); every entry it reads moves by
// beta * (|E| / A, or 1 while A = 0) * delta / (entries read), then E += delta, A += |delta|. A dead board: toward 0.
#include "board.cuh"
typedef unsigned char u8;
#define NOCAN 0xFFFFFFFFu
struct Feat { u32 off; u32 can; u8 c[6]; u8 n; u8 pad; };   // where its table starts in the weights; where its table of shared entries starts in CAN (NOCAN: none); its cells; their count
struct Game { u64 b, prev, rng; u32 live, pad, top, pad2; };   // top: the largest tile this game has had (for the pools of its own boards)
struct Par { int ngames, steps, nse, nss, freeze, cap, endat, selffeed; float beta; int se[8]; u32 ss[64]; float restart; float pw[5]; int ahead; int bands; int tight_e, tight_n; unsigned char tmap[64]; };
#define PCAP 65536   // places per class of start boards on the device
__device__ __forceinline__ u32 maxexp(u64 b) { u32 mx = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) { u32 e = (u32)(b >> (4 * i)) & 15; mx = e > mx ? e : mx; }
    return mx; }
__device__ __forceinline__ int stage_of(u64 b, const Par &p) {
    u32 mx = 0; u32 sum = 0; int emp = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) { u32 e = (u32)(b >> (4 * i)) & 15; mx = e > mx ? e : mx; sum += (1u << e) & ~1u; emp += e == 0; }
    int st = 0;
    for (int k = 0; k < p.nse; k++) st += (int)mx >= p.se[k];
    for (int k = 0; k < p.nss; k++) st += sum >= p.ss[k];
    // the tight rule (tdlines --tight E:S1,..): a board with E or fewer empty cells reads the twin of its stage, when it has one
    if (p.tight_n > 0 && emp <= p.tight_e && p.tmap[st] != 255) st = p.tmap[st];
    return st;
}
__device__ __forceinline__ u32 entry(const Feat &f, u64 b, const u32 *CAN) {
    u32 i = 0;
    for (int j = 0; j < f.n; j++) i |= ((u32)(b >> (4 * f.c[j])) & 15) << (4 * j);
    return f.off + (f.can == NOCAN ? i : CAN[f.can + i]);
}
__device__ float value(u64 b, const float *W, const Feat *FT, const u32 *FS, const u32 *CAN, const Par &p) {
    int st = stage_of(b, p); float s = 0.f;
    for (u32 k = FS[st]; k < FS[st + 1]; k++) s += W[entry(FT[k], b, CAN)];
    return s;
}
__device__ __forceinline__ u64 move_s(u64 b, int dir, u32 &score, const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr) {
    u64 t = (dir >= 2) ? transpose(b) : b; u64 r = 0;
    #pragma unroll
    for (int i = 0; i < 4; i++) { u32 row = (u32)(t >> (16 * i)) & 0xFFFF; u32 nr;
        if (dir & 1) { nr = tr[row]; score += sr[row]; } else { nr = tl[row]; score += sl[row]; }
        r |= (u64)nr << (16 * i); }
    return (dir >= 2) ? transpose(r) : r;
}
// One step of every game takes three kernels, so that the updates of a step know how many games hit each entry:
//   td_a: every game makes its move with the weights as they are, computes the error of its previous afterstate,
//         writes down the entries of that afterstate (IDX) and counts itself on each of them (CNT);
//   td_b: every game applies its error to its entries with the step beta * min(r, 1 / m) * delta / n, where r is the
//         entry's own rate (|E| / A, or 1 while A = 0) and m the number of games that hit the entry in this step: m
//         updates in a row with a small rate r add up to m * r * delta / n, which is what m games in step give here; a
//         rate above 1 / m is capped, because m updates in a row would have seen each other and stopped at the target,
//         while m games in step would each make the full step (with 16,384 games in step and no cap the table is
//         destroyed in a second: measured);
//   td_c: every game clears its counts.
// stat: 0 games ended, 1 moves, 2 learning steps, 4 games ended by --endat, 5 games started from an empty board, 16 + stage: learning steps of the stage (up to 64 stages: 96 counters)
#define MAXF 320   // the entries a board can read (the host checks the layout against it)
extern "C" __global__ void td_a(Game *G, const float *W, const Feat *FT, const u32 *FS, const u32 *CAN, const Par *PP,
                                const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr, u64 *pool, unsigned long long *stat,
                                u32 *IDX, float *DL, u32 *CNT, u32 *PN) {
    const Par p = *PP; int gi = blockIdx.x * blockDim.x + threadIdx.x; if (gi >= p.ngames) return;
    Game g = G[gi]; g.pad = 0;
    if (!g.live) {   // a new game: with the chance `restart` from a board of the pools (a class drawn by the weights among the classes that hold boards), else from an empty board
        u64 r = rng_next(g.rng); bool from_pool = false;
        if (p.restart > 0.f && (float)(r >> 40) * (1.f / 16777216.f) < p.restart) { u32 nc[5]; float tot = 0.f;
            for (int c = 0; c < 5; c++) { u32 n = PN[c]; nc[c] = n < (u32)p.cap ? n : (u32)p.cap; if (nc[c] > 0) tot += p.pw[c]; }
            if (tot > 0.f) { float u = (float)((r >> 8) & 0xFFFFFF) * (1.f / 16777216.f) * tot; int pick = -1;
                for (int c = 0; c < 5; c++) { if (nc[c] == 0 || p.pw[c] <= 0.f) continue; pick = c; if (u < p.pw[c]) break; u -= p.pw[c]; }
                if (pick >= 0) { u64 r2 = rng_next(g.rng); g.b = pool[(size_t)pick * PCAP + (u32)(((r2 >> 32) * (u64)nc[pick]) >> 32)]; from_pool = true; } } }
        if (!from_pool) { g.b = spawn_tile(0, g.rng); g.b = spawn_tile(g.b, g.rng); atomicAdd(&stat[5], 1ull); }
        g.prev = 0; g.live = 1; g.top = maxexp(g.b); }
    // --endat E: an afterstate with a tile of 2^E is the end of the game: nothing more to come after it (value 0)
    float best = -1e30f; u64 bx = 0;
    for (int d = 0; d < 4; d++) { u32 sc = 0; u64 x = move_s(g.b, d, sc, tl, tr, sl, sr); if (x == g.b) continue;
        float v = (float)sc + ((p.endat > 0 && maxexp(x) >= (u32)p.endat) ? 0.f : value(x, W, FT, FS, CAN, p)); if (v > best) { best = v; bx = x; } }
    if (g.prev) { int st = stage_of(g.prev, p);
        if (st >= p.freeze) { u32 n = FS[st + 1] - FS[st]; u32 *ix = IDX + (size_t)gi * MAXF; float v = 0.f;
            for (u32 k = 0; k < n; k++) { u32 i = entry(FT[FS[st] + k], g.prev, CAN); ix[k] = i; v += W[i]; atomicAdd(&CNT[i], 1u); }
            DL[gi] = (bx ? best : 0.f) - v; g.pad = n;
            atomicAdd(&stat[2], 1ull); atomicAdd(&stat[16 + st], 1ull); } }
    if (!bx) { g.live = 0; atomicAdd(&stat[0], 1ull); }   // no legal move: the game is over
    else if (p.endat > 0 && maxexp(bx) >= (u32)p.endat) { g.live = 0; atomicAdd(&stat[0], 1ull); atomicAdd(&stat[1], 1ull); atomicAdd(&stat[4], 1ull); }   // the tile of --endat is made: the game ends here
    else { g.prev = bx; g.b = spawn_tile(bx, g.rng); atomicAdd(&stat[1], 1ull);
        // the pools of the trainer's own boards: the board at the moment the game first holds a 1024, 2048, .. 16384 (as tdlines without --pool)
        if (p.selffeed) { u32 m = maxexp(g.b); if (m > g.top) { g.top = m; if (m >= 10 && m <= 14) { int c = m - 10; u32 n = atomicAdd(&PN[c], 1u);
            u32 slot = n < (u32)p.cap ? n : (u32)(rng_next(g.rng) % (u64)p.cap); pool[(size_t)c * PCAP + slot] = g.b; if (n >= 0x7FFFFFFFu) PN[c] = (u32)p.cap; } } } }
    G[gi] = g;
}
extern "C" __global__ void td_b(const Game *G, float *W, float *E, float *A, const Par *PP, const u32 *IDX, const float *DL, const u32 *CNT) {
    const Par p = *PP; int gi = blockIdx.x * blockDim.x + threadIdx.x; if (gi >= p.ngames) return;
    u32 n = G[gi].pad; if (!n) return; const u32 *ix = IDX + (size_t)gi * MAXF; float delta = DL[gi];
    for (u32 k = 0; k < n; k++) { u32 i = ix[k]; float e = E[i], a = A[i]; float rate = a == 0.f ? 1.f : fabsf(e) / a; float cap = 1.f / (float)CNT[i];
        atomicAdd(&W[i], p.beta * fminf(rate, cap) * delta / (float)n); atomicAdd(&E[i], delta); atomicAdd(&A[i], fabsf(delta)); }
}
extern "C" __global__ void td_c(const Game *G, const Par *PP, const u32 *IDX, u32 *CNT) {
    const Par p = *PP; int gi = blockIdx.x * blockDim.x + threadIdx.x; if (gi >= p.ngames) return;
    u32 n = G[gi].pad; const u32 *ix = IDX + (size_t)gi * MAXF; for (u32 k = 0; k < n; k++) CNT[ix[k]] = 0;
}

// The reading (gputd --eval, the --eval of tdlines): games played K = 1 or 2 new tiles ahead with the table, one game per
// thread of ev_b, and for every game 128 threads of ev_a, one per (move, empty cell, first new tile 2 or 4).
// The numbers are those of tdlines::look with the plain reading of the table (Net::v): the entries of a board added in
// the trainer's order (the larger shapes of the stage, then the 4-cell shapes), f32 throughout, no fused multiply-add
// (the host compiles with -fmad=false). So the games are the games of `tdlines --eval` without --evalsums.
struct EGame { u64 b, rng; u32 live, moves; };
// --evalsums: the value of a board as its six band sums (the numbers of tdlines --evalsums and of rails): per band the
// entries in the order of the layout, added from 0; then the bands in order, added from 0. Every game keeps the band sums
// it has read in a table of its own (CB bits; an entry is one 64-bit word: bit 63, the bits of the name that the slot
// does not say, the f32), so a sum is read from the weights once per game and place: the weights do not change during
// a reading. The 128 threads of a game share its table; an entry is read and written as one word.
#define CB 12
#define KB 41
__device__ float value_b(u64 b, const float *W, const Feat *FT, const u32 *FB, const u32 *CAN, const Par &p, u64 *C) {
    int st = stage_of(b, p); u64 tb = transpose(b); float s = 0.f;
    for (int k = 0; k < 6; k++) { u32 f0 = FB[st * 6 + k], f1 = FB[st * 6 + k + 1]; if (f0 == f1) continue;
        u64 cells = ((k < 3 ? b : tb) >> (16 * (k % 3))) & 0xFFFFFFFFull;
        u64 h = ((cells | ((u64)k << 32) | ((u64)st << 35)) * 0x9E3779B97F4A7C15ull) & ((1ull << KB) - 1);
        u32 slot = (u32)(h >> (KB - CB)); u64 want = (1ull << 63) | ((h & ((1ull << (KB - CB)) - 1)) << 32); u64 e = C[slot]; float t;
        if ((e ^ want) >> 32) { t = 0.f; for (u32 f = f0; f < f1; f++) t += W[entry(FT[f], b, CAN)]; C[slot] = want | (u64)__float_as_uint(t); }
        else t = __uint_as_float((u32)e);
        s += t; }
    return s;
}
// one new tile ahead of the afterstate z, the tile 2 only: the mean over the empty cells of the best reward + value after my reply
__device__ float look1(u64 z, const float *W, const Feat *FT, const u32 *FS, const u32 *CAN, const Par &p,
                       const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr, const Feat *FTB, const u32 *FB, u64 *C) {
    float sum = 0.f, tot = 0.f;
    for (int i = 0; i < 16; i++) { if ((z >> (4 * i)) & 15) continue; u64 y = z | (1ull << (4 * i)); tot += 1.f; float m = 0.f;
        for (int d = 0; d < 4; d++) { u32 sc = 0; u64 x = move_s(y, d, sc, tl, tr, sl, sr); if (x == y) continue;
            float q = (float)sc + (p.bands ? value_b(x, W, FTB, FB, CAN, p, C) : value(x, W, FT, FS, CAN, p)); if (q > m) m = q; }
        sum += m; }
    return tot > 0.f ? sum / tot : 0.f;
}
extern "C" __global__ void ev_a(const EGame *G, const float *W, const Feat *FT, const u32 *FS, const u32 *CAN, const Par *PP,
                                const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr, float *M, const Feat *FTB, const u32 *FB, u64 *CACHE) {
    const Par p = *PP; size_t id = (size_t)blockIdx.x * blockDim.x + threadIdx.x; int gi = (int)(id >> 7); if (gi >= p.ngames) return;
    const EGame g = G[gi]; if (!g.live) return; u64 *C = CACHE + ((size_t)gi << CB);
    int slot = (int)(id & 127), d = slot >> 5, i = (slot >> 1) & 15, t = slot & 1;
    u32 sc = 0; u64 x = move_s(g.b, d, sc, tl, tr, sl, sr); if (x == g.b || ((x >> (4 * i)) & 15)) return;
    u64 y = x | ((u64)(t + 1) << (4 * i)); float m = 0.f;
    for (int d2 = 0; d2 < 4; d2++) { u32 s2 = 0; u64 z = move_s(y, d2, s2, tl, tr, sl, sr); if (z == y) continue;
        float q = (float)s2 + (p.ahead >= 2 ? look1(z, W, FT, FS, CAN, p, tl, tr, sl, sr, FTB, FB, C) : (p.bands ? value_b(z, W, FTB, FB, CAN, p, C) : value(z, W, FT, FS, CAN, p))); if (q > m) m = q; }
    M[id] = m;
}
extern "C" __global__ void ev_b(EGame *G, const Par *PP, const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr, const float *M, u32 *LIVE) {
    const Par p = *PP; int gi = blockIdx.x * blockDim.x + threadIdx.x; if (gi >= p.ngames) return;
    EGame g = G[gi]; if (!g.live) return;
    bool has = false; float bq = 0.f; u64 bx = 0;
    for (int d = 0; d < 4; d++) { u32 sc = 0; u64 x = move_s(g.b, d, sc, tl, tr, sl, sr); if (x == g.b) continue;
        float sum = 0.f, tot = 0.f;
        for (int i = 0; i < 16; i++) { if ((x >> (4 * i)) & 15) continue;
            for (int t = 0; t < 2; t++) { float w = t ? 0.1f : 0.9f; tot += w; sum += w * M[((size_t)gi << 7) + (d << 5) + (i << 1) + t]; } }
        float q = (float)sc + (tot > 0.f ? sum / tot : 0.f);
        if (!has || q > bq) { has = true; bq = q; bx = x; } }
    if (!has) g.live = 0;
    else { g.moves++; g.b = spawn_tile(bx, g.rng); if (p.endat > 0 && maxexp(g.b) >= (u32)p.endat) g.live = 0; }
    if (g.live) atomicAdd(LIVE, 1u);
    G[gi] = g;
}
