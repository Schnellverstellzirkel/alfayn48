// Sketch only (not compiled, not part of the project). Two versions of the full-width target for kernels/td.cu.
//
// Version 1, the test: 3 lines. b1() exists at td.cu:278 (guard at td.cu:275 gets `|| defined(FULLW)`).
// At td.cu:611-616 the sampled error `best - PV(g)` becomes the exact expectation over the spawns of g.prev:
//
//     if (TDON && g.prev) {
// #ifdef FULLW
//         float dl = b1(WA, g.prev, tl, tr, sl, sr) - PV(g);     // target = sum_spawns P(spawn) max_d (r + V)
// #else
//         float dl = best - PV(g);
// #endif
//         update(WA, g.prev, alpha * dl, alpha2_mult, (u32)(g.rng >> 16));
//     }
// The game-over branch (td.cu:576-582) stays: a dead board is one spawn of g.prev, and b1 already counts it as 0.
// With ENDWIN, b1 reads table 1 for afterstates with a 32768 through stage_of, as the sampled target does.
//
// Version 2, the merged loop: one pass per position, each distinct afterstate read once.
// State per game: `a` = the afterstate the game stands on (today's g.prev). No g.b between steps.
struct Sib { u64 a2; float v; };                 // r + V of one distinct afterstate
__device__ float step_fullwidth(WT *W, u64 a, u64 &rng, u64 &next_a, u32 &next_r, /* row tables */
                                const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr) {
    // 1. draw the spawn the game will get, before the loop (same law as spawn_tile)
    u64 e = empty_mask(a); int ne = __popcll(e);
    u64 rr = rng_next(rng); int pick = (int)(((rr >> 32) * ne) >> 32); int ptile = ((rr & 0xFFFF) < 6554) ? 2 : 1;
    Sib seen[8]; int ns = 0;                      // small cache of this cell's afterstates, reset per line (see note)
    float sum = 0.f; int ci = 0; next_a = 0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        for (int tile = 1; tile <= 2; tile++) {
            u64 b = a | ((u64)tile << (4 * c));
            float best = 0.f; int any = 0; u64 ba = 0; u32 br = 0;
            for (int d = 0; d < 4; d++) {
                u32 r = 0; u64 a2 = move_s(b, d, r, tl, tr, sl, sr);
                if (a2 == b) continue;
                float v; int hit = -1;
                for (int k = 0; k < ns; k++) if (seen[k].a2 == a2) hit = k;   // two spawns in one line give the same afterstate
                if (hit >= 0) v = seen[hit].v;
                else { v = (float)r + value(W, a2); if (ns < 8) { seen[ns].a2 = a2; seen[ns].v = v; ns++; } }
                // (r is the same for equal a2 from the same `a`: the tile sum and the merges are the same)
                if (!any || v > best) { best = v; any = 1; ba = a2; br = r; }
            }
            sum += (tile == 1 ? 0.9f : 0.1f) * best;
            if (ci == pick && tile == ptile) { next_a = ba; next_r = br; }   // the move of the real game: free
        }
        ci++;
    }
    return sum / (float)ne;                       // B1(a). next_a == 0: the game is over
}
// caller, per step:  T = step_fullwidth(...);  dl = T - value(W, a);  update(W, a, alpha * dl, ...);  a = next_a;
// Measured on 600 real late boards (fullwidth_stats.py): 7.5 spawn boards, 25.5 legal (spawn, move) pairs,
// 15.0 distinct afterstates, 511 distinct 32-byte sectors against 184 for the 4 afterstates of today.
// Note on `seen`: with 8 slots and a linear scan the compare costs 8 x 25 u64 compares per position, far below one
// value(). A cache keyed by (direction, line) is exact too and needs no scan: equal afterstates always come from
// spawns in the same line moved along that line.
