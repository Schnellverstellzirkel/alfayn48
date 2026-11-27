//! r3chk NET ARCH TRACE G KHI KLO HEX MOVE SEEDS NSHOW (techniques agent A, 2026-11-24, failure study check).
//! Part 1: for game G of the trace, boards KHI down to KLO moves before the death: rung 3's move (4-ply, 5-ply at two or fewer
//! empty cells, cprob 0.05) against the move played. Part 2: from board HEX after MOVE (LRUD), one rung-3 rollout per seed
//! (comma list, same spawn stream as lossfind uses for its rollout index i when seed = mix(...)) printing the first NSHOW boards
//! with the move chosen, and the result of every seed.
use g2048::{board::*, net::Net, search::Search};
fn has15(b: u64) -> bool { (0..16).any(|i| (b >> (4 * i)) & 15 >= 15) }
fn row(b: u64) -> String { (0..4).map(|r| (0..4).map(|c| { let e = (b >> (4 * (4 * r + c))) & 15; if e == 0 { ".".to_string() } else { (1u64 << e).to_string() } }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ") }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let d: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let g: usize = a[4].parse().unwrap(); let khi: usize = a[5].parse().unwrap(); let klo: usize = a[6].parse().unwrap();
    let hb = u64::from_str_radix(&a[7], 16).unwrap(); let mvd = "LRUD".find(&a[8]).unwrap(); let seeds: Vec<u64> = a[9].split(',').map(|x| x.parse().unwrap()).collect(); let nshow: usize = a[10].parse().unwrap();
    let mut s = Search::new(&net, &t); s.cprob = 0.05; let ply = |b: u64| if count_empty(b) <= 2 { 5 } else { 4 };
    let mut gi = 0; let mut s0 = 0; let mut w: Vec<u64> = vec![];
    for e in 0..d.len() { if d[e] != 0 { continue; } if gi == g { w = d[s0..e].to_vec(); break; } gi += 1; s0 = e + 1; }
    let nb = (w.len() + 1) / 2; let name = |b: u64, x: u64| (0..4).find(|&dd| t.mv(b, dd).0 == x).map(|dd| "LRUD".as_bytes()[dd] as char).unwrap_or('-');
    let mut agree = 0; let mut tot = 0;
    for k in (klo..=khi).rev() { if k >= nb { continue; } let i = 2 * (nb - 1 - k); let b = w[i]; let x = if i + 1 < w.len() { w[i + 1] } else { 0 }; if x == 0 { continue; }
        let r = s.choose(b, ply(b)).map(|(y, _, _)| name(b, y)).unwrap_or('-'); let p = name(b, x); tot += 1; if r == p { agree += 1; }
        println!("k {k:4} {:016x} played {p} rung3 {r}{} | {}", b, if r != p { "  <-- differs" } else { "" }, row(b)); }
    println!("part 1: rung 3 agrees with the played move on {agree} of {tot} boards");
    let z = t.mv(hb, mvd).0; assert!(z != hb, "MOVE is not legal on HEX");
    for &sd in &seeds { let mut rng = Rng(sd); let mut b = spawn(z, &mut rng); let mut n = 0; let res;
        loop { if n < nshow { print!("seed {sd} move {n:3} {:016x} | {}", b, row(b)); }
            match s.choose(b, ply(b)) { Some((y, _, _)) => { if n < nshow { println!("  -> {}", name(b, y)); } if has15(y) { res = "won"; break; } b = spawn(y, &mut rng); n += 1; }, None => { if n < nshow { println!("  dead"); } res = "lost"; break; } } }
        println!("seed {sd}: {res} after {n} moves, final sum {}", g2048::blku::tile_sum(b)); }
}
