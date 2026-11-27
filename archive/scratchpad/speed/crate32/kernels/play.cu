#include "board.cuh"
// one game per thread, random legal moves; counts moves
extern "C" __global__ void random_play(u64 *boards, u64 *rngs, unsigned long long *moves_out, int steps,
                                        const u16 *tl, const u16 *tr, int n) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= n) return;
    u64 b = boards[id], rs = rngs[id];
    u32 moves = 0;
    for (int s = 0; s < steps; s++) {
        u64 cand[4]; int k = 0; u32 sc = 0;
        #pragma unroll
        for (int d = 0; d < 4; d++) { u64 nb = move_board(b, d, sc, tl, tr); cand[d] = nb; k += (nb != b); }
        if (k == 0) { b = spawn_tile(spawn_tile(0, rs), rs); continue; }
        u32 pick = (u32)(((rng_next(rs) >> 32) * k) >> 32);
        u64 nb = b;
        #pragma unroll
        for (int d = 0; d < 4; d++) { if (cand[d] != b) { if (pick == 0) nb = cand[d]; pick--; } }
        b = spawn_tile(nb, rs);
        moves++;
    }
    boards[id] = b; rngs[id] = rs;
    atomicAdd(moves_out, (unsigned long long)moves);
}
