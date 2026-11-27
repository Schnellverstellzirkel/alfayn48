//! ruleapply TREE_DIR UNI8Q IN OUT (techniques agent A, 2026-11-24): for every u64 real board of IN, the move of the rule (tree + exceptions,
//! rulepol_a.rs) as one u8 in OUT: 0 left, 1 right, 2 up, 3 down (board.rs), 255 when the board is outside uni8q's frames or its coarse class
//! is unseen. When the rule allows several moves (an exception with a wider mask), the first allowed one is written.
//! ruleapply TREE_DIR UNI8Q IN OUT --leaf LEAFOUT: also one u16 per board (little-endian, input order), the node id where the tree path ends
//! (65535 when outside uni8q's frames or the class is unseen; exceptions do not change the leaf).
//! ruleapply TREE_DIR UNI8Q --check: the port against the Python tree on its chk.bin (board, list word, packed, order): list words and orders.
#[path = "../rulepol_a.rs"] mod rulepol_a;
use g2048::{board::*, blku::UMask};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let rp = rulepol_a::RulePol::open(&a[1]); let um = UMask::open(&a[2]); let t = Tables::new();
    if a[3] == "--check" {
        let d: Vec<u64> = std::fs::read(format!("{}/chk.bin", a[1])).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let r: Vec<(bool, bool)> = d.par_chunks_exact(4).map(|w| (rulepol_a::listword(&um, &t, w[0]) == w[1], rp.perm(w[0], w[1]) as u64 == w[3])).collect();
        let n = r.len(); let lw = r.iter().filter(|x| x.0).count(); let pm = r.iter().filter(|x| x.1).count();
        println!("ruleapply check: {n} boards, list words equal {lw}, tree orders equal {pm}"); if lw != n || pm != n { std::process::exit(3); } return; }
    let d: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let o: Vec<u8> = d.par_iter().map(|&b| match rp.advise(&um, &t, b) { Some((m, _)) => (0..4).find(|&k| m[k]).unwrap() as u8, None => 255 }).collect();
    std::fs::write(&a[4], &o).unwrap();
    if let Some(i) = a.iter().position(|x| x == "--leaf") { let lf: Vec<u8> = d.par_iter().flat_map_iter(|&b| (rp.leaf_of(&um, &t, b).map_or(65535u16, |l| l as u16)).to_le_bytes()).collect();
        std::fs::write(&a[i + 1], &lf).unwrap(); let nl = lf.chunks_exact(2).filter(|c| c == &[255u8, 255]).count(); println!("ruleapply --leaf: {} leaf ids written, {} without a leaf (65535)", d.len(), nl); } let na = o.iter().filter(|&&x| x == 255).count();
    println!("ruleapply: {} boards, {} with a move, {} without (255)", o.len(), o.len() - na, na);
}
