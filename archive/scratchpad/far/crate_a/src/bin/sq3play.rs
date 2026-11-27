//! Plays a sliding squeeze policy file (src/sqpol.rs) in the real game.
//!   sq3play selftest POLICY G GAMES [safe]     the pure game with placeholder tiles: the win rate must equal the solver's start value
//!   sq3play collapsetest N                     Proposition 29 on N random safe goal boards
//!   sq3play WEIGHTS NET POLICIES TOPS GAMES SEED PLY   two arms from the same seeds: the network alone, and the policies deciding inside
//!       their regions. POLICIES and TOPS are comma lists (one file per level, G = TOP - 5). After a safe goal tile the six forced moves are played.
use g2048::{board::*, net::Net, search::Search, sqpol::{SlidePol, collapse_move, safe_goal}};
use rayon::prelude::*;
fn nib(b: u64, c: usize) -> u64 { (b >> (4 * c)) & 0xF }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    if a[1] == "selftest" {
        let g: u64 = a[3].parse().unwrap(); let games: u64 = a[4].parse().unwrap(); let safe = a.len() > 5 && a[5] == "safe";
        let mut pol = SlidePol::new(g, [15, 14, 13, 12], 11, 10, &a[2]);
        if a.len() > 6 {
            // values file: the mean value of the first states must equal the win rate, and the value of a state must equal
            // the value of the afterstate of its stored move (up to the 1/255 rounding)
            pol = pol.with_values(&a[6]);
            let r: Vec<(f64, f64, u64)> = (0..games.min(20000)).into_par_iter().map(|gi| {
                let mut rng = Rng(0x1234_5678 ^ (gi * 0x9E3779B97F4A7C15));
                let sp = |b: u64, rng: &mut Rng| { let e: Vec<usize> = (4..16).filter(|&c| nib(b, c) == 0).collect(); let c = e[rng.below(e.len() as u32) as usize]; b | (if rng.below(10) == 0 { 2u64 } else { 1 }) << (4 * c) };
                let start0 = 15u64 | 14 << 4 | 13 << 8 | 12 << 12 | 11 << 16 | 10 << 20;
                let mut b = sp(start0, &mut rng); let v0 = pol.value_at(b, 11, 10).unwrap() as f64; let mut worst = 0.0f64; let mut n = 0;
                loop {
                    let d = pol.lookup(b).unwrap(); let y = t.mv(b, d).0;
                    if y == b || y & 0xFFFF != pol.top { break; }
                    if (4..16).filter(|&c| nib(y, c) >= g).count() >= 3 { break; }
                    let Some(q) = pol.after_at(y, 11, 10) else { break };
                    worst = worst.max((q as f64 - pol.value_at(b, 11, 10).unwrap() as f64).abs()); n += 1;
                    b = sp(y, &mut rng);
                }
                (v0, worst, n) }).collect();
            println!("values file: mean value of the first state {:.5}, largest gap between a state and the afterstate of its stored move {:.5} over {} moves",
                r.iter().map(|x| x.0).sum::<f64>() / r.len() as f64, r.iter().map(|x| x.1).fold(0.0, f64::max), r.iter().map(|x| x.2).sum::<u64>());
        }
        let start = 15u64 | 14 << 4 | 13 << 8 | 12 << 12 | 11 << 16 | 10 << 20;
        let wins: u64 = (0..games).into_par_iter().map(|gi| {
            let mut rng = Rng(0x1234_5678 ^ (gi * 0x9E3779B97F4A7C15));
            let sp = |b: u64, rng: &mut Rng| { let e: Vec<usize> = (4..16).filter(|&c| nib(b, c) == 0).collect(); let c = e[rng.below(e.len() as u32) as usize]; b | (if rng.below(10) == 0 { 2u64 } else { 1 }) << (4 * c) };
            let mut b = sp(start, &mut rng);
            loop {
                let d = pol.lookup(b).unwrap(); let y = t.mv(b, d).0;
                if y == b || y & 0xFFFF != pol.top { return 0; }
                if (4..16).filter(|&c| nib(y, c) >= g).count() >= 3 { return (!safe || safe_goal(y, pol.top, 11, 10, g)) as u64; }
                if pol.place(y).is_none() { return 0; }
                b = sp(y, &mut rng);
            } }).sum();
        let p = wins as f64 / games as f64;
        println!("G = {g}: policy played {games} times from an empty region, win rate {:.5} (se {:.5})", p, (p * (1.0 - p) / games as f64).sqrt());
        return;
    }
    if a[1] == "collapsetest" {
        let n: u64 = a[2].parse().unwrap(); let (top, g) = (14u64, 9u64);
        // the patterns as (cell, tile) triples; A, B, G and A, G, B are the same board
        let pats: [[(usize, u64); 3]; 5] = [[(5, 10), (6, 9), (7, 9)], [(6, 10), (7, 9), (11, 9)], [(7, 10), (6, 9), (5, 9)], [(7, 10), (6, 9), (10, 9)], [(7, 10), (5, 9), (6, 9)]];
        let bad: u64 = (0..n).into_par_iter().map(|i| {
            let mut rng = Rng(0xABCDEF ^ (i * 0x9E3779B97F4A7C15));
            let mut b = top | (top - 1) << 4 | (top - 2) << 8 | (top - 3) << 12;
            for c in 4..16 { b |= (rng.below(g as u32) as u64) << (4 * c); }
            for &(c, e) in &pats[(i % 5) as usize] { b = (b & !(0xFu64 << (4 * c))) | e << (4 * c); }
            if !safe_goal(b, b & 0xFFFF, 10, 9, 9) { return 1; }
            for k in 0..6 {
                if count_empty(b) > 0 { b = spawn(b, &mut rng); }
                let (y, e) = collapse_move(&t, b, k, 9, g);
                if e != g + 1 + k { return 1; }
                b = y;
            }
            (max_exp(b) != 15) as u64 }).sum();
        println!("{n} random safe goal boards, the six scripted moves with real spawns: {bad} failures");
        return;
    }
    let net = Net::load(&a[1], &a[2]);
    let tops: Vec<u64> = a[4].split(',').map(|x| x.parse().unwrap()).collect(); let files: Vec<&str> = a[3].split(',').collect(); assert_eq!(tops.len(), files.len());
    let games: u64 = a[5].parse().unwrap(); let seed: u64 = a[6].parse().unwrap(); let ply: u32 = a[7].parse().unwrap();
    let pols: Vec<SlidePol> = tops.iter().zip(&files).map(|(&top, f)| SlidePol::new(top - 5, [top, top - 1, top - 2, top - 3], top - 4, top - 5, f)).collect();
    let nl = pols.len();
    #[derive(Clone, Default)] struct Lv { entered: bool, snake: bool, moves: u32, differ: u32, unusable: u32, goals: u32, safe: u32, done: u32 }
    // per game: largest tile of the network alone, largest tile with the policies, and the counts of each level
    let res: Vec<(u32, u32, Vec<Lv>)> = (0..games).into_par_iter().map(|gi| {
        let s = Search::new(&net, &t);
        let mut out = (0u32, 0u32, vec![Lv::default(); nl]);
        for arm in 0..2 {
            Search::clear_cache();
            let mut rng = Rng(seed ^ (gi * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng); let mut coll = 0; let mut cl = 0;
            loop {
                let mut x = None;
                if coll > 0 {
                    let g = pols[cl].g; x = Some(collapse_move(&t, b, 6 - coll, g, g).0); coll -= 1;
                    if coll == 0 && nib(x.unwrap(), 0) == pols[cl].g + 6 { out.2[cl].done += 1; }
                } else if arm == 1 { for (li, pol) in pols.iter().enumerate() { if let Some(y) = pol.orient(b) {
                    let lv = &mut out.2[li];
                    if !lv.entered { lv.entered = true; let col = |e: u64| (4..8).find(|&c| nib(y, c) == e).unwrap(); lv.snake = col(pol.wb) < col(pol.wa); }
                    let d = pol.lookup(y).unwrap(); let z = t.mv(y, d).0;
                    // usable: the move changes the board, keeps the top row and keeps the walls in the second row (or makes the goal tile)
                    let goal = (4..16).filter(|&c| nib(z, c) >= pol.g).count() >= 3;
                    if z != y && z & 0xFFFF == pol.top && (goal || pol.place(z).is_some()) {
                        lv.moves += 1; if s.choose(y, ply).map(|c| c.0) != Some(z) { lv.differ += 1; }
                        if goal { lv.goals += 1; if pol.safe_goal(z) { coll = 6; cl = li; lv.safe += 1; } }
                        x = Some(z);
                    } else { lv.unusable += 1; }
                    break;
                } } }
                if x.is_none() { x = s.choose(b, ply).map(|c| c.0); }
                let Some(x) = x else { break };
                if max_exp(x) >= 15 { b = x; break; }
                b = spawn(x, &mut rng);
            }
            if arm == 0 { out.0 = max_exp(b); } else { out.1 = max_exp(b); }
        }
        out
    }).collect();
    let n = res.len() as f64;
    for e in [13u32, 14, 15] {
        let pa = res.iter().filter(|r| r.0 >= e).count(); let pb = res.iter().filter(|r| r.1 >= e).count();
        let lost = res.iter().filter(|r| r.0 >= e && r.1 < e).count(); let gained = res.iter().filter(|r| r.0 < e && r.1 >= e).count();
        let (k, m) = (lost.min(gained) as u64, (lost + gained) as u64);
        let mut p = 0.0f64; let mut c = 1.0f64; for j in 0..=k { p += c; c = c * (m - j) as f64 / (j + 1) as f64; } let p = (2.0 * p / 2f64.powi(m as i32)).min(1.0);
        println!("{games} games at {ply}-ply, {}: network alone {:.2}%, with the sliding policies {:.2}% (lost {lost}, gained {gained}, sign test p = {p:.4})", 1u32 << e, pa as f64 / n * 100.0, pb as f64 / n * 100.0);
    }
    for (li, &top) in tops.iter().enumerate() {
        let ent: Vec<&Lv> = res.iter().map(|r| &r.2[li]).filter(|l| l.entered).collect(); let e = ent.len().max(1) as f64;
        let tm: u64 = ent.iter().map(|l| l.moves as u64).sum();
        println!("level {} (top row {} to {}): {:.1}% of games enter; per entering game {:.0} policy moves, {:.1}% differ from the {ply}-ply move, {:.2} boards where the stored move is not usable; games with a goal tile {:.1}%, with a safe goal tile {:.1}%, with the collapse done {:.1}%",
            top, 1u32 << top, 1u32 << (top - 3), ent.len() as f64 / n * 100.0, tm as f64 / e, ent.iter().map(|l| l.differ as u64).sum::<u64>() as f64 / tm.max(1) as f64 * 100.0,
            ent.iter().map(|l| l.unusable as f64).sum::<f64>() / e, ent.iter().filter(|l| l.goals > 0).count() as f64 / e * 100.0, ent.iter().filter(|l| l.safe > 0).count() as f64 / e * 100.0, ent.iter().filter(|l| l.done > 0).count() as f64 / e * 100.0);
        for (name, sn) in [("second row in the order of the top row (A left of B)", false), ("snake order (B left of A)", true)] {
            let v: Vec<&&Lv> = ent.iter().filter(|l| l.snake == sn).collect(); let k = v.len().max(1) as f64;
            println!("    first entry with the {name}: {:.1}% of entering games; safe goal tile {:.1}%, collapse done {:.1}%", v.len() as f64 / e * 100.0,
                v.iter().filter(|l| l.safe > 0).count() as f64 / k * 100.0, v.iter().filter(|l| l.done > 0).count() as f64 / k * 100.0);
        }
    }
}
