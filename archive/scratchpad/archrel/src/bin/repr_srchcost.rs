//! repr_srchcost FILE PLY CPROB (data agent 2026-11-25): one-core cost of the CPU search (Search::choose with f94, probability pruning
//! at CPROB; lines 'msplay TABLE GAME MOVE SUM BOARD MASK INSET' are also read, and then the share of boards where the search's move
//! being in MASK agrees with INSET (the live player's fallback) is printed; PLY 0 = the live rung-4 rule: 6-ply at 0 or 1 empty cells, 5-ply at 2, else 4) on real boards, one hex board per line (first hex field of 16 digits). Sizing of the uni6x residual store.
use g2048::{board::Tables, search::Search};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    let net = g2048::net::Net::load_from_sum(&std::env::var("CLOS_NET").expect("CLOS_NET"), "8x6", 30720).0;
    let txt = std::fs::read_to_string(&a[1]).unwrap();
    let bs: Vec<u64> = txt.lines().filter_map(|l| l.split_whitespace().find(|w| w.len() == 16).and_then(|w| u64::from_str_radix(w, 16).ok())).collect();
    let mi: Vec<Option<(u8, u8)>> = txt.lines().filter(|l| l.split_whitespace().any(|w| w.len() == 16)).map(|l| { let p: Vec<&str> = l.split_whitespace().collect(); if p.len() == 8 && p[0] == "msplay" { Some((p[6].parse().unwrap(), p[7].parse().unwrap())) } else { None } }).collect();
    let (mut agree, mut nmi, mut both0) = (0usize, 0usize, 0usize);
    let ply: u32 = a[2].parse().unwrap(); let mut s = Search::new(&net, &t); s.cprob = a[3].parse().unwrap();
    let mut ms: Vec<f64> = Vec::new(); let t0 = std::time::Instant::now();
    for &b in &bs { let t1 = std::time::Instant::now(); let ne = (0..16).filter(|&c| (b >> (4 * c)) & 15 == 0).count(); let p = if ply > 0 { ply } else if ne <= 1 { 6 } else if ne == 2 { 5 } else { 4 }; let r = s.choose(b, p); if let (Some((_, _, d)), Some((m, ins))) = (r, mi[ms.len()]) { nmi += 1; let inm = (m >> d & 1) as u8; agree += (inm == ins) as usize; both0 += (inm == 0 && ins == 0) as usize; } ms.push(t1.elapsed().as_secs_f64() * 1e3); }
    if nmi > 0 { println!("{nmi} msplay boards: the search's move in MASK agrees with INSET on {agree} ({:.2}%); both out of the set on {both0}", 100.0 * agree as f64 / nmi as f64); }
    let tot = t0.elapsed().as_secs_f64(); ms.sort_by(|x, y| x.partial_cmp(y).unwrap()); let q = |p: f64| ms[((ms.len() - 1) as f64 * p) as usize];
    println!("{} boards, ply {ply} cprob {}: mean {:.2} ms a board, median {:.2}, p90 {:.2}, max {:.2}; {tot:.1} s", bs.len(), s.cprob, tot * 1e3 / bs.len() as f64, q(0.5), q(0.9), q(1.0));
}
