//! Search cost against empty cells. From bank boards, play greedily and sample a board every 25 moves; for each
//! sample record the empty cells and the CPU leaf evaluations (leaf cache on, fresh cache) at plies 2..=MAXPLY,
//! skipping a ply once the previous one cost more than LIMIT leaves.
//! costprof WEIGHTS NET BANK MAXPLY LIMIT
use g2048::{board::*, net::Net, search::{Search, LEAVES}};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let bank: Vec<u64> = std::fs::read_to_string(&a[3]).unwrap().lines().map(|l| u64::from_str_radix(l, 16).unwrap()).collect();
    let maxply: u32 = a[4].parse().unwrap(); let limit: u64 = a[5].parse().unwrap();
    let mut samples = vec![];
    for (gi, &b0) in bank.iter().enumerate() {
        let s = Search::new(&net, &t); let mut rng = Rng(gi as u64 * 7919 + 1); let mut b = b0;
        for k in 0..4000 { let Some((x, _, _)) = s.choose(b, 1) else { break }; b = spawn(x, &mut rng); if k % 25 == 0 { samples.push(b); } }
    }
    let rows: Vec<String> = samples.par_iter().map(|&b| {
        let s = Search::new(&net, &t); let mut out = format!("{},{}", count_empty(b), 16 - count_empty(b));
        let mut prev = 0;
        for ply in 2..=maxply {
            if prev > limit { out += ",-"; continue; }
            Search::clear_cache(); LEAVES.with(|c| c.set(0)); let _ = s.choose(b, ply);
            prev = LEAVES.with(|c| c.get()); out += &format!(",{prev}");
        }
        out
    }).collect();
    println!("empty,tiles,{}", (2..=maxply).map(|p| format!("ply{p}")).collect::<Vec<_>>().join(","));
    for r in rows { println!("{r}"); }
}
