//! rollcrn WEIGHTS POOL G [--nmax N] [--delta D] [--n0 N0] [--z Z] [--seed S] [--boards K] [--every E]
//! Monte Carlo rollout player (Tesauro and Galperin 1996: policy improvement by rollouts), on the CPU.
//! Base policy P0: the legal move with the highest reward + V(afterstate). A move that makes the 32768 wins at once.
//! Rollout player: at each board of a real game, every legal move within DELTA of the best 1-ply value is a candidate.
//! Each candidate gets N0 playouts (the afterstate, a random tile, then P0 to the end; 1 when the 32768 is made).
//! Playout i uses the same random stream for every candidate (common random numbers). A candidate is dropped when it
//! is below the best by more than Z standard errors of the paired difference. The survivors double their playouts up
//! to NMAX. The player takes the candidate with the most wins (ties go to the better 1-ply value, so to P0's move).
//! No playouts when one candidate is left.
//! --zpick X (not the default): the player leaves P0's move only when the best candidate is above it by more than X
//! standard errors of the paired difference at the end of the playouts.
//! --confirm M: at every pick that differs from P0, M fresh playouts of P0's move and of the pick (they do not change
//! the play). The sum of the differences over a game is an unbiased measure of the gain over P0.
//! --check: G playouts per board against plain P0 games with the same seeds (a test of the playout engine).
//! Evaluation: G games from each of the first K boards of POOL (u64 boards; with --boards K, K boards evenly spaced).
//! Each game has its own spawn seed, and a plain P0 game is played from the same board with the same spawn seed.
//! The table rule of the network comes from the environment (G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP, G2048_LOADFROM).
use g2048::{board::{spawn, Rng, Tables}, net::Net};
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};

#[inline(always)] fn has15(b: u64) -> bool { b & (b >> 1) & (b >> 2) & (b >> 3) & 0x1111_1111_1111_1111 != 0 }
fn mix(x: u64) -> u64 { let mut x = x.wrapping_add(0x9E3779B97F4A7C15); x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB); x ^ (x >> 31) }

/// the legal moves of a board, best first by reward + V (equal values keep the order of the directions):
/// (value, afterstate). A move that makes the 32768 has the value +infinity.
fn moves(t: &Tables, net: &Net, b: u64) -> Vec<(f32, u64)> {
    let mut o: Vec<(f32, u64)> = Vec::with_capacity(4);
    for d in 0..4 { let (a, r) = t.mv(b, d); if a != b { o.push((if has15(a) { f32::INFINITY } else { r as f32 + net.v(a) }, a)); } }
    o.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
    o
}

/// scratch space of the playouts of one thread
#[derive(Default)]
struct Sc { b: Vec<u64>, rng: Vec<Rng>, live: Vec<u32>, afs: Vec<u64>, rew: Vec<f32>, cnt: Vec<u8>, val: Vec<f32>, idx: Vec<u32> }

/// P0 playouts to the end, all side by side (so that the weights of many boards are prefetched together).
/// Playout k starts from the afterstate st[k].0 with the random stream of seed st[k].1: a random tile, then P0.
/// out[k] = 1 when it makes the 32768, 0 when it dies. Returns the number of moves played.
fn playouts(t: &Tables, net: &Net, st: &[(u64, u64)], out: &mut [u8], sc: &mut Sc) -> u64 {
    sc.b.clear(); sc.rng.clear(); sc.live.clear();
    for (k, &(a, s)) in st.iter().enumerate() { let mut r = Rng(s); sc.b.push(spawn(a, &mut r)); sc.rng.push(r); sc.live.push(k as u32); out[k] = 0; }
    let mut played = 0u64;
    while !sc.live.is_empty() {
        sc.afs.clear(); sc.rew.clear(); sc.cnt.clear();
        let mut w = 0;
        for j in 0..sc.live.len() {
            let k = sc.live[j] as usize; let b = sc.b[k]; let base = sc.afs.len(); let (mut c, mut won) = (0u8, false);
            for d in 0..4 { let (a, r) = t.mv(b, d); if a == b { continue; } if has15(a) { won = true; break; } sc.afs.push(a); sc.rew.push(r as f32); c += 1; }
            if won { out[k] = 1; sc.afs.truncate(base); sc.rew.truncate(base); continue; }
            if c == 0 { continue; }
            sc.live[w] = k as u32; sc.cnt.push(c); w += 1;
        }
        sc.live.truncate(w);
        sc.val.resize(sc.afs.len(), 0.0);
        net.v_batch(&sc.afs, &mut sc.val, &mut sc.idx);
        let mut p = 0;
        for j in 0..w {
            let k = sc.live[j] as usize; let c = sc.cnt[j] as usize;
            let (mut bi, mut bv) = (p, sc.rew[p] + sc.val[p]);
            for q in p + 1..p + c { let v = sc.rew[q] + sc.val[q]; if v > bv { bv = v; bi = q; } }
            sc.b[k] = spawn(sc.afs[bi], &mut sc.rng[k]); p += c;
        }
        played += w as u64;
    }
    played
}

struct Par { n0: usize, nmax: usize, delta: f32, z: f64, zpick: f64, confirm: usize }
/// mean and standard error of the paired difference x - y over the first n playouts
fn paired(x: &[u8], y: &[u8], n: usize) -> (f64, f64) {
    let (mut s, mut s2) = (0f64, 0f64);
    for i in 0..n { let d = x[i] as f64 - y[i] as f64; s += d; s2 += d * d; }
    let nf = n as f64; (s / nf, (((s2 - s * s / nf) / (nf - 1.0)).max(0.0) / nf).sqrt())
}
/// counts of one game: decisions, decisions with playouts, picks that differ from P0, playouts, playout moves
#[derive(Default, Clone, Copy)]
struct Stat { dec: u64, rolled: u64, diff: u64, playouts: u64, pmoves: u64, z2: u64, z3: u64, cov: f64, sdd: f64, gain: f64 }

/// The move of the rollout player: the afterstate it takes. `mv` is the list of `moves` (no winning move in it),
/// `seed` is the seed of this decision.
fn decide(t: &Tables, net: &Net, mv: &[(f32, u64)], seed: u64, par: &Par, sc: &mut Sc, st: &mut Stat) -> u64 {
    let cands: Vec<u64> = mv.iter().filter(|m| m.0 >= mv[0].0 - par.delta).map(|m| m.1).collect();
    if cands.len() == 1 { return cands[0]; }
    st.rolled += 1;
    // res[c][i] = result of playout i of candidate c. alive stays in the order of the 1-ply values.
    let mut res: Vec<Vec<u8>> = vec![Vec::new(); cands.len()]; let mut alive: Vec<usize> = (0..cands.len()).collect();
    let (mut n, mut target) = (0usize, par.n0.min(par.nmax));
    let (mut jobs, mut out): (Vec<(u64, u64)>, Vec<u8>) = (Vec::new(), Vec::new());
    loop {
        // playouts n..target of every candidate alive: playout i has the seed mix(seed ^ mix(i)) for all of them
        let m = target - n;
        jobs.clear(); for &c in &alive { for i in n..target { jobs.push((cands[c], mix(seed ^ mix(i as u64)))); } }
        out.clear(); out.resize(jobs.len(), 0);
        st.pmoves += playouts(t, net, &jobs, &mut out, sc); st.playouts += jobs.len() as u64;
        for (j, &c) in alive.iter().enumerate() { res[c].extend_from_slice(&out[j * m..(j + 1) * m]); }
        n = target;
        let wins: Vec<u32> = res.iter().map(|r| r.iter().map(|&x| x as u32).sum()).collect();
        let mut best = alive[0]; for &c in &alive { if wins[c] > wins[best] { best = c; } }
        // the correlation that the common random numbers give between the two best 1-ply moves (while both are alive)
        if (n >= par.nmax || alive.len() == 1) && res[0].len() == n && res[1].len() == n {
            let nf = n as f64; let (px, py) = (wins[0] as f64 / nf, wins[1] as f64 / nf);
            let pxy = (0..n).filter(|&i| res[0][i] & res[1][i] == 1).count() as f64 / nf;
            st.cov += pxy - px * py; st.sdd += (px * (1.0 - px) * py * (1.0 - py)).sqrt();
        }
        if n >= par.nmax {
            // with --zpick: leave P0's move (candidate 0) only when the best is above it by more than ZPICK standard errors
            if best != 0 {
                // z of the best against P0's move (infinite when P0's move was dropped on the way)
                let z = if alive.contains(&0) { let (mean, se) = paired(&res[best], &res[0], n); if se > 0.0 { mean / se } else if mean > 0.0 { f64::INFINITY } else { 0.0 } } else { f64::INFINITY };
                st.z2 += (z > 2.0) as u64; st.z3 += (z > 3.0) as u64;
                if par.zpick > 0.0 && !(z > par.zpick) { return cands[0]; }
            }
            return cands[best];
        }
        // drop the candidates below the best by more than z standard errors of the paired difference
        alive.retain(|&c| {
            if c == best { return true; }
            let (mean, se) = paired(&res[best], &res[c], n);
            !(mean > par.z * se)
        });
        if alive.len() == 1 { if alive[0] != 0 { st.z2 += 1; st.z3 += 1; } return cands[alive[0]]; }
        target = (2 * n).min(par.nmax);
    }
}

/// One game from board b0 with the spawns of `spawn_seed`. With `roll` = Some(seed) the rollout player plays,
/// else P0. Returns true when the 32768 is made.
fn play(t: &Tables, net: &Net, b0: u64, spawn_seed: u64, roll: Option<u64>, par: &Par, sc: &mut Sc, st: &mut Stat) -> bool {
    let mut b = b0; let mut rng = Rng(spawn_seed); let mut step = 0u64;
    loop {
        let mv = moves(t, net, b);
        if mv.is_empty() { return false; }
        if mv[0].0 == f32::INFINITY { return true; }
        let a = match roll {
            None => mv[0].1,
            Some(s) => {
                st.dec += 1; let a = decide(t, net, &mv, mix(s.wrapping_add(step)), par, sc, st);
                if a != mv[0].1 {
                    st.diff += 1;
                    // --confirm M: M fresh playouts (new seeds, common to both) of P0's move and of the move taken. The sum
                    // of the differences over a game is an unbiased measure of the gain over P0 (performance difference).
                    if par.confirm > 0 {
                        let m = par.confirm; let s2 = mix(mix(s.wrapping_add(step)) ^ 0x7F4A7C15F39CC060);
                        let jobs: Vec<(u64, u64)> = [mv[0].1, a].iter().flat_map(|&c| (0..m).map(move |i| (c, mix(s2 ^ mix(i as u64))))).collect();
                        let mut out = vec![0u8; 2 * m];
                        st.pmoves += playouts(t, net, &jobs, &mut out, sc); st.playouts += 2 * m as u64;
                        let w = |r: &[u8]| r.iter().map(|&x| x as f64).sum::<f64>();
                        st.gain += (w(&out[m..]) - w(&out[..m])) / m as f64;
                    }
                }
                a
            }
        };
        b = spawn(a, &mut rng); step += 1;
    }
}

#[derive(Default)]
struct Acc { done: usize, wr: usize, wp: usize, sd: f64, sd2: f64, sg: f64, sg2: f64, st: Stat, secs: f64, per: Vec<[u32; 3]> }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    let g: usize = a[3].parse().unwrap();
    let par = Par { n0: opt("--n0").map_or(32, |s| s.parse().unwrap()), nmax: opt("--nmax").map_or(512, |s| s.parse().unwrap()),
        delta: opt("--delta").map_or(40000.0, |s| s.parse().unwrap()), z: opt("--z").map_or(3.0, |s| s.parse().unwrap()), zpick: opt("--zpick").map_or(0.0, |s| s.parse().unwrap()), confirm: opt("--confirm").map_or(0, |s| s.parse().unwrap()) };
    let seed: u64 = opt("--seed").map_or(1, |s| s.parse().unwrap()); let every: usize = opt("--every").map_or(8, |s| s.parse().unwrap());
    let all: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let boards: Vec<u64> = match opt("--boards") { Some(k) => { let k: usize = k.parse().unwrap(); (0..k).map(|i| all[i * all.len() / k]).collect() }, None => all };
    let lf: u64 = std::env::var("G2048_LOADFROM").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    for &b in &boards { assert!(g2048::net::tile_sum(b) >= lf && !has15(b), "board {b:016x}: tile sum below G2048_LOADFROM, or a 32768 on it"); }
    let t = Tables::new(); let net = Net::load(&a[1], "8x6");
    if a.iter().any(|x| x == "--check") {
        // the playout engine against plain P0 games with the same seeds (G of them per board, after P0's first move):
        // the results must be the same playout by playout
        let mut sc = Sc::default(); let (mut w1, mut w2, mut bad) = (0u64, 0u64, 0u64);
        for (bi, &b) in boards.iter().enumerate() {
            let mv = moves(&t, &net, b);
            let jobs: Vec<(u64, u64)> = (0..g).map(|i| (mv[0].1, mix(seed ^ mix(((bi as u64) << 32) | i as u64)))).collect();
            let mut out = vec![0u8; g]; playouts(&t, &net, &jobs, &mut out, &mut sc);
            for (k, &(af, s)) in jobs.iter().enumerate() {
                let mut rng = Rng(s); let mut x = spawn(af, &mut rng);
                let w = loop { let m = moves(&t, &net, x); if m.is_empty() { break 0u8; } if m[0].0 == f32::INFINITY { break 1u8; } x = spawn(m[0].1, &mut rng); };
                w1 += out[k] as u64; w2 += w as u64; bad += (w != out[k]) as u64;
            }
        }
        let n = (g * boards.len()) as f64;
        println!("check: {} playouts | playout engine wins {} ({:.4}) | plain games wins {} ({:.4}) | {} results differ", n, w1, w1 as f64 / n, w2, w2 as f64 / n, bad);
        return;
    }
    // the games in the order game number, then board: partial results cover the boards evenly
    let jobs: Vec<(usize, usize)> = (0..g).flat_map(|gi| (0..boards.len()).map(move |bi| (bi, gi))).collect();
    let next = AtomicUsize::new(0); let threads = rayon::current_num_threads();
    let acc = Mutex::new(Acc { per: vec![[0; 3]; boards.len()], ..Default::default() }); let t0 = std::time::Instant::now();
    println!("rollcrn | {} | {} boards of {} | {} games per board | N0 {}, NMAX {}, DELTA {}, Z {}, ZPICK {} | seed {seed} | {threads} threads",
        a[1].rsplit('/').next().unwrap(), boards.len(), a[2].rsplit('/').next().unwrap(), g, par.n0, par.nmax, par.delta, par.z, par.zpick);
    rayon::scope(|s| { for _ in 0..threads { s.spawn(|_| {
        let mut sc = Sc::default();
        loop {
            let j = next.fetch_add(1, Relaxed); if j >= jobs.len() { break; }
            let (bi, gi) = jobs[j];
            // the spawn seed of the game (the same for the rollout player and for P0) and the seed of its playouts
            let ss = mix(seed ^ mix(((bi as u64) << 32) | gi as u64)); let rs = mix(ss ^ 0x5DEECE66D);
            let (mut st, mut st0) = (Stat::default(), Stat::default());
            let w0 = play(&t, &net, boards[bi], ss, None, &par, &mut sc, &mut st0);
            let tg = std::time::Instant::now();
            let w1 = play(&t, &net, boards[bi], ss, Some(rs), &par, &mut sc, &mut st);
            let el = tg.elapsed().as_secs_f64();
            let mut ac = acc.lock().unwrap();
            ac.done += 1; ac.wr += w1 as usize; ac.wp += w0 as usize; let d = w1 as i32 as f64 - w0 as i32 as f64; ac.sd += d; ac.sd2 += d * d; ac.sg += st.gain; ac.sg2 += st.gain * st.gain;
            ac.st.dec += st.dec; ac.st.rolled += st.rolled; ac.st.diff += st.diff; ac.st.playouts += st.playouts; ac.st.pmoves += st.pmoves; ac.st.z2 += st.z2; ac.st.z3 += st.z3; ac.st.cov += st.cov; ac.st.sdd += st.sdd; ac.secs += el;
            ac.per[bi][0] += 1; ac.per[bi][1] += w1 as u32; ac.per[bi][2] += w0 as u32;
            if ac.done % every == 0 || ac.done == jobs.len() {
                let n = ac.done as f64; let se = if ac.done > 1 { (((ac.sd2 - ac.sd * ac.sd / n) / (n - 1.0)).max(0.0) / n).sqrt() } else { 0.0 };
                let gse = if ac.done > 1 { (((ac.sg2 - ac.sg * ac.sg / n) / (n - 1.0)).max(0.0) / n).sqrt() } else { 0.0 };
                let conf = if par.confirm > 0 { format!(" | gain by fresh playouts at the changed picks ({} per move) {:+.4} +- {:.4}", par.confirm, ac.sg / n, gse) } else { String::new() };
                println!("{} games | rollout wins {} ({:.3}) | P0 wins {} ({:.3}) | paired difference {:+.4} +- {:.4} | pick differs from P0 at {:.2}% of the decisions ({:.1}% of them have playouts) | {:.0} playouts/s and {:.2} M playout moves/s per thread, {:.0} playouts per decision | {:.1} thread-seconds per game | wall {:.0} s{conf}",
                    ac.done, ac.wr, ac.wr as f64 / n, ac.wp, ac.wp as f64 / n, ac.sd / n, se, 100.0 * ac.st.diff as f64 / ac.st.dec.max(1) as f64, 100.0 * ac.st.rolled as f64 / ac.st.dec.max(1) as f64,
                    ac.st.playouts as f64 / ac.secs, ac.st.pmoves as f64 / ac.secs / 1e6, ac.st.playouts as f64 / ac.st.dec.max(1) as f64, ac.secs / n, t0.elapsed().as_secs_f64());
            }
        }
    }); } });
    let ac = acc.lock().unwrap();
    println!("per board (games, rollout wins, P0 wins): {}", ac.per.iter().map(|p| format!("{}/{}/{}", p[0], p[1], p[2])).collect::<Vec<_>>().join(" "));
    println!("total: {} decisions, {} with playouts, {} picks differ from P0 | a candidate above P0's move by more than 2 standard errors at {} decisions, by more than 3 at {} | correlation of the two best 1-ply moves under common random numbers {:.3} | {:.1} M playouts, {:.0} M playout moves | {:.0} s wall", ac.st.dec, ac.st.rolled, ac.st.diff, ac.st.z2, ac.st.z3, ac.st.cov / ac.st.sdd.max(1e-9), ac.st.playouts as f64 / 1e6, ac.st.pmoves as f64 / 1e6, t0.elapsed().as_secs_f64());
}
