//! repr_locate TABLE BOARDS (data agent 2026-11-24): how many real boards a mask table locates and advises, by 1024 tile-sum band.
use g2048::{blku::{UMask, tile_sum}, board::Tables};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let um = UMask::open(&a[1]); let t = Tables::new();
    let b: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&x| x != 0).collect();
    let mut m: std::collections::BTreeMap<u64, [usize; 3]> = Default::default();
    for &x in &b { let e = m.entry(tile_sum(x) / 1024 * 1024).or_default(); e[0] += 1; if um.t.locate(x).is_some() { e[1] += 1; } if um.advise(x, |d| t.mv(x, d).0).is_some() { e[2] += 1; } }
    for (k, v) in &m { println!("{k:>6}: {} boards, {} located, {} advised", v[0], v[1], v[2]); }
}
