//! labshow DIR POOL N [SKIP]: boards of POOL on which the labelled mask table DIR has advice: the advised moves and their afterstates.
use g2048::{blkl::*, board::*};
fn show(b: u64) -> String { (0..4).map(|r| (0..4).map(|c| { let e = (b >> (4 * (4 * r + c))) & 0xF; if e == 0 { " .".to_string() } else { format!("{:2}", e) } }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ") }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let tm = LabMask::open(&a[1]); let t = Tables::new(); let n: usize = a[3].parse().unwrap(); let skip: usize = a.get(4).map_or(1, |v| v.parse().unwrap());
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect();
    let (mut shown, mut inside, mut adv) = (0, 0u64, 0u64);
    for &b in pool.iter().step_by(skip) { if tm.t.locate(b).is_none() { continue; } inside += 1;
        if let Some(x) = tm.advise(b, |d| t.mv(b, d).0) { adv += 1; if shown < n { shown += 1; println!("board {}", show(b));
            for d in 0..4 { let z = t.mv(b, d).0; if z != b { println!("   move {d} {} -> {}", if x[d] { "ADVISED" } else { "       " }, show(z)); } } } } }
    println!("{inside} boards in the table, {adv} with advice");
}
