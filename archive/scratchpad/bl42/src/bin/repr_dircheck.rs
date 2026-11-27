//! repr_dircheck TABLE: do board::Tables moves and the blku family moves (Blk) use the same direction numbers? (data agent)
use g2048::{blku::UMask, board::Tables};
fn main() { let a: Vec<String> = std::env::args().collect(); let um = UMask::open(&a[1]); let t = Tables::new(); let fam = &um.t.fams[0];
    let mut same = [0usize; 4]; let mut n = 0; let mut x: u64 = 0x9E3779B97F4A7C15;
    for _ in 0..100000 { x ^= x << 13; x ^= x >> 7; x ^= x << 17; let b = (0..16).map(|i| { let v = (x >> (4 * i)) & 15; (if v > 9 { 0 } else { v }) << (4 * i) }).sum::<u64>();
        n += 1; for d in 0..4 { if t.mv(b, d).0 == unsafe { fam.x.mv(b, d).0 } { same[d] += 1; } } }
    println!("{n} boards: same afterstate per direction {:?}", same); }
