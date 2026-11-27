//! labcheck DIRA DIRB POOL: the advice of two labelled mask tables (blkl --maskout) on the boards of a pool must agree.
use g2048::{blkl::*, board::*};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (ta, tb) = (LabMask::open(&a[1]), LabMask::open(&a[2])); let t = Tables::new();
    let pool: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect();
    let (mut same, mut adv, mut bad) = (0u64, 0u64, 0u64);
    for &b in &pool { let (x, y) = (ta.advise(b, |d| t.mv(b, d).0), tb.advise(b, |d| t.mv(b, d).0));
        if x == y { same += 1; if x.is_some() { adv += 1; } } else { bad += 1; if bad <= 5 { println!("{:016x}: {:?} against {:?}", b, x, y); } } }
    println!("{} boards: {same} agree ({adv} with advice), {bad} differ", pool.len());
}
