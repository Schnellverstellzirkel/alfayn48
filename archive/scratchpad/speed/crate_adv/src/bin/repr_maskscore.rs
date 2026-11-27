//! repr_maskscore TABLE BOARDS DIRS [SCALE] (data agent 2026-11-24, round 4: a policy against a mask table)
//! BOARDS: u64 real boards; DIRS: one byte per board, the policy's direction (board::Tables numbering, 255 = none).
//! A board is exact when the table gives no advice there (any legal move is exact) or the policy's move is advised.
//! Prints agreement, the exceptions (boards where the policy is not exact), and that count times SCALE (the full cover:
//! SCALE = reach size / sample size).
use g2048::{blku::UMask, board::Tables};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let um = UMask::open(&a[1]); let t = Tables::new();
    let b: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let d = std::fs::read(&a[3]).unwrap(); assert_eq!(b.len(), d.len(), "one direction byte per board");
    let scale: f64 = a.get(4).map_or(1.0, |v| v.parse().unwrap());
    // 0 = exact, 1 = advised and missed, 2 = no move given on an advised board, 3 = illegal move given
    let r: Vec<(u8, bool)> = b.par_iter().zip(d.par_iter()).map(|(&x, &dd)| { let adv = um.advise(x, |k| t.mv(x, k).0);
        match adv { None => (0, false), Some(m) => { if dd > 3 { (2, true) } else if t.mv(x, dd as usize).0 == x { (3, true) } else if m[dd as usize] { (0, true) } else { (1, true) } } } }).collect();
    let n = r.len(); let advised = r.iter().filter(|x| x.1).count(); let exc = r.iter().filter(|x| x.0 != 0).count();
    let (miss, none, ill) = (r.iter().filter(|x| x.0 == 1).count(), r.iter().filter(|x| x.0 == 2).count(), r.iter().filter(|x| x.0 == 3).count());
    println!("{n} boards ({advised} advised by the table): exact on {:.3}% of all, {:.3}% of advised; exceptions {exc} ({miss} wrong move, {none} no move, {ill} illegal); full cover x{scale}: {:.0} exceptions",
        100.0 * (n - exc) as f64 / n as f64, 100.0 * (advised - exc) as f64 / advised.max(1) as f64, exc as f64 * scale);
}
