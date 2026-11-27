//! repr_tracecov TABLE KEYS[,KEYS...] TRACE... (data agent 2026-11-25): real-play coverage of a reach cut, from traced games.
//! TRACE: u64 pairs (board to move, afterstate), games split by a 0 word. CLOS_FIRST = the tables the player asks before TABLE.
//! For every board to move that TABLE locates and that is not won: the kind as in repr_closurec (an earlier table advises,
//! TABLE advises = a decision, free). Prints the decisions, the share whose canonical board each key file holds, and how
//! often the player's move is the network's greedy move inside the allowed set (CLOS_NET, f94 layout env), by set size.
//! CLOS_SKIP = k:th: skip the games whose arrival index (the games that reach tile sum th, in file order) is 0 mod k.
use g2048::{blku::{UMask, doubled_t}, blkt::fsym, board::Tables};
fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let um = UMask::open(&a[1]); let t = Tables::new(); let (dup, target) = (um.t.dup, um.t.target);
    let first: Vec<UMask> = std::env::var("CLOS_FIRST").ok().map_or(Vec::new(), |v| v.split(',').filter(|x| !x.is_empty()).map(UMask::open).collect());
    let keys: Vec<Vec<u64>> = a[2].split(',').map(|f| { let k: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); assert!(k.windows(2).all(|w| w[0] < w[1])); k }).collect();
    let net = std::env::var("CLOS_NET").ok().map(|p| g2048::net::Net::load_from_sum(&p, "8x6", 31744).0);
    let skip: Option<(usize, u64)> = std::env::var("CLOS_SKIP").ok().map(|v| { let (k, th) = v.split_once(':').unwrap(); (k.parse().unwrap(), th.parse().unwrap()) });
    let greedy = |b: u64, allowed: &[usize]| -> Option<u64> { let nt = net.as_ref()?; allowed.iter().map(|&d| { let (af, r) = t.mv(b, d); (af, r as f32 + nt.v(af)) })
        .fold(None, |best: Option<(u64, f32)>, x| match best { Some(y) if y.1 >= x.1 => Some(y), _ => Some(x) }).map(|x| x.0) };
    let (mut games, mut arr_i, mut skipped) = (0u64, 0usize, 0u64);
    let mut dec = 0u64; let mut held = vec![0u64; keys.len()]; let mut kinds = [0u64; 3]; // earlier, decision, free
    let mut agree = [[0u64; 2]; 5]; let mut agree_free = [0u64; 2]; let mut agree_first = [0u64; 2]; let mut inset = [0u64; 2];
    for f in &a[3..] { let d: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut i = 0; while i < d.len() { let st = i; while i < d.len() && d[i] != 0 { i += 1; } let g = &d[st..i]; i += 1; if g.len() < 2 { continue; } games += 1;
            if let Some((k, th)) = skip { if g.chunks_exact(2).any(|p| tsum(p[0]) >= th) { let ai = arr_i; arr_i += 1; if ai % k == 0 { skipped += 1; continue; } } }
            for p in g.chunks_exact(2) { let (b, af) = (p[0], p[1]);
                if (0..16).any(|i| (b >> (4 * i)) & 15 == target) || (dup > 0 && doubled_t(b, dup, target)) || um.t.locate(b).is_none() { continue; }
                let chosen = (0..4).find(|&dd| t.mv(b, dd).0 == af && af != b);
                let mut done = false;
                for fm in &first { if let Some(adv) = fm.advise(b, |dd| t.mv(b, dd).0) { kinds[0] += 1; let al: Vec<usize> = (0..4).filter(|&dd| adv[dd]).collect();
                    if al.len() > 1 { if let Some(gm) = greedy(b, &al) { agree_first[0] += 1; if gm == af { agree_first[1] += 1; } } } done = true; break; } }
                if done { continue; }
                if let Some(adv) = um.advise(b, |dd| t.mv(b, dd).0) { kinds[1] += 1; dec += 1; let c = canon(b); for (ki, k) in keys.iter().enumerate() { if k.binary_search(&c).is_ok() { held[ki] += 1; } }
                    let al: Vec<usize> = (0..4).filter(|&dd| adv[dd]).collect(); inset[0] += 1; if chosen.map_or(false, |x| adv[x]) { inset[1] += 1; }
                    if let Some(gm) = greedy(b, &al) { agree[al.len()][0] += 1; if gm == af { agree[al.len()][1] += 1; } } }
                else { let al: Vec<usize> = (0..4).filter(|&dd| t.mv(b, dd).0 != b).collect(); if al.is_empty() { continue; } kinds[2] += 1;
                    if al.len() > 1 { if let Some(gm) = greedy(b, &al) { agree_free[0] += 1; if gm == af { agree_free[1] += 1; } } } } } } }
    let pc = |x: [u64; 2]| if x[0] == 0 { 0.0 } else { 100.0 * x[1] as f64 / x[0] as f64 };
    println!("{games} games ({skipped} skipped); boards TABLE locates: earlier table advises {}, TABLE advises {} (decisions), free {}", kinds[0], kinds[1], kinds[2]);
    for (ki, h) in held.iter().enumerate() { println!("key file {ki} ({} keys): holds {h} of {dec} decisions, {:.4}%, {:.3} not held a game", keys[ki].len(), 100.0 * *h as f64 / dec as f64, (dec - h) as f64 / (games - skipped) as f64); }
    println!("player's move inside TABLE's set: {:.3}% of decisions", pc(inset));
    for n in 1..5 { if agree[n][0] > 0 { println!("decisions with {n} allowed moves: {} boards, player = network greedy inside the set {:.2}%", agree[n][0], pc(agree[n])); } }
    println!("free boards with 2+ moves: player = network greedy {:.2}% of {}; earlier tables with 2+ allowed: {:.2}% of {}", pc(agree_free), agree_free[0], pc(agree_first), agree_first[0]);
}
