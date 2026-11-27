// Random-lookup throughput of the GPU, without the game: every thread does `iters` rounds of K lookups in a table of
// floats. It gives the ceiling the trainer's kernel can be compared with (journal 2026-11-11).
// MODE 0: K loads one after another through L2 only (__ldcg, the trainer's way).
// MODE 1: K prefetches to L1, then K loads that may use L1.
// MODE 2: K prefetches to L2, then K loads through L2 only.
// MODE 3: K loads that may use L1, no prefetch.
// MODE 4: K read-modify-writes one after another (the trainer's update).
// MODE 5: K loads through L2 only, then K stores of the loaded value plus d (an update that reuses loaded weights).
// GROUP > 1: the lookups come in groups of GROUP. The first of a group is random and the next ones sit GSTRIDE floats
// after each other (1: same 32-byte sector, 8: next sector, 32: next 128-byte line). It shows the unit of a cache miss.
// HOT > 0: one lookup in 2^HOTSH goes to a random row, the others go to the first 2^HOT rows (a skewed table).
typedef unsigned long long u64; typedef unsigned int u32;
#ifndef K
#define K 16
#endif
#ifndef MODE
#define MODE 0
#endif
#ifndef HOT
#define HOT 0
#endif
#ifndef HOTSH
#define HOTSH 2
#endif
#ifndef GROUP
#define GROUP 1
#endif
#ifndef GSTRIDE
#define GSTRIDE 1
#endif
__device__ __forceinline__ float ld(const float *p) {
#if MODE == 0 || MODE == 2 || MODE == 5
    return __ldcg(p);
#else
    return *p;
#endif
}
extern "C" __global__ void gather(float *W, u64 mask, float *out, int iters) {
    u32 tid = blockIdx.x * blockDim.x + threadIdx.x;
    u64 x = (u64)(tid + 1) * 0x9E3779B97F4A7C15ull;
    float acc = 0;
    for (int it = 0; it < iters; it++) {
        u64 a[K];
        #pragma unroll
        for (int k = 0; k < K; k++) {
            x ^= x << 13; x ^= x >> 7; x ^= x << 17;
            u64 r = x * 0x2545F4914F6CDD1Dull;
            a[k] = (r >> 20) & mask;
#if HOT > 0
            if ((r >> 8) & ((1u << HOTSH) - 1)) a[k] &= (1ull << HOT) - 1;
#endif
#if GROUP > 1
            if (k % GROUP) a[k] = (a[k - k % GROUP] + (u64)GSTRIDE * (k % GROUP)) & mask;
#endif
        }
#if MODE == 1
        #pragma unroll
        for (int k = 0; k < K; k++) asm volatile("prefetch.global.L1 [%0];" :: "l"(W + a[k]));
#elif MODE == 2
        #pragma unroll
        for (int k = 0; k < K; k++) asm volatile("prefetch.global.L2 [%0];" :: "l"(W + a[k]));
#endif
#if MODE == 4
        #pragma unroll
        for (int k = 0; k < K; k++) W[a[k]] += 1e-12f;
#elif MODE == 5
        float w[K];
        #pragma unroll
        for (int k = 0; k < K; k++) { w[k] = ld(W + a[k]); acc += w[k]; }
        #pragma unroll
        for (int k = 0; k < K; k++) W[a[k]] = w[k] + 1e-12f;
#else
        #pragma unroll
        for (int k = 0; k < K; k++) acc += ld(W + a[k]);
#endif
    }
    out[tid] = acc;
}
