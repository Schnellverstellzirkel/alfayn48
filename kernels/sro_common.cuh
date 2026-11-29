#ifndef SRO_COMMON_CUH
#define SRO_COMMON_CUH

// Shared M2-M6 NVRTC C++17 header for:
// - SplitMix64 mix64 (shifts 30, 27, 31)
// - D4 canonicalization & direction recovery
// - Pure-ALU i64 base_policy_d0(cb) (bit-identical to src/sro.rs)
// - 64-wide Banded-Ribbon SRO1 / SROB lookup (__ldg + __umul64hi + __popcll)
// - VHT2 4-probe lookup & Cole-Hopf log-survival decoding
//
// Self-contained: no <stdint.h> and no #include "board.cuh". Safe to include
// standalone or alongside board.cuh in any order, with or without -DUSE_TABLE.

typedef unsigned long long u64;
typedef unsigned int u32;
typedef unsigned short u16;
typedef unsigned char u8;
typedef long long i64;

static constexpr u32 SRO_MAGIC_SRO1 = 0x314F5253u;
static constexpr u32 SRO_MAGIC_SROB = 0x424F5253u;
static constexpr u32 SRO_MAGIC_VHT2 = 0x32544856u;

static constexpr u32 SRO_KIND_RUNG = 0u;
static constexpr u32 SRO_KIND_ZIPPER = 1u;
static constexpr u32 SRO_KIND_CARRY = 2u;
static constexpr u32 SRO_KIND_WAVEGUIDE = 3u;

static constexpr u64 SRO_START_SALT = 0x9E3779B97F4A7C15ULL;
static constexpr u64 SRO_COEF_SALT  = 0xBF58476D1CE4E5B9ULL;
static constexpr u64 SRO_TAG_SALT   = 0x94D049BB133111EBULL;

__device__ __forceinline__ u64 sro_mix64(u64 z) {
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
    z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
    return z ^ (z >> 31);
}

#ifndef ALFAYN_MIX64_DEFINED
#define ALFAYN_MIX64_DEFINED
__device__ __forceinline__ u64 mix64(u64 z) {
    return sro_mix64(z);
}
#endif

__device__ __forceinline__ u64 sro_transpose(u64 x) {
    u64 a1 = x & 0xF0F00F0FF0F00F0FULL;
    u64 a2 = x & 0x0000F0F00000F0F0ULL;
    u64 a3 = x & 0x0F0F00000F0F0000ULL;
    u64 a = a1 | (a2 << 12) | (a3 >> 12);
    u64 b1 = a & 0xFF00FF0000FF00FFULL;
    u64 b2 = a & 0x00FF00FF00000000ULL;
    u64 b3 = a & 0x00000000FF00FF00ULL;
    return b1 | (b2 >> 24) | (b3 << 24);
}

__device__ __forceinline__ u32 sro_rev_row(u32 r) {
    return ((r >> 12) & 0xFu) | ((r >> 4) & 0xF0u) | ((r << 4) & 0xF00u) | ((r << 12) & 0xF000u);
}

__device__ __forceinline__ u32 sro_slide_left_alu(u32 row, u32 &score) {
    u32 out = 0u, n = 0u, pending = 0u;
    #pragma unroll
    for (int i = 0; i < 4; i++) {
        u32 c = (row >> (4 * i)) & 0xFu;
        if (c == 0u) continue;
        if (pending != 0u && pending == c && c != 15u) {
            out |= (c + 1u) << (4u * n);
            n++;
            score += 1u << (c + 1u);
            pending = 0u;
        } else {
            if (pending != 0u) {
                out |= pending << (4u * n);
                n++;
            }
            pending = c;
        }
    }
    if (pending != 0u) {
        out |= pending << (4u * n);
    }
    return out;
}

__device__ __forceinline__ u64 sro_move_alu(u64 b, int dir, u32 &score) {
    u64 t = (dir >= 2) ? sro_transpose(b) : b;
    u64 r = 0ULL;
    #pragma unroll
    for (int i = 0; i < 4; i++) {
        u32 row = (u32)((t >> (16 * i)) & 0xFFFFULL);
        u32 nr;
        if (dir & 1) {
            nr = sro_rev_row(sro_slide_left_alu(sro_rev_row(row), score));
        } else {
            nr = sro_slide_left_alu(row, score);
        }
        r |= ((u64)nr) << (16 * i);
    }
    return (dir >= 2) ? sro_transpose(r) : r;
}

__device__ __forceinline__ u64 sro_flip_h(u64 b) {
    return ((b & 0x000F000F000F000FULL) << 12) | ((b & 0x00F000F000F000F0ULL) << 4) |
           ((b & 0x0F000F000F000F00ULL) >> 4)  | ((b & 0xF000F000F000F000ULL) >> 12);
}

__device__ __forceinline__ u64 sro_flip_v(u64 b) {
    return (b << 48) | ((b << 16) & 0x0000FFFF00000000ULL) |
           ((b >> 16) & 0x00000000FFFF0000ULL) | (b >> 48);
}

__device__ __forceinline__ u64 sro_fsym(u64 b, int k) {
    if (k & 4) b = sro_transpose(b);
    if (k & 1) b = sro_flip_h(b);
    if (k & 2) b = sro_flip_v(b);
    return b;
}

__device__ __forceinline__ u64 sro_canon_board_sym(u64 b, u32 &best_k) {
    u64 t = sro_transpose(b);
    u64 s[8];
    s[0] = b;
    s[1] = sro_flip_h(b);
    s[2] = sro_flip_v(b);
    s[3] = sro_flip_h(s[2]);
    s[4] = t;
    s[5] = sro_flip_h(t);
    s[6] = sro_flip_v(t);
    s[7] = sro_flip_h(s[6]);

    u64 cb = s[0];
    best_k = 0u;
    #pragma unroll
    for (u32 k = 1u; k < 8u; k++) {
        if (s[k] < cb) {
            cb = s[k];
            best_k = k;
        }
    }
    return cb;
}

__device__ __forceinline__ u64 sro_canon_board(u64 b) {
    u32 best_k = 0u;
    return sro_canon_board_sym(b, best_k);
}

__device__ __forceinline__ u32 sro_map_dir_to_orig(u32 best_k, u32 d_canon) {
    if (best_k >= 8u || d_canon >= 4u) return 0xFFu;
    static constexpr u8 INV_DIR[8][4] = {
        {0, 1, 2, 3},
        {1, 0, 2, 3},
        {0, 1, 3, 2},
        {1, 0, 3, 2},
        {2, 3, 0, 1},
        {3, 2, 0, 1},
        {2, 3, 1, 0},
        {3, 2, 1, 0}
    };
    return (u32)INV_DIR[best_k][d_canon];
}

__device__ __forceinline__ u32 sro_map_mask_to_orig(u32 best_k, u32 cmask) {
    if (best_k >= 8u) return 0u;
    u32 omask = 0u;
    #pragma unroll
    for (u32 cd = 0u; cd < 4u; cd++) {
        if ((cmask >> cd) & 1u) {
            omask |= (1u << sro_map_dir_to_orig(best_k, cd));
        }
    }
    return omask;
}

__device__ __forceinline__ u32 sro_zipper_id(u32 m, u32 dup_exp) {
    return (m << 8) | (dup_exp & 0xFFu);
}

__device__ __forceinline__ i64 sro_eval_afterstate_d0_i64(u64 nb, u32 merge_sc) {
    u32 e[16];
    i64 v[16];
    i64 emp = 0;
    #pragma unroll
    for (int i = 0; i < 16; i++) {
        u32 ei = (u32)((nb >> (4 * i)) & 0xFULL);
        e[i] = ei;
        if (ei == 0u) {
            emp += 1;
            v[i] = 0;
        } else {
            v[i] = 1LL << ei;
        }
    }

    i64 f[4], bk[4];
    #pragma unroll
    for (int r = 0; r < 4; r++) {
        int base = 4 * r;
        f[r] = 8 * v[base] + 4 * v[base + 1] + 2 * v[base + 2] + v[base + 3];
        bk[r] = v[base] + 2 * v[base + 1] + 4 * v[base + 2] + 8 * v[base + 3];
    }
    i64 g0 = 8 * f[0] + 4 * f[1] + 2 * f[2] + f[3];
    i64 g1 = 8 * bk[0] + 4 * bk[1] + 2 * bk[2] + bk[3];
    i64 g2 = f[0] + 2 * f[1] + 4 * f[2] + 8 * f[3];
    i64 g3 = bk[0] + 2 * bk[1] + 4 * bk[2] + 8 * bk[3];
    i64 g01 = (g0 > g1) ? g0 : g1;
    i64 g23 = (g2 > g3) ? g2 : g3;
    i64 grad = (g01 > g23) ? g01 : g23;

    i64 merges = 0;
    i64 mono = 0;

    #pragma unroll
    for (int r = 0; r < 4; r++) {
        int base = 4 * r;
        u32 prev = 0u;
        i64 cnt = 0;
        #pragma unroll
        for (int k = 0; k < 4; k++) {
            u32 ei = e[base + k];
            if (ei == 0u) continue;
            if (prev == ei && ei != 15u) {
                cnt += 1;
            } else if (cnt > 0) {
                merges += 1 + cnt;
                cnt = 0;
            }
            prev = ei;
        }
        if (cnt > 0) merges += 1 + cnt;

        i64 ml = 0, mr = 0;
        #pragma unroll
        for (int k = 0; k < 3; k++) {
            i64 va = v[base + k];
            i64 vb = v[base + k + 1];
            if (va > vb) ml += va - vb;
            else mr += vb - va;
        }
        mono += (ml < mr) ? ml : mr;
    }

    #pragma unroll
    for (int c = 0; c < 4; c++) {
        u32 prev = 0u;
        i64 cnt = 0;
        #pragma unroll
        for (int k = 0; k < 4; k++) {
            u32 ei = e[4 * k + c];
            if (ei == 0u) continue;
            if (prev == ei && ei != 15u) {
                cnt += 1;
            } else if (cnt > 0) {
                merges += 1 + cnt;
                cnt = 0;
            }
            prev = ei;
        }
        if (cnt > 0) merges += 1 + cnt;

        i64 ml = 0, mr = 0;
        #pragma unroll
        for (int k = 0; k < 3; k++) {
            i64 va = v[4 * k + c];
            i64 vb = v[4 * (k + 1) + c];
            if (va > vb) ml += va - vb;
            else mr += vb - va;
        }
        mono += (ml < mr) ? ml : mr;
    }

    return grad + 4096LL * emp + 1024LL * merges - 6LL * mono + 8LL * (i64)merge_sc;
}

__device__ __forceinline__ u8 base_policy_d0_dev(u64 cb) {
    i64 best_val = 0;
    u8 best_d = 0xFFu;
    #pragma unroll
    for (int d = 0; d < 4; d++) {
        u32 sc = 0u;
        u64 nb = sro_move_alu(cb, d, sc);
        if (nb == cb) continue;
        i64 val = sro_eval_afterstate_d0_i64(nb, sc);
        if (best_d == 0xFFu || val > best_val) {
            best_val = val;
            best_d = (u8)d;
        }
    }
    return best_d;
}

__device__ __forceinline__ u8 base_policy_d0_board_dev(u64 b) {
    u32 best_k = 0u;
    u64 cb = sro_canon_board_sym(b, best_k);
    u8 cd = base_policy_d0_dev(cb);
    if (cd == 0xFFu) return 0xFFu;
    return (u8)sro_map_dir_to_orig(best_k, (u32)cd);
}

// ---------------------------------------------------------------------------
// 64-Wide Banded-Ribbon SRO1 / SROB Lookup
// ---------------------------------------------------------------------------

__device__ __forceinline__ u8 sro_ribbon_query_u8(
    u64 cb, u64 seed, u64 l_blocks, const u64 *__restrict__ words, int bits
) {
    if (l_blocks == 0ULL || bits <= 0) return 0u;
    u64 m_rows = l_blocks * 64ULL;
    u64 h_s = sro_mix64(cb ^ seed ^ SRO_START_SALT);
    u64 s = __umul64hi(h_s & 0xFFFFFFFF00000000ULL, m_rows - 63ULL);
    u64 c = sro_mix64(cb ^ seed ^ SRO_COEF_SALT) | 1ULL;
    u64 blk = s >> 6;
    u32 sh = (u32)(s & 63ULL);
    u8 out = 0u;
    for (int bit = 0; bit < bits; bit++) {
        u64 w0 = __ldg(&words[blk * (u64)bits + (u64)bit]);
        u64 z = (sh == 0u)
            ? w0
            : ((w0 >> sh) | (__ldg(&words[(blk + 1ULL) * (u64)bits + (u64)bit]) << (64u - sh)));
        u32 parity = (u32)(__popcll(c & z) & 1);
        out |= (u8)(parity << bit);
    }
    return out;
}

__device__ __forceinline__ u8 sro_tag5_dev(u64 cb, u64 seed_l1) {
    return (u8)(sro_mix64(cb ^ seed_l1 ^ SRO_TAG_SALT) & 0x1FULL);
}

__device__ __forceinline__ u8 lookup_sro1_canon_words_dev(
    u64 cb,
    u64 l1_blocks,
    u64 l2_blocks,
    u64 seed_l1,
    u64 seed_l2,
    const u64 *__restrict__ f1_words,
    const u64 *__restrict__ r2_words
) {
    u8 d0 = base_policy_d0_dev(cb);
    if (d0 == 0xFFu) return 0xFFu;
    if (l1_blocks == 0ULL) return d0;
    u8 f1 = sro_ribbon_query_u8(cb, seed_l1, l1_blocks, f1_words, 5);
    if (f1 != sro_tag5_dev(cb, seed_l1)) return d0;
    if (l2_blocks == 0ULL) return d0;
    u8 delta = sro_ribbon_query_u8(cb, seed_l2, l2_blocks, r2_words, 2);
    return (u8)((d0 + delta) & 3u);
}

// Note: chunk_bytes must be 8-byte aligned (guaranteed for SRO1 chunks at % 64 == 0).
// Uses u64 __ldg loads (never ulong2, because 40B SRO1 header leaves F1/R2 8B-aligned).
__device__ __forceinline__ u8 lookup_sro1_canon_dev(u64 cb, const u8 *__restrict__ chunk_bytes) {
    if (chunk_bytes == nullptr) return 0xFFu;
    const u64 *hdr64 = (const u64 *)chunk_bytes;
    u64 l1_blocks = __ldg(&hdr64[1]);
    u64 l2_blocks = __ldg(&hdr64[2]);
    u64 seed_l1 = __ldg(&hdr64[3]);
    u64 seed_l2 = __ldg(&hdr64[4]);
    const u64 *f1 = hdr64 + 5;
    const u64 *r2 = hdr64 + 5 + 5ULL * l1_blocks;
    return lookup_sro1_canon_words_dev(cb, l1_blocks, l2_blocks, seed_l1, seed_l2, f1, r2);
}

__device__ __forceinline__ u8 lookup_sro1_dev(u64 b, const u8 *__restrict__ chunk_bytes) {
    if (chunk_bytes == nullptr) return 0xFFu;
    u32 best_k = 0u;
    u64 cb = sro_canon_board_sym(b, best_k);
    u8 cd = lookup_sro1_canon_dev(cb, chunk_bytes);
    if (cd == 0xFFu) return 0xFFu;
    return (u8)sro_map_dir_to_orig(best_k, (u32)cd);
}

__device__ __forceinline__ u8 lookup_srob_dev(
    u64 b, const u8 *__restrict__ srob_bytes, u32 kind, u32 id
) {
    if (srob_bytes == nullptr) return 0xFFu;
    const u32 *hdr32 = (const u32 *)srob_bytes;
    if (__ldg(&hdr32[0]) != SRO_MAGIC_SROB) return 0xFFu;
    u32 num_entries = __ldg(&hdr32[2]);
    for (u32 i = 0u; i < num_entries; i++) {
        const u8 *ent = srob_bytes + 16ULL + 32ULL * (u64)i;
        const u32 *e32 = (const u32 *)ent;
        if (__ldg(&e32[0]) == kind && __ldg(&e32[1]) == id) {
            const u64 *e64 = (const u64 *)ent;
            u64 byte_offset = __ldg(&e64[2]);
            return lookup_sro1_dev(b, srob_bytes + byte_offset);
        }
    }
    return 0xFFu;
}

// ---------------------------------------------------------------------------
// VHT2 Frontier Table Lookup & Cole-Hopf Decoding
// ---------------------------------------------------------------------------

__device__ __forceinline__ float decode_quad_u8_f32(u8 q) {
    float r = (float)(255 - (int)q) * (1.0f / 255.0f);
    return 1.0f - r * r;
}

__device__ __forceinline__ float vht2_q_to_log_survival(u8 q, float l_floor = -30.0f) {
    if (q == 0u) return l_floor;
    if (q == 255u) return 0.0f;
    float p = decode_quad_u8_f32(q);
    float l = logf(p);
    return (l < l_floor) ? l_floor : l;
}

__device__ __forceinline__ bool probe_vht2_canon_dev(
    u64 cb, const u32 *__restrict__ slots, u64 vht2_mask, u8 &q_u8, u8 &cmask4
) {
    if (slots == nullptr) return false;
    u64 h = sro_mix64(cb);
    u32 tag20 = (u32)((h >> 44) & 0xFFFFFULL);
    if (tag20 == 0u) tag20 = 1u;
    #pragma unroll
    for (u64 p = 0ULL; p < 4ULL; p++) {
        u32 e = __ldg(&slots[(h + p) & vht2_mask]);
        if (e == 0u) return false;
        u8 cm = (u8)(e & 0xFu);
        if (cm == 0u) continue;
        if (((e >> 12) & 0xFFFFFu) == tag20) {
            q_u8 = (u8)((e >> 4) & 0xFFu);
            cmask4 = cm;
            return true;
        }
    }
    return false;
}

__device__ __forceinline__ bool probe_vht2_dev(
    u64 b,
    const u32 *__restrict__ slots,
    u64 vht2_mask,
    u8 &q_u8,
    u32 &orig_mask,
    float &log_s,
    float l_floor = -30.0f
) {
    u32 best_k = 0u;
    u64 cb = sro_canon_board_sym(b, best_k);
    u8 cm4 = 0u;
    if (!probe_vht2_canon_dev(cb, slots, vht2_mask, q_u8, cm4)) return false;
    orig_mask = sro_map_mask_to_orig(best_k, (u32)cm4);
    log_s = vht2_q_to_log_survival(q_u8, l_floor);
    return true;
}

#endif // SRO_COMMON_CUH
