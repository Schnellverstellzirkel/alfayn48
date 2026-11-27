//! repr_cut: the CUT / OFF leaf predicates of the Lean agent (THEORY 9.86, 2026-11-23), as a card leaf hook (architecture agent).
//! Reference: /mnt/steamlibrary/g2048math/pred/cutref.rs, checked on its 30,000 vectors (src/bin/cutcheck.rs, CPU and card).
//! Frame of a board: among the 8 images with the max tile in cell 0, the one with the largest key (LT, LA, then the cells in snake
//! order 1 to 15), where LT is the length of the strictly decreasing snake run of tiles of 64 and up from cell 0, and LA the same
//! for any nonzero tile. OFF: no image has the max in cell 0 (the max is off the corners). CUT: the run is shorter than 16, the
//! tile one below the run's end (the max when the run is the max alone) is on the board, and the snake slot after the run does
//! not hold it.
//! G2048_LEAFCUT=CLO:CHI:OLO:OHI (points of f94, subtracted from the leaf value): on a leaf afterstate with a 16384 and no 32768,
//! CUT costs CLO for tile sums 28672 to 30719 and CHI for 30720 to 31743; OFF costs OLO for 24576 to 30719 and OHI from 30720.
//! The card applies it in kernels/fastleaf.cu after G2048_LEAFFAR, on every value() of the flight's kernels.
use crate::net::tile_sum;
const SNAKE: [usize; 16] = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12];
#[inline] fn cell(b: u64, i: usize) -> u8 { ((b >> (4 * i)) & 15) as u8 }
/// (off, cut, cut with an occupied slot), the function of cutref.rs
pub fn cut_off(b: u64) -> (bool, bool, bool) {
    let mx = (0..16).map(|i| cell(b, i)).max().unwrap();
    let mut best: Option<[u8; 17]> = None;
    for o in crate::net::syms(b) {
        if cell(o, 0) != mx { continue; }
        let s: Vec<u8> = SNAKE.iter().map(|&i| cell(o, i)).collect();
        let mut lt = 1; while lt < 16 && s[lt] >= 6 && s[lt] < s[lt - 1] { lt += 1; }
        let mut la = 1; while la < 16 && s[la] > 0 && s[la] < s[la - 1] { la += 1; }
        let mut k = [0u8; 17]; k[0] = lt as u8; k[1] = la as u8; k[2..17].copy_from_slice(&s[1..16]);
        if best.map_or(true, |bb| k > bb) { best = Some(k); } }
    let k = match best { None => return (true, false, false), Some(k) => k };
    let l = k[0] as usize; if l >= 16 { return (false, false, false); }
    let end = if l == 1 { mx } else { k[l] }; let slot = k[l + 1]; let need = end.wrapping_sub(1);
    let present = (0..16).any(|i| cell(b, i) == need); let cut = present && slot != need;
    (false, cut, cut && slot > 0) }
/// the penalty of G2048_LEAFCUT on leaf x, CPU form of the card's leaf_cut (same gates)
pub fn cut_pen(x: u64, p: [f32; 4]) -> f32 {
    let has = |e: u8| (0..16).any(|i| cell(x, i) == e); if !has(14) || has(15) { return 0.0; }
    let s = tile_sum(x); if s < 24576 { return 0.0; } let (off, cut, _) = cut_off(x);
    if cut && s >= 28672 && s < 31744 { return if s >= 30720 { p[1] } else { p[0] }; }
    if off { return if s >= 30720 { p[3] } else { p[2] }; } 0.0 }
/// the card form; u64, u32 and syms() come from td.cu. Without CUT_ON it is empty.
pub const CUT_CU: &str = r#"
__device__ __forceinline__ u32 cut_nib(u64 x, int i) { return (u32)((x >> (4 * i)) & 0xF); }
// bit 0 off, bit 1 cut, bit 2 cut with the slot occupied (cutref.rs)
__device__ __forceinline__ u32 cut_flags(u64 b) {
    const int SN[16] = {0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12};
    u32 mx = 0; for (int i = 0; i < 16; i++) mx = max(mx, cut_nib(b, i));
    u64 im[8]; syms(b, im); u32 bk[17]; bool any = false;
    for (int q = 0; q < 8; q++) { u64 o = im[q]; if (cut_nib(o, 0) != mx) continue;
        u32 s[16]; for (int i = 0; i < 16; i++) s[i] = cut_nib(o, SN[i]);
        u32 lt = 1; while (lt < 16 && s[lt] >= 6 && s[lt] < s[lt - 1]) lt++;
        u32 la = 1; while (la < 16 && s[la] > 0 && s[la] < s[la - 1]) la++;
        u32 k[17]; k[0] = lt; k[1] = la; for (int i = 1; i < 16; i++) k[i + 1] = s[i];
        bool gt = !any; if (any) { for (int i = 0; i < 17; i++) { if (k[i] != bk[i]) { gt = k[i] > bk[i]; break; } } }
        if (gt) { for (int i = 0; i < 17; i++) bk[i] = k[i]; any = true; } }
    if (!any) return 1u;
    u32 l = bk[0]; if (l >= 16) return 0u;
    u32 end = l == 1 ? mx : bk[l]; u32 slot = bk[l + 1]; u32 need = (end - 1) & 0xFF;
    bool present = false; for (int i = 0; i < 16; i++) present |= cut_nib(b, i) == need;
    bool cut = present && slot != need;
    return (cut ? 2u : 0u) | (cut && slot > 0 ? 4u : 0u); }
extern "C" __global__ void cut_test(const u64 *__restrict__ b, u32 *out, int n) { int i = blockIdx.x * blockDim.x + threadIdx.x; if (i < n) out[i] = cut_flags(b[i]); }
#ifdef CUT_ON
__device__ __forceinline__ float leaf_cut(u64 x, float v) {
    bool h14 = false, h15 = false; u64 s = 0;
    for (int i = 0; i < 16; i++) { u32 e = cut_nib(x, i); h14 |= e == 14; h15 |= e == 15; if (e) s += 1ull << e; }
    if (!h14 || h15 || s < 24576ull) return v;
    u32 f = cut_flags(x);
    if ((f & 2u) && s >= 28672ull && s < 31744ull) return __fsub_rn(v, __int_as_float(s >= 30720ull ? CUT_HI : CUT_LO));
    if (f & 1u) return __fsub_rn(v, __int_as_float(s >= 30720ull ? OFF_HI : OFF_LO));
    return v; }
#endif
"#;
/// the -D options of CUT_CU for G2048_LEAFCUT=CLO:CHI:OLO:OHI (None when unset)
pub fn cut_opts() -> Option<Vec<String>> { let p = cut_params()?;
    Some(vec!["-DCUT_ON=1".into(), format!("-DCUT_LO=0x{:08x}", p[0].to_bits()), format!("-DCUT_HI=0x{:08x}", p[1].to_bits()), format!("-DOFF_LO=0x{:08x}", p[2].to_bits()), format!("-DOFF_HI=0x{:08x}", p[3].to_bits())]) }
pub fn cut_params() -> Option<[f32; 4]> { let x = std::env::var("G2048_LEAFCUT").ok()?; let v: Vec<f32> = x.split(':').map(|s| s.parse().unwrap()).collect();
    assert!(v.len() == 4, "G2048_LEAFCUT=CLO:CHI:OLO:OHI"); Some([v[0], v[1], v[2], v[3]]) }
