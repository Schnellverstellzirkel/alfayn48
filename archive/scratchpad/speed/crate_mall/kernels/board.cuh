// 2048 board helpers for CUDA (same layout as src/board.rs: 16 nibbles, exponent per cell).
typedef unsigned long long u64;
typedef unsigned int u32;
typedef unsigned short u16;

__device__ __forceinline__ u64 transpose(u64 x) {
    u64 a1 = x & 0xF0F00F0FF0F00F0FULL, a2 = x & 0x0000F0F00000F0F0ULL, a3 = x & 0x0F0F00000F0F0000ULL;
    u64 a = a1 | (a2 << 12) | (a3 >> 12);
    u64 b1 = a & 0xFF00FF0000FF00FFULL, b2 = a & 0x00FF00FF00000000ULL, b3 = a & 0x00000000FF00FF00ULL;
    return b1 | (b2 >> 24) | (b3 << 24);
}

// slide one 16-bit row left with plain ALU work (no table): returns the new row, adds the merge score
__device__ __forceinline__ u32 slide_left_alu(u32 row, u32 &score) {
    u32 out = 0, n = 0, pending = 0;
    #pragma unroll
    for (int i = 0; i < 4; i++) {
        u32 c = (row >> (4 * i)) & 0xF;
        if (c == 0) continue;
        if (pending != 0 && pending == c && c != 15) {
            out |= (c + 1) << (4 * n); n++; score += 1u << (c + 1); pending = 0;
        } else {
            if (pending) { out |= pending << (4 * n); n++; }
            pending = c;
        }
    }
    if (pending) out |= pending << (4 * n);
    return out;
}
__device__ __forceinline__ u32 rev_row(u32 r) {
    return ((r >> 12) & 0xF) | ((r >> 4) & 0xF0) | ((r << 4) & 0xF00) | ((r << 12) & 0xF000);
}

// move: dir 0 left, 1 right, 2 up, 3 down. Table version reads 16-bit row results from global memory (L1/L2 cached).
__device__ __forceinline__ u64 move_board(u64 b, int dir, u32 &score, const u16 *__restrict__ tl, const u16 *__restrict__ tr) {
    u64 t = (dir >= 2) ? transpose(b) : b;
    u64 r = 0;
    #pragma unroll
    for (int i = 0; i < 4; i++) {
        u32 row = (u32)(t >> (16 * i)) & 0xFFFF;
        u32 nr;
#ifdef USE_TABLE
        if (dir & 1) { nr = tr[row]; } else { nr = tl[row]; }
        // score from the result is not in the table here; computed separately when needed
#else
        if (dir & 1) nr = rev_row(slide_left_alu(rev_row(row), score));
        else nr = slide_left_alu(row, score);
#endif
        r |= (u64)nr << (16 * i);
    }
    return (dir >= 2) ? transpose(r) : r;
}

__device__ __forceinline__ u64 rng_next(u64 &s) {
    s += 0xa0761d6478bd642fULL;
    u64 hi = __umul64hi(s, s ^ 0xe7037ed1a0b428dbULL);
    u64 lo = s * (s ^ 0xe7037ed1a0b428dbULL);
    return hi ^ lo;
}

__device__ __forceinline__ u64 spawn_tile(u64 b, u64 &rs) {
    u64 x = b;
    x |= (x >> 2) & 0x3333333333333333ULL;
    x |= x >> 1;
    u64 e = ~x & 0x1111111111111111ULL;
    u32 n = __popcll(e);
    if (n == 0) return b;
    u64 r = rng_next(rs);
    u32 k = (u32)(((r >> 32) * n) >> 32);
    // k-th set bit: fns finds the position of the k-th set bit (0-based offset k+1)
    u32 lo = (u32)e, hi = (u32)(e >> 32);
    u32 nlo = __popc(lo);
    u32 pos = (k < nlo) ? __fns(lo, 0, k + 1) : 32 + __fns(hi, 0, k - nlo + 1);
    u64 tile = ((r & 0xFFFF) < 6554) ? 2ULL : 1ULL;
    return b | (tile << pos);
}
