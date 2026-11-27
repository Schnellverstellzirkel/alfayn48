//! Paired evaluation with common random numbers.
//! Every method plays game i with the same tile-spawn random stream, so outcomes are paired per game.
//! Usage:
//!   eval WEIGHTS NET GAMES SEED METHODS [--bank FILE] [--out CSV]
//!     METHODS: comma list of plies (NsM: M plies in the squeeze window, NeE_P: P plies with at most E empty cells), a "d" suffix adds tile downgrading, e.g. 1,2,3,3d
//!     --gpu: evaluate the last chance layer of deep searches on the GPU
//!     --bank FILE: start every game from the boards in FILE (hex, one per line, game i uses line i mod n)
//!   eval WEIGHTS NET GAMES SEED --make-bank FILE   (greedy games; records the board when a 16384 first appears)
use g2048::{board::*, gpuleaf::GpuLeaf, net::Net, search::Search};
use rayon::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

fn seed_of(base: u64, i: u64) -> u64 { (base ^ i.wrapping_mul(0x9E3779B97F4A7C15)).wrapping_mul(0xBF58476D1CE4E5B9) ^ 0x94D049BB133111EB }
fn wilson(k: usize, n: usize) -> (f64, f64, f64) {
    let (z, nf) = (1.96, n as f64); let p = k as f64 / nf; let d = 1.0 + z * z / nf;
    let c = (p + z * z / (2.0 * nf)) / d; let h = z * (p * (1.0 - p) / nf + z * z / (4.0 * nf * nf)).sqrt() / d;
    (p, (c - h).max(0.0), (c + h).min(1.0))
}
/// two-sided exact McNemar p-value from the discordant counts
fn mcnemar(b: usize, c: usize) -> f64 {
    let n = b + c; if n == 0 { return 1.0; }
    let k = b.min(c);
    let mut lp = vec![0.0f64; n + 1]; // log binomial(n, j) 0.5^n
    let mut acc = -(n as f64) * 2f64.ln(); lp[0] = acc;
    for j in 1..=n { acc += ((n - j + 1) as f64).ln() - (j as f64).ln(); lp[j] = acc; }
    (2.0 * (0..=k).map(|j| lp[j].exp()).sum::<f64>()).min(1.0)
}

static BANK_EXP: AtomicUsize = AtomicUsize::new(14);
struct Method { ply: u32, dg: bool, sq: u32, cp: f32, ee: u32, ep: u32, name: String }
/// squeeze window (MATH.md, corollary 3): half-sum h in the last 10% below a power of two of at least 2^12.
/// "1s3" plays 1-ply but 3-ply inside the window.
fn in_squeeze(b: u64) -> bool {
    let h: u64 = (0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; if e == 0 { 0 } else { 1u64 << (e - 1) } }).sum();
    // G2048_SQ = start of the window as a fraction of the next power of two (default 0.9)
    let f: f64 = std::env::var("G2048_SQ").ok().and_then(|v| v.parse().ok()).unwrap_or(0.9);
    let p2 = (h + 1).next_power_of_two(); p2 >= 1 << 12 && h as f64 >= f * p2 as f64 }
fn play(net: &Net, net_dg: &Net, t: &Tables, m: &Method, start: u64, seed: u64, gpu: Option<&GpuLeaf>) -> (u32, u64, u64, u64) {
    let mut s = Search::new(if m.dg { net_dg } else { net }, t); s.cprob = m.cp;
    if !m.dg { s.gpu = gpu; }
    let mut rng = Rng(seed);
    let mut b = if start == 0 { new_game(&mut rng) } else { start };
    let (mut score, mut moves, mut first) = (0u64, 0u64, 0u64);
    let bank_exp = BANK_EXP.load(Ordering::Relaxed) as u32;
    loop {
        if can_make_65536(b) { return (16, score + 65536, moves + 1, first); }   // 65536 reached
        let mut ply = if m.sq > 0 && in_squeeze(b) { m.sq } else { m.ply };
        // eE_P: search P plies on boards with at most E empty cells (MATH.md lemmas 8 and 9, cost table)
        if m.ep > 0 && count_empty(b) <= m.ee { ply = ply.max(m.ep); }
        let Some((x, r, _)) = s.choose(b, ply) else { break };
        score += r as u64; moves += 1; b = spawn(x, &mut rng);
        if first == 0 && max_exp(b) >= bank_exp { first = b; }
    }
    (max_exp(b), score, moves, first)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]);
    let mut net_dg = Net::from_weights(Vec::new().into_iter().collect::<Vec<f32>>(), &a[2]); // replaced below if needed
    let games: usize = a[3].parse().unwrap(); let base: u64 = a[4].parse().unwrap();
    let t = Tables::new();
    let flag = |f: &str| a.iter().position(|x| x == f).map(|i| a[i + 1].clone());
    // --gpu: deep searches evaluate their last chance layer on the GPU (same moves, much faster)
    let gpu = if a.iter().any(|x| x == "--gpu") { Some(GpuLeaf::start(&net, &a[2]).expect("gpu")) } else { None };
    if let Some(e) = flag("--bank-exp") { BANK_EXP.store(e.parse().unwrap(), Ordering::Relaxed); }
    if let Some(bank) = flag("--make-bank") {
        // --make-ply P: search depth of the bank games; --bank: start them from another bank
        let done = AtomicUsize::new(0);
        let ply: u32 = flag("--make-ply").map(|p| p.parse().unwrap()).unwrap_or(1);
        let m = Method { ply, dg: false, sq: 0, cp: 0.0, ee: 0, ep: 0, name: ply.to_string() };
        let src: Vec<u64> = flag("--bank").map(|f| std::fs::read_to_string(f).unwrap().lines().map(|l| u64::from_str_radix(l, 16).unwrap()).collect()).unwrap_or_default();
        let boards: Vec<u64> = (0..games).into_par_iter().map(|i| {
            let start = if src.is_empty() { 0 } else { src[i % src.len()] };
            let r = play(&net, &net, &t, &m, start, seed_of(base, i as u64), gpu.as_ref()).3;
            let n = done.fetch_add(1, Ordering::Relaxed) + 1; if n % (games / 10).max(1) == 0 { eprintln!("{n}/{games}"); } r
        }).filter(|&b| b != 0).collect();
        std::fs::write(&bank, boards.iter().map(|b| format!("{b:016x}\n")).collect::<String>()).unwrap();
        println!("bank: {} boards with a {} from {games} games at ply {ply} ({:.2}%)", boards.len(), 1u64 << BANK_EXP.load(Ordering::Relaxed), 100.0 * boards.len() as f64 / games as f64);
        return;
    }
    // method syntax: PLY [sSQUEEZE_PLY] [cK] [d]; cK = probability pruning below 10^-K
    // eE_P (before the other parts): P plies on boards with at most E empty cells, e.g. 5e1_7
    let methods: Vec<Method> = a[5].split(',').map(|s| { let core = s.trim_end_matches('d');
        let (core, ee, ep) = match core.split_once('e') { Some((x, r)) => { let (e, p) = r.split_once('_').unwrap(); (x, e.parse().unwrap(), p.parse().unwrap()) }, None => (core, 0, 0) };
        let (core, cp) = match core.split_once('c') { Some((x, k)) => (x, 10f32.powi(-k.parse::<i32>().unwrap())), None => (core, 0.0) };
        let mut it = core.split('s');
        let ply = it.next().unwrap().parse().unwrap(); let sq = it.next().map_or(0, |x| x.parse().unwrap());
        Method { ply, dg: s.ends_with('d'), sq, cp, ee, ep, name: s.into() } }).collect();
    if methods.iter().any(|m| m.dg) { net_dg = Net { w: net.w.clone(), pats: net.pats.clone(), stages: net.stages, sh: net.sh, downgrade: true, sumsplits: net.sumsplits.clone(), tight: net.tight, tmap: net.tmap.clone(), fast8: net.fast8, id: g2048::net::fresh_id(), chainband: net.chainband, split_exp: net.split_exp.clone() }; }
    let bank: Vec<u64> = flag("--bank").map(|f| std::fs::read_to_string(f).unwrap().lines().map(|l| u64::from_str_radix(l, 16).unwrap()).collect()).unwrap_or_default();
    let done = AtomicUsize::new(0); let t0 = std::time::Instant::now();
    // games outer, methods inner: every method plays game i with the same seed
    let res: Vec<Vec<(u32, u64, u64, u64)>> = (0..games).into_par_iter().map(|i| {
        let start = if bank.is_empty() { 0 } else { bank[i % bank.len()] };
        let r = methods.iter().map(|m| play(&net, &net_dg, &t, m, start, seed_of(base, i as u64), gpu.as_ref())).collect();
        let n = done.fetch_add(1, Ordering::Relaxed) + 1;
        if n % (games / 20).max(1) == 0 { eprintln!("{n}/{games} games, {:.0} s", t0.elapsed().as_secs_f64()); }
        r
    }).collect();
    if let Some(out) = flag("--out") {
        let mut s = String::from("game,method,max_exp,score,moves\n");
        for (i, r) in res.iter().enumerate() { for (m, x) in methods.iter().zip(r) { s += &format!("{i},{},{},{},{}\n", m.name, x.0, x.1, x.2); } }
        std::fs::write(out, s).unwrap();
    }
    println!("{} games{}, seed {base}", games, if bank.is_empty() { String::new() } else { format!(" from a bank of {} late boards", bank.len()) });
    for (j, m) in methods.iter().enumerate() {
        let sc: Vec<f64> = res.iter().map(|r| r[j].1 as f64).collect();
        let mean = sc.iter().sum::<f64>() / games as f64; let sd = (sc.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (games as f64 - 1.0)).sqrt();
        print!("  {:>4}: score {:>7.0} ± {:>5.0}", m.name, mean, 1.96 * sd / (games as f64).sqrt());
        for e in [14u32, 15, 16] { let k = res.iter().filter(|r| r[j].0 >= e).count(); let (p, lo, hi) = wilson(k, games);
            print!(" | {}: {:>5} = {:5.2}% [{:5.2}, {:5.2}]", 1u64 << e, k, 100.0 * p, 100.0 * lo, 100.0 * hi); }
        println!();
    }
    for i in 0..methods.len() { for j in i + 1..methods.len() {
        let b = res.iter().filter(|r| r[i].0 >= 15 && r[j].0 < 15).count(); let c = res.iter().filter(|r| r[i].0 < 15 && r[j].0 >= 15).count();
        let d: Vec<f64> = res.iter().map(|r| r[j].1 as f64 - r[i].1 as f64).collect(); let md = d.iter().sum::<f64>() / games as f64;
        let sdd = (d.iter().map(|x| (x - md).powi(2)).sum::<f64>() / (games as f64 - 1.0)).sqrt();
        println!("  {} vs {}: 32768 only-{} {b}, only-{} {c}, McNemar p = {:.4} | score diff {:+.0} ± {:.0}",
                 methods[i].name, methods[j].name, methods[i].name, methods[j].name, mcnemar(b, c), md, 1.96 * sdd / (games as f64).sqrt());
    }}
}
