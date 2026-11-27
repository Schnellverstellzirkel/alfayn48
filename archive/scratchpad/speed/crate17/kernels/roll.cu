// roll.cu: appended to td.cu by src/bin/rollplay.rs. One rollout per thread.
// The 1-ply greedy player (reward + V of the afterstate, the first best of the four moves, as td_run) plays from
// boards[id] until a 32768 is made (state 1) or no move is left (state 2). A launch plays at most `steps` moves and
// adds the number of unfinished rollouts to `left`.
extern "C" __global__ void roll_run(u64 *boards, u64 *rngs, unsigned char *state, const WT *W, int steps,
                                    const u16 *tl, const u16 *tr, const u32 *sl, const u32 *sr, int n,
                                    unsigned int *left, unsigned long long *moves) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= n || state[id]) return;
    u64 b = boards[id], rs = rngs[id]; int st = 0; u32 mv = 0;
    for (int s = 0; s < steps; s++) {
        float bv = 0.f; u64 ba = 0;
        #pragma unroll
        for (int d = 0; d < 4; d++) {
            u32 r = 0; u64 a = move_s(b, d, r, tl, tr, sl, sr);
            if (a == b) continue;
            float v = (float)r + value(W, a);
            if (!ba || v > bv) { bv = v; ba = a; }
        }
        if (!ba) { st = 2; break; }
        mv++;
        if (ba & (ba >> 1) & (ba >> 2) & (ba >> 3) & 0x1111111111111111ULL) { st = 1; break; }
        b = spawn_tile(ba, rs);
    }
    boards[id] = b; rngs[id] = rs; state[id] = (unsigned char)st;
    if (!st) atomicAdd(left, 1u);
    atomicAdd(moves, (unsigned long long)mv);
}
