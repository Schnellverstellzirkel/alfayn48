//! lossfind NET ARCH TRACE OUT CLASS NGAMES K OFFSETS SEED (techniques agent A, 2026-11-24, user via coordinator: study failures one by one).
//! TRACE/OUT: a traced luck run (b x b x ... 0 per game, games in OUT's order; OUT column 1 = won). CLASS last = lost games whose death
//! board has tile sum >= 31744, mid = 16384 to 31743. For the first NGAMES such games, the boards to move k moves before the death for
//! k in OFFSETS (comma list): every legal move gets K paired rollouts (rollout i uses the same spawn stream for every move) with rung 3
//! (4-ply, 5-ply at two or fewer empty cells, cprob 0.05), won when a 32768 is made. Prints per board the win rate of every move, the
//! played move (*), and best minus played with its paired se.
use g2048::{board::*, net::Net, search::Search}; use rayon::prelude::*;
fn mix(x: u64) -> u64 { let mut x = x.wrapping_add(0x9E3779B97F4A7C15); x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB); x ^ (x >> 31) }
fn has15(b: u64) -> bool { (0..16).any(|i| (b >> (4 * i)) & 15 >= 15) }
fn roll(s: &Search, x: u64, seed: u64) -> bool { if has15(x) { return true; } let mut rng = Rng(seed); let mut b = spawn(x, &mut rng);
    loop { let ply = if count_empty(b) <= 2 { 5 } else { 4 }; match s.choose(b, ply) { Some((y, _, _)) => { if has15(y) { return true; } b = spawn(y, &mut rng); }, None => return false } } }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let d: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let won: Vec<bool> = std::fs::read_to_string(&a[4]).unwrap().lines().map(|l| l.starts_with('1')).collect();
    let class = a[5].clone(); let ng: usize = a[6].parse().unwrap(); let k: u64 = a[7].parse().unwrap(); let offs: Vec<usize> = a[8].split(',').map(|x| x.parse().unwrap()).collect(); let seed: u64 = a[9].parse().unwrap();
    // LOSS_GAMES=g,g,...: take these trace games (any class, NGAMES ignored). LOSS_BOARDS=HEX:M,HEX:M,...: skip the trace and
    // roll out these boards (M in LRUD marks the played move, - for none); they print as game = list index, k 0.
    let gsel: Option<Vec<usize>> = std::env::var("LOSS_GAMES").ok().map(|s| s.split(',').map(|x| x.parse().unwrap()).collect());
    let bsel: Option<Vec<(u64, Option<usize>)>> = std::env::var("LOSS_BOARDS").ok().map(|s| s.split(',').map(|x| { let mut p = x.split(':');
        let h = u64::from_str_radix(p.next().unwrap(), 16).unwrap(); let m = p.next().and_then(|c| "LRUD".find(c)); (h, m) }).collect());
    let mut games: Vec<(usize, Vec<u64>)> = vec![]; let mut s0 = 0; let mut gi = 0;
    for e in 0..d.len() { if d[e] != 0 { continue; } let g = &d[s0..e]; s0 = e + 1; let w = won.get(gi).copied().unwrap_or(true); gi += 1;
        if w || g.is_empty() { continue; } let boards: Vec<u64> = g.iter().step_by(2).copied().collect(); let last = *boards.last().unwrap();
        if has15(last) { eprintln!("game {}: marked lost but holds a 32768: the trace order does not match OUT", gi - 1); std::process::exit(3); }
        let sl = g2048::blku::tile_sum(last); let ok = if class == "last" { sl >= 31744 } else { sl >= 16384 && sl < 31744 && max_exp(last) >= 14 };
        let ok = match &gsel { Some(gs) => gs.contains(&(gi - 1)), None => ok && games.len() < ng }; if ok && bsel.is_none() { games.push((gi - 1, g.to_vec())); } }
    println!("lossfind: {} games in the trace ({} in OUT), {} lost games of class {class} taken, K {k}, offsets {:?}", gi, won.len(), games.len(), offs);
    let mut jobs: Vec<(usize, usize, u64, u64)> = games.iter().flat_map(|(g, w)| { let nb = (w.len() + 1) / 2; offs.iter().filter(|&&o| o < nb).map(move |&o| { let i = 2 * (nb - 1 - o); (*g, o, w[i], if i + 1 < w.len() { w[i + 1] } else { 0 }) }).collect::<Vec<_>>() }).collect();
    if let Some(bs) = &bsel { jobs = bs.iter().enumerate().map(|(i, &(h, m))| (i, 0, h, m.map(|d| t.mv(h, d).0).unwrap_or(0))).collect(); }
    let out: Vec<String> = jobs.par_iter().map(|&(g, o, b, x)| { let mut s = Search::new(&net, &t); s.cprob = 0.05;
        let mv: Vec<(usize, u64)> = (0..4).filter_map(|dd| { let z = t.mv(b, dd).0; if z != b { Some((dd, z)) } else { None } }).collect();
        let r: Vec<Vec<bool>> = mv.iter().map(|&(_, z)| (0..k).map(|i| roll(&s, z, mix(seed ^ (g as u64) << 20 ^ (o as u64) << 8 ^ i))).collect()).collect();
        let rate = |v: &Vec<bool>| v.iter().filter(|&&w| w).count() as f64 / k as f64; let pi = mv.iter().position(|m| m.1 == x);
        let bi = (0..mv.len()).max_by(|&i, &j| rate(&r[i]).partial_cmp(&rate(&r[j])).unwrap()).unwrap();
        let mut l = format!("game {g} k {o} {:016x} sum {} |", b, g2048::blku::tile_sum(b)); for (q, m) in mv.iter().enumerate() { l += &format!(" {}{} {:.3}", "LRUD".as_bytes()[m.0] as char, if Some(q) == pi { "*" } else { "" }, rate(&r[q])); }
        if let Some(p) = pi { let dif: Vec<f64> = (0..k as usize).map(|i| r[bi][i] as i32 as f64 - r[p][i] as i32 as f64).collect(); let m = dif.iter().sum::<f64>() / k as f64;
            let v = dif.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (k as f64 - 1.0).max(1.0); l += &format!(" | best {} minus played {:+.3} +- {:.3}", "LRUD".as_bytes()[mv[bi].0] as char, m, (v / k as f64).sqrt()); }
        println!("{l}"); l }).collect();
    println!("lossfind: {} boards done", out.len());
}
