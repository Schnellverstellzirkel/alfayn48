//! Sector layout of the weight tables on the card (data agent, 2026-11-23, DATA.md section 15).
//!
//! A table of one tuple holds 2^24 weights, index = the six cells of the pattern, cell j in bits 4j..4j+3 (file order).
//! The card reads weights in 32-byte sectors of 8 weights, so the 3 low bits of the index decide which weights of a
//! warp share a sector. The permuted layout takes 3 chosen bits of the index as the offset inside the sector and keeps
//! the other 21 bits, in their order, above them:
//!     perm(i) = squeeze(i, b) << 3 | bit(i, b0) | bit(i, b1) << 1 | bit(i, b2) << 2
//! where squeeze removes the bits b. It is a bijection of the 24-bit index, so every weight keeps its value and every
//! sum its order: the same bits. The bits were chosen greedily per tuple on the rung 3 node dump (src/bin/repr_wlayout.rs)
//! and cut the distinct sectors per warp load from 10.653 to 9.823 there (0.922).

/// the 3 offset bits per tuple of the 8x6 network (f94 patterns 012456 456789 012345 234569 01259a 345678 134567 01489a)
pub const OFFB_8X6: [[u32; 3]; 8] = [[0, 1, 12], [12, 13, 0], [12, 13, 0], [4, 5, 8], [0, 1, 8], [0, 1, 16], [8, 9, 4], [0, 1, 4]];

/// the permuted index of a 24-bit file index under offset bits b
#[inline(always)]
pub fn perm(i: u32, b: [u32; 3]) -> u32 {
    let mut s = [b[0], b[1], b[2]]; s.sort_unstable_by(|x, y| y.cmp(x));
    let mut x = i; for &k in &s { x = (x & ((1u32 << k) - 1)) | ((x >> (k + 1)) << k); }
    (x << 3) | ((i >> b[0]) & 1) | (((i >> b[1]) & 1) << 1) | (((i >> b[2]) & 1) << 2)
}

/// one table of 2^24 weights from file order into the permuted layout
pub fn permute_block(src: &[f32], b: [u32; 3]) -> Vec<f32> {
    assert_eq!(src.len(), 1 << 24);
    let mut out = vec![0f32; 1 << 24];
    for (i, &w) in src.iter().enumerate() { out[perm(i as u32, b) as usize] = w; }
    out
}

/// G2048_WPERM=1: the card holds the permuted layout (off by default; off = file order, the live bytes and the live speed)
pub fn on() -> bool { std::env::var("G2048_WPERM").map_or(false, |v| v == "1") }

/// the compile options of the device function: -DWPERM and the offset bits of every tuple
pub fn opts(np: usize) -> Vec<String> {
    assert_eq!(np, 8, "G2048_WPERM: offset bits are known for the 8x6 network only");
    let b: Vec<String> = OFFB_8X6.iter().flat_map(|t| t.iter().map(|x| x.to_string())).collect();
    vec!["-DWPERM".into(), format!("-DWPERM_B={{{}}}", b.join(","))]
}

/// the device function; with WPERM, idx4 of td.cu passes every index through it (see the patch in runs/data_wperm.patch)
pub const WPERM_CU: &str = r#"
#ifdef WPERM
__constant__ unsigned int wperm_b[24] = WPERM_B;
__device__ __forceinline__ unsigned int wperm(unsigned int i, int p) {
    unsigned int b0 = wperm_b[3 * p], b1 = wperm_b[3 * p + 1], b2 = wperm_b[3 * p + 2];
    unsigned int h = max(b0, max(b1, b2)), l = min(b0, min(b1, b2)), m = b0 + b1 + b2 - h - l;
    unsigned int x = i;
    x = (x & ((1u << h) - 1u)) | ((x >> (h + 1u)) << h);
    x = (x & ((1u << m) - 1u)) | ((x >> (m + 1u)) << m);
    x = (x & ((1u << l) - 1u)) | ((x >> (l + 1u)) << l);
    return (x << 3) | ((i >> b0) & 1u) | (((i >> b1) & 1u) << 1) | (((i >> b2) & 1u) << 2);
}
#endif
"#;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bijection() {
        for b in OFFB_8X6 { let mut seen = vec![false; 1 << 24];
            for i in 0..1u32 << 24 { let j = perm(i, b) as usize; assert!(!seen[j]); seen[j] = true; } }
    }
    #[test]
    fn offset_bits() {
        // the 3 chosen bits are the sector offset; the rest decides the sector
        let b = [0, 1, 12]; assert_eq!(perm(1 << 12, b), 4); assert_eq!(perm(1, b), 1); assert_eq!(perm(2, b), 2);
        assert_eq!(perm(4, b), 8); assert_eq!(perm(1 << 13, b), 1 << 13);
    }
}
