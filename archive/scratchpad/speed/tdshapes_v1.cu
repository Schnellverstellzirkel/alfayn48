// tdshapes.cu: afterstate TD(0) with temporal coherence for the tables of src/bin/tdlines.rs (any shapes of 4 to 6 cells,
// stages by largest tile and by tile sum, larger shapes per stage), one game per thread, shared weights (speed agent,
// 2026-11-18; host: src/bin/gputd.rs). The learning rule is the trainer's: after the move to afterstate x (the best of
// reward + value), the afterstate before it learns toward reward + value(x); every entry it reads moves by
// beta * (|E| / A, or 1 while A = 0) * delta / (entries read), then E += delta, A += |delta|. A dead board: toward 0.
#include "board.cuh"
typedef unsigned char u8;
#define NOCAN 0xFFFFFFFFu
struct Feat { u32 off; u32 can; u8 c[6]; u8 n; u8 pad; };   // where its table starts in the weights; where its table of shared entries starts in CAN (NOCAN: none); its cells; their count
struct Game { u64 b, prev, rng; u32 live, pad; };
struct Par { int ngames, steps, nse, nss, freeze, npool, pad0, pad1; float beta; int se[8]; u32 ss[8]; };
__device__ __forceinline__ int stage_of(u64 b, const Par &p) {
    u32 mx = 0; u32 sum = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) { u32 e = (u32)(b >> (4 * i)) & 15; mx = e > mx ? e : mx; sum += (1u << e) & ~1u; }
    int st = 0;
    for (int k = 0; k < p.nse; k++) st += (int)mx >= p.se[k];
    for (int k = 0; k < p.nss; k++) st += sum >= p.ss[k];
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
// stat: 0 games ended, 1 moves, 2 learning steps, 8 + stage: learning steps of the stage
#define MAXF 192
extern "C" __global__ void td_a(Game *G, const float *W, const Feat *FT, const u32 *FS, const u32 *CAN, const Par *PP,
                                const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr, const u64 *pool, unsigned long long *stat,
                                u32 *IDX, float *DL, u32 *CNT) {
    const Par p = *PP; int gi = blockIdx.x * blockDim.x + threadIdx.x; if (gi >= p.ngames) return;
    Game g = G[gi]; g.pad = 0;
    if (!g.live) { u64 r = rng_next(g.rng);
        if (p.npool > 0) g.b = pool[(u32)(((r >> 32) * (u64)p.npool) >> 32)]; else { g.b = spawn_tile(0, g.rng); g.b = spawn_tile(g.b, g.rng); }
        g.prev = 0; g.live = 1; }
    float best = -1e30f; u64 bx = 0;
    for (int d = 0; d < 4; d++) { u32 sc = 0; u64 x = move_s(g.b, d, sc, tl, tr, sl, sr); if (x == g.b) continue;
        float v = (float)sc + value(x, W, FT, FS, CAN, p); if (v > best) { best = v; bx = x; } }
    if (g.prev) { int st = stage_of(g.prev, p);
        if (st >= p.freeze) { u32 n = FS[st + 1] - FS[st]; u32 *ix = IDX + (size_t)gi * MAXF; float v = 0.f;
            for (u32 k = 0; k < n; k++) { u32 i = entry(FT[FS[st] + k], g.prev, CAN); ix[k] = i; v += W[i]; atomicAdd(&CNT[i], 1u); }
            DL[gi] = (bx ? best : 0.f) - v; g.pad = n;
            atomicAdd(&stat[2], 1ull); atomicAdd(&stat[8 + st], 1ull); } }
    if (!bx) { g.live = 0; atomicAdd(&stat[0], 1ull); }   // no legal move: the game is over
    else { g.prev = bx; g.b = spawn_tile(bx, g.rng); atomicAdd(&stat[1], 1ull); }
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
