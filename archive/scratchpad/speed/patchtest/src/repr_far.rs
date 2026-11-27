//! repr_far (data agent, 2026-11-22): a fast form of the far-row leaf term of techniques agent A (search.rs G2048_LEAFFAR,
//! macroxue's graded work area), for the CPU leaf path and for the card kernel. Same values as search::far_excess and the
//! same f32 operations as search::lv, bit for bit; nothing changes while G2048_LEAFFAR is unset.
//!
//! CPU: two static tables built at compile time. ROW[r] for a 16-bit row r holds the largest rank (bits 0-3) and the column
//! of its first occurrence (bits 4-5); 64 KB. RSUM[r] holds the tile sum of the row; 256 KB. A leaf costs 4 + 4 loads.
//! Card: FAR_CU, the same function without tables (the kernel is ALU bound there, and 64 KB does not fit the constant cache).
//! It is compiled only when fastgpu passes -DFAR_CB (the bits of C as f32), -DFAR_K, -DFAR_LO and -DFAR_HI.

const fn build_row() -> [u8; 65536] { let mut t = [0u8; 65536]; let mut r = 0usize;
    while r < 65536 { let (mut m, mut c, mut k) = (0usize, 0usize, 0usize);
        while k < 4 { let e = (r >> (4 * k)) & 15; if e > m { m = e; c = k; } k += 1; }
        t[r] = (m | c << 4) as u8; r += 1; } t }
const fn build_rsum() -> [u32; 65536] { let mut t = [0u32; 65536]; let mut r = 0usize;
    while r < 65536 { let (mut s, mut k) = (0u32, 0usize); while k < 4 { let e = (r >> (4 * k)) & 15; if e > 0 { s += 1 << e; } k += 1; } t[r] = s; r += 1; } t }
pub static ROW: [u8; 65536] = build_row();
pub static RSUM: [u32; 65536] = build_rsum();

#[inline(always)] fn rw(x: u64, r: usize) -> usize { ((x >> (16 * r)) & 0xFFFF) as usize }
/// the tile sum of the board (sum of 2^rank over the occupied cells)
#[inline(always)] pub fn tile_sum(x: u64) -> u64 { (RSUM[rw(x, 0)] + RSUM[rw(x, 1)] + RSUM[rw(x, 2)] + RSUM[rw(x, 3)]) as u64 }
/// search::far_excess, the same value on every board: when the first cell (in cell order) that holds the largest rank is a
/// corner, the largest rank of the far line minus k (0 if below), else 0. The far line is the row opposite the corner when
/// the row neighbour of the corner is at least the column neighbour, else the opposite column.
#[inline(always)] pub fn far_excess(x: u64, k: u64) -> u64 {
    let q = [ROW[rw(x, 0)], ROW[rw(x, 1)], ROW[rw(x, 2)], ROW[rw(x, 3)]];
    let m = [q[0] & 15, q[1] & 15, q[2] & 15, q[3] & 15];
    let mut r0 = 0usize; if m[1] > m[r0] { r0 = 1; } if m[2] > m[r0] { r0 = 2; } if m[3] > m[r0] { r0 = 3; }
    let c0 = (q[r0] >> 4) as usize;
    if (r0 != 0 && r0 != 3) || (c0 != 0 && c0 != 3) { return 0; }
    let e = |i: usize| (x >> (4 * i)) & 15; let mi = 4 * r0 + c0;
    let rn = if c0 == 0 { mi + 1 } else { mi - 1 }; let cn = if r0 == 0 { mi + 4 } else { mi - 4 };
    let far = if e(rn) >= e(cn) { m[3 - r0] as u64 } else { let c = 3 - c0; e(c).max(e(4 + c)).max(e(8 + c)).max(e(12 + c)) };
    far.saturating_sub(k) }
/// the LEAFFAR arm of search::lv with the same f32 operations: v - (c * |v|) * excess on a leaf with tile sum in [lo, hi)
#[inline(always)] pub fn leaf_far(x: u64, v: f32, c: f32, k: u64, lo: u64, hi: u64) -> f32 {
    let s = tile_sum(x); if s >= lo && s < hi { v - c * v.abs() * far_excess(x, k) as f32 } else { v } }

/// the card form. Included in kernels/fastleaf.cu by the fastgpu patch (runs/data_far_fastgpu.patch); u64 and u32 come from
/// td.cu. LEAF(W, x) is the value of a search leaf: value(W, x) with the term when FAR_CB is defined, value(W, x) itself else,
/// so the kernel source after the preprocessor is the same as before when the term is off.
pub const FAR_CU: &str = r#"
#ifdef FAR_CB
__device__ __forceinline__ u32 far_nib(u64 x, int i) { return (u32)((x >> (4 * i)) & 0xF); }
__device__ __forceinline__ float leaf_far(u64 x, float v) {
    u64 s = 0; for (int i = 0; i < 16; i++) { u32 e = far_nib(x, i); if (e) s += 1ull << e; }
    if (s < (u64)(FAR_LO) || s >= (u64)(FAR_HI)) return v;
    int mi = 0; for (int i = 1; i < 16; i++) if (far_nib(x, i) > far_nib(x, mi)) mi = i;
    int r0 = mi >> 2, c0 = mi & 3;
    if (!((r0 == 0 || r0 == 3) && (c0 == 0 || c0 == 3))) return v;
    int rn = c0 == 0 ? mi + 1 : mi - 1, cn = r0 == 0 ? mi + 4 : mi - 4;
    u32 far = 0;
    if (far_nib(x, rn) >= far_nib(x, cn)) { for (int c = 0; c < 4; c++) far = max(far, far_nib(x, (3 - r0) * 4 + c)); }
    else { for (int r = 0; r < 4; r++) far = max(far, far_nib(x, r * 4 + (3 - c0))); }
    u32 ex = far > (u32)(FAR_K) ? far - (u32)(FAR_K) : 0u;
    return __fsub_rn(v, __fmul_rn(__fmul_rn(__int_as_float(FAR_CB), fabsf(v)), (float)ex));
}
#define LEAF(W, x) leaf_far((x), value((W), (x)))
#else
#define LEAF(W, x) value((W), (x))
#endif
"#;
/// the -D options of FAR_CU for G2048_LEAFFAR=C:K:LO:HI (None when unset), in the parse of search.rs
pub fn far_opts() -> Option<Vec<String>> {
    let x = std::env::var("G2048_LEAFFAR").ok()?; let p: Vec<&str> = x.split(':').collect();
    let c: f32 = p[0].parse().unwrap(); let (k, lo, hi): (u64, u64, u64) = (p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap());
    Some(vec![format!("-DFAR_CB=0x{:08x}", c.to_bits()), format!("-DFAR_K={k}"), format!("-DFAR_LO={lo}ull"), format!("-DFAR_HI={hi}ull")]) }

#[cfg(test)]
mod tests {
    use super::*;
    // techniques agent A's far_excess as written in search.rs on 2026-11-22 (the reference, kept here so the test stays a test after the drop-in)
    fn far_ref(x: u64, k: u64) -> u64 {
        let e = |i: usize| (x >> (4 * i)) & 15; let mut mi = 0; for i in 1..16 { if e(i) > e(mi) { mi = i; } }
        let (r0, c0) = (mi / 4, mi % 4); if !((r0 == 0 || r0 == 3) && (c0 == 0 || c0 == 3)) { return 0; }
        let rn = if c0 == 0 { mi + 1 } else { mi - 1 }; let cn = if r0 == 0 { mi + 4 } else { mi - 4 };
        let far = if e(rn) >= e(cn) { (0..4).map(|c| e((3 - r0) * 4 + c)).max().unwrap() } else { (0..4).map(|r| e(r * 4 + (3 - c0))).max().unwrap() };
        far.saturating_sub(k) }
    fn rnd(s: &mut u64) -> u64 { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; *s }
    #[test] fn same_as_search() {
        let mut s = 0x9E3779B97F4A7C15u64;
        for n in 0..2_000_000 { let mut x = rnd(&mut s);
            if n % 3 == 0 { x &= 0x0F0F_F0F0_0FF0_F00F; } if n % 5 == 0 { x = (x & 0x7777_7777_7777_7777) | 0xE000; }
            for k in [0u64, 2, 3, 7] { assert_eq!(far_excess(x, k), far_ref(x, k), "{x:016x} k {k}"); }
            let t: u64 = (0..16).map(|i| { let r = (x >> (4 * i)) & 15; if r == 0 { 0 } else { 1u64 << r } }).sum(); assert_eq!(tile_sum(x), t); }
    }
}
