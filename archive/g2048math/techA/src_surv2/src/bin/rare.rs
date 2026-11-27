//! How much of what the late network reads sits on rarely trained weights (MATH.md Lemma 17). Plays greedy games,
//! counts the hits of every late-stage weight over the late afterstates (the training distribution of the late
//! stage), then reports the share of reads by hit count. Good-Turing: the share of reads on weights seen once in a
//! sample estimates the share of reads on weights that an equal sample would not have seen at all.
//! rare WEIGHTS NET GAMES SEED
use g2048::{board::*, net::{Net, syms}, search::Search};
use rayon::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
fn half(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; if e == 0 { 0 } else { 1u64 << (e - 1) } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap();
    let np = net.pats.len(); let n = np << net.sh;
    let cnt: Vec<AtomicU32> = (0..n).map(|_| AtomicU32::new(0)).collect();
    // late afterstates of every game, with the window flag (h in the last 10% below the next power of two)
    // second field of each row: 0 = chosen afterstate, 1 = legal afterstate that greedy play did not choose
    let all: Vec<(u64, bool, u8)> = (0..games).into_par_iter().flat_map(|g| {
        let s = Search::new(&net, &t); let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng);
        let mut out = vec![];
        while let Some((x, _, _)) = s.choose(b, 1) {
            if max_exp(x) == 14 {
                let h = half(x); let w = h as f64 >= 0.9 * (h + 1).next_power_of_two() as f64; out.push((x, w, 0u8));
                for d in 0..4 { let (y, _) = t.mv(b, d); if y != b && y != x && max_exp(y) == 14 { out.push((y, w, 1u8)); } }
            }
            if max_exp(x) >= 15 { break; }
            b = spawn(x, &mut rng);
        }
        out
    }).collect();
    let pos: Vec<(u64, bool)> = all.iter().filter(|r| r.2 == 0).map(|r| (r.0, r.1)).collect();
    let alt: Vec<u64> = all.iter().filter(|r| r.2 == 1).map(|r| r.0).collect();
    pos.par_iter().for_each(|&(x, _)| for y in syms(x) { for p in 0..np { cnt[(p << net.sh) | net.index(y, p)].fetch_add(1, Relaxed); } });
    let total = pos.len() as f64 * 8.0 * np as f64;
    let distinct = cnt.iter().filter(|c| c.load(Relaxed) > 0).count();
    println!("{games} games, {} late afterstates (16384 on the board, before 32768), {:.3e} reads, {} distinct weights of {}", pos.len(), total, distinct, n);
    let edges = [1u32, 2, 4, 8, 16, 64, 256, 1024, 4096, u32::MAX];
    println!("{:<14} {:>12} {:>10} {:>14} {:>22}", "hits in sample", "weights", "% of reads", "% in window", "% of reads, not chosen");
    let share = |list: &Vec<u64>, lo: u32, hi: u32| -> f64 { let k: u64 = list.par_iter().map(|&x| { let mut k = 0u64; for y in syms(x) { for p in 0..np { let v = cnt[(p << net.sh) | net.index(y, p)].load(Relaxed); if v >= lo && v < hi { k += 1; } } } k }).sum(); k as f64 / (list.len() as f64 * 8.0 * np as f64) * 100.0 };
    println!("{:<14} {:>12} {:>10} {:>14} {:>21.2}%", "0", n - distinct, "", "", share(&alt, 0, 1));
    let wpos: Vec<&(u64, bool)> = pos.iter().filter(|p| p.1).collect();
    let mut lo = 1u32;
    for &hi in &edges[1..] {
        let nw = cnt.iter().filter(|c| { let v = c.load(Relaxed); v >= lo && v < hi }).count();
        let reads: u64 = cnt.iter().map(|c| c.load(Relaxed)).filter(|&v| v >= lo && v < hi).map(|v| v as u64).sum();
        let wr: u64 = wpos.par_iter().map(|&&(x, _)| { let mut k = 0u64; for y in syms(x) { for p in 0..np { let v = cnt[(p << net.sh) | net.index(y, p)].load(Relaxed); if v >= lo && v < hi { k += 1; } } } k }).sum();
        let name = if hi == u32::MAX { format!("{lo}+") } else if hi == lo + 1 { format!("{lo}") } else { format!("{lo}-{}", hi - 1) };
        println!("{:<14} {:>12} {:>9.2}% {:>13.2}% {:>21.2}%", name, nw, reads as f64 / total * 100.0, wr as f64 / (wpos.len() as f64 * 8.0 * np as f64) * 100.0, share(&alt, lo, hi));
        lo = hi;
    }
    // per position: how many of its 64 reads are on weights with fewer than 4 hits in the sample
    let mut k4: Vec<u32> = pos.par_iter().map(|&(x, _)| { let mut k = 0; for y in syms(x) { for p in 0..np { if cnt[(p << net.sh) | net.index(y, p)].load(Relaxed) < 4 { k += 1; } } } k }).collect();
    k4.sort();
    let mut a4: Vec<u32> = alt.par_iter().map(|&x| { let mut k = 0; for y in syms(x) { for p in 0..np { if cnt[(p << net.sh) | net.index(y, p)].load(Relaxed) < 4 { k += 1; } } } k }).collect();
    a4.sort();
    println!("{} afterstates not chosen: reads on weights with under 4 hits: mean {:.1}, median {}, 90th percentile {}, 99th {}", alt.len(), a4.iter().sum::<u32>() as f64 / a4.len() as f64, a4[a4.len() / 2], a4[a4.len() * 9 / 10], a4[a4.len() * 99 / 100]);
    println!("reads on weights with under 4 hits, per position (of {}): median {}, 90th percentile {}, 99th {}", 8 * np, k4[k4.len() / 2], k4[k4.len() * 9 / 10], k4[k4.len() * 99 / 100]);
    // weights still exactly at the optimistic init (5000 = 320k / 64): how much do the three kinds of positions read them,
    // and what is the mean weight on trained reads? Leaves = every afterstate one spawn and one move below a chosen afterstate.
    let init = 5000.0f32;
    let stat = |list: &Vec<u64>| -> (f64, f64, f64) {
        let (k, sum_tr, any): (u64, f64, u64) = list.par_iter().map(|&x| { let base = net.stage_base(x); let mut k = 0u64; let mut st = 0.0f64;
            for y in syms(x) { for p in 0..np { let w = net.w[base + ((p << net.sh) | net.index(y, p))]; if w == init { k += 1; } else { st += w as f64; } } }
            (k, st, (k > 0) as u64) }).reduce(|| (0, 0.0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
        let reads = list.len() as f64 * 8.0 * np as f64;
        (k as f64 / reads * 100.0, sum_tr / (reads - k as f64), any as f64 / list.len() as f64 * 100.0)
    };
    let chosen: Vec<u64> = pos.iter().map(|p| p.0).collect();
    let leaves: Vec<u64> = chosen.par_iter().step_by(50).flat_map(|&x| { let mut out = vec![];
        for c in 0..16 { if (x >> (4 * c)) & 0xF != 0 { continue; } for tile in 1..=2u64 { let b = x | (tile << (4 * c));
            for d in 0..4 { let (y, _) = t.mv(b, d); if y != b && max_exp(y) == 14 { out.push(y); } } } }
        out }).collect();
    for (name, list) in [("chosen", &chosen), ("not chosen", &alt), ("2-ply leaves", &leaves)] {
        let (p, m, anyp) = stat(list);
        println!("{:<13} n {:>9}: reads on weights still at the init {:>6.2}%, positions with at least one {:>6.2}%, mean trained weight {:>7.1}", name, list.len(), p, anyp, m);
    }
}
