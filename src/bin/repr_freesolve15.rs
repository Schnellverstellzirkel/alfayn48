//! repr_freesolve15 POOL N (data agent 2026-11-27 04:20): repr_freesolve14 plus FREE_FRONTIER=1 (coordinator 04:15, option a). A decision
//! state without a live move is a leaf worth (0, 1): it is not expanded, its board goes to FREE_UNKNOWN when it has policy weight and to
//! FREE_UNKDEV when it is reached only through a deviation, and its policy weight is the unknown mass. Boards without a legal move stay dead
//! and are never written to the unknown files. Every run (frontier or not) also tracks the clean weights: the expansion and policy weight
//! that flowed only through states that took the live move and whose clean expansion weight is at or over the floor. The clean masses
//! (won, dead, floor, unknown) of a run without FREE_FRONTIER equal the masses of the same run with FREE_FRONTIER (the byte check).
//! repr_freesolve14 POOL N (data agent 2026-11-27 03:00): repr_freesolve13 plus FREE_UNKSTRICT=1: with FREE_PI, a decision state that did
//! not take a live move (no FREE_POLICY entry, or its mask names no legal move) takes (0, 1) as its value in place of the Q of f94's move,
//! so a certificate (Q_L alt > Q_U played) holds whatever the live player does there. The forward closure (and FREE_UNKNOWN) is unchanged.
//! Flag bit 1 of the gain dump is now 'took the live move' (repr_freesolve13: the key is in FREE_POLICY).
//! repr_freesolve13 POOL N (data agent 2026-11-26 15:55): repr_freesolve12 plus FREE_BOARDDUMP=file: with FREE_PI and FREE_GAINDUMP,
//! a 16-byte record (masked key u64, board u64) for every record of the gain dump, in the same order; the board is the one the merged
//! state plays (its heaviest contribution), so rank-named masks turn into directions on it.
//! repr_freesolve12 POOL N (data agent 2026-11-26 05:25): repr_freesolve11 plus FREE_STAGE11=1: the roots are free11 boards (walls
//! 16384 8192 4096, no 2048: the 2048 is being built) and the closure runs on through the 2048 (free12) to the FREE_STOP leaf. The key
//! masks every tile of 2048 and more, so a free11 key (three 15s) and a free12 key (four) never meet, and a key still fixes the tile sum.
//! FREE_STOP12=1 (with FREE_STAGE11): the window ends when a move makes the 2048 (the free12 arrival); that afterstate is a leaf worth
//! the FREE_BORDER value of its tile sum (a placeholder for sizing), and its policy weight is counted as 'won' in the closure line.
//! repr_freesolve11 POOL N (data agent 2026-11-26 04:55): repr_freesolve10 plus two stop-leaf checks for FREE_PI with FREE_STOPVAL.
//! FREE_STOPMISS=file: the reach at the stop split by whether the real stop board has an exact value, under the policy weight (live
//! move only) and under the expansion weight (the deviations at FREE_OPEN0 too); the boards without one are written as 24-byte records
//! (board u64, policy reach f64, expansion reach f64), heaviest policy reach first. FREE_STOPSTRICT=1: a stop board without an exact
//! value takes (0, 1) instead of the layout fit, so a certificate no longer rests on the fit.
//! repr_freesolve10 POOL N (data agent 2026-11-26 01:15): repr_freesolve9 with the policy weight in the FREE_PI gain dump: 27-byte
//! records (key u64, alt mask u8, played mask u8, flags u8, Q_L alt f32, Q_L played f32, Q_U played f32, reach f32), reach = the policy
//! weight of the state (its probability under the played policy from the 562 roots, each at 1/562).
//! repr_freesolve9 POOL N (data agent 2026-11-25 23:45): repr_freesolve8 plus the exact stop leaf. FREE_STOPDUMP=file: before the
//! solve, the distinct real boards at the stop (tile sum >= FREE_STOP) that any legal move of a state of R reaches by one spawn, as u64,
//! sorted (the probe set for repr_blkuprobe). FREE_STOPVAL=file: 12-byte records (real board u64, exact value f32) from repr_blkuprobe
//! --probebin; with FREE_PI a stop board takes its exact value, else the layout value (FREE_STOPFIT), else the tile-sum border.
//! repr_freesolve8 POOL N (data agent 2026-11-25 23:10): repr_freesolve7 plus FREE_STOPFIT=file ('name coef' lines from
//! f12stopfit.py): with FREE_PI, a child at the stop takes the logistic layout value of its real board (walls in a line, adjacency of the
//! walls, empties, small tiles; fit on 5,567 rung-4 arrivals at 31744 with the real win label) instead of the tile-sum border.
//! FREE_STOPFIT_TEST=file.u64: print the layout value of each board and exit (port check against f12stopfit.py).
//! repr_freesolve7 POOL N (data agent 2026-11-25 23:55): repr_freesolve6 plus FREE_PI=1, the Howard step judged against the live move.
//! The value of a state is the Q of the move it plays (live, else f94), not the best move: V_L^pi and V_U^pi of the live policy. A child
//! outside R takes (0, 1) (cut under the floor, or never generated), and only a child at the stop (tile sum >= FREE_STOP) takes the
//! border value (both tracks). FREE_GAINDUMP then writes, per decision state with policy weight (the states that open deviations),
//! 23 bytes: masked key u64, alt mask u8 (the other move of highest Q_L, rank naming; 0 if no other afterstate), played mask u8, flags u8
//! (bit 0 the move came from FREE_POLICY), Q_L(alt) f32, Q_L(played) f32, Q_U(played) f32. A certified override is Q_L(alt) > Q_U(played).
//! repr_freesolve6 POOL N (data agent 2026-11-25 23:10): repr_freesolve5 plus policy iteration from the live player.
//! FREE_POLICY=file: 10-byte records (masked key u64, mask u8, unused u8) sorted by key, the mask in the dump's rank naming (distinct
//! afterstate keys sorted ascending): the round-0 closure plays the lowest allowed rank there, f94 greedy elsewhere.
//! FREE_UNKNOWN=file: the real boards (u64) of the round-0 decision states that took f94's move (no FREE_POLICY entry), for the next
//! batch of live moves. FREE_STOP=sum: layers at that tile sum or above are not expanded; their states take the border value
//! (FREE_BORDER) as terminal states.
//! FREE_OPEN0=x: in round 0, every other legal move is expanded too, its children at weight x of the parent's, and they follow the
//! same policy (live, else f94) with no further deviation (only states with policy weight open deviations): the Q of a deviation is then the value under the live policy after one other move.
//! FREE_GAINDUMP=file: per round-0 decision 14 bytes (masked key u64, best mask u8, played mask u8, gain f32 = Q(best) - Q(played)),
//! in the dump's rank naming; a store for play keeps the records with gain above a margin (the live player plays everywhere else).
//! FREE_MISSB=1: every child outside R (cut, at the stop, or never generated) takes the border value of its tile sum; no cut keys are
//! stored. A deviation then reads V(child) under the live policy where R holds the child, the live player's mean conversion elsewhere.
//! repr_freesolve5 POOL N (data agent 2026-11-25 22:40): repr_freesolve4 plus FREE_BORDER=file (lines 'sum_lo w ...', bins by tile sum):
//! a state the closure reached but cut under the floor takes the value w of its tile sum in the first track (our real stage win rate
//! there: in play the store misses such a state and the live player plays it), instead of 0. Children never generated keep 0. The
//! first track is then an estimate V_B, not a lower bound; the policy (argmax) and the dump follow it.
//! repr_freesolve4 POOL N (data agent 2026-11-25 22:10): repr_freesolve3 plus FREE_DUMP=prefix, the policy for play. After each round's
//! solve, every decision state of R as a 10-byte record (masked key u64, best u8, near u8) in prefix_r{round}.bin, sorted by key within a
//! layer (sort it once for a global order); keys are unique across layers (the walls sum to 30720, so a key fixes the tile sum).
//! Move naming, valid in all 8 turns and for every real board with the key: the DISTINCT keys of the afterstates of the legal moves,
//! sorted ascending; rank r = place in that list; bit r of a mask allows every legal move whose afterstate key is the r-th. best = the
//! argmax V_L move (the move played in the closure kept on ties within 1e-6); near = every move with V_L >= best V_L - 1e-4.
//! prefix_r{round}_ref.txt: about 1,000 rows 'real_board_hex masked_key_hex best_dirs near_dirs' (dirs = 4-bit masks over the real
//! directions d of Tables::mv, bit d), each board turned by one of the 8 turns, to test a port.
//! repr_freesolve3 POOL N (data agent 2026-11-25): repr_freesolve2 with three changes. (a) A merged state keeps the real board of its
//! heaviest contribution (in repr_freesolve2 and repr_freeclos it kept whichever board an unstable sort put first; f94 reads real wall
//! values, so the round-0 policy changed with that choice, and at 2^-26 the reach was not monotone in the floor). The merge also counts the
//! states that merge real boards of different shapes (different up to the 8 turns). (b) FREE_PROBE=file: lines 'label afterstate_hex ...';
//! after each round's solve, V_L, V_U of each afterstate as the mean over its spawn children (0.9 / 0.1 over the empty cells) of their
//! values in R (a child outside R counts 0 and 1), and the share of child weight held in R. (c) FREE_EXTRA=file (u64 boards): extra roots,
//! each expanded with every legal move at full weight; the root means stay over the POOL roots.
//! FREE_TIE=first: f94 ties go to the first legal direction of the kept board (repr_freeclos), not the least afterstate key.
//! FREE_REP=first: a merged state keeps the first board after an unstable sort by key (repr_freeclos, repr_freesolve2).
//! With both, round 0 is repr_freeclos FREE_RULE=net.
//! Budget (2026-11-25 20:50, after a 4 GB kill in round 1): FREE_RMAX caps |R| and FREE_LMAX caps the pending frontier entries. Round 0
//! stops at a cap; a later round retries with lambda / 4 (lambda 0 under 1/4096) and stops only if lambda 0 also passes. The old policy
//! is freed before the backward solve. Memory: about 26 B a state of R (real, round 0) + 16 B a decision of the previous round + 40 B
//! a pending entry.
//! Base, repr_freesolve2 POOL N (data agent 2026-11-25): repr_freesolve with the growth rule of bounded RTDP (McMahan, Likhachev and Gordon,
//! ICML 2005; coordinator 2026-11-25): from round 1 the closure also follows every open move of a solved state (a move whose V_U is
//! above the state's best V_L), its children weighted by the parent's weight x min(1, V_U(move) - best V_L), so the reach grows where
//! reach x (U - L) is large and dominated moves are never expanded. The policy weight (only the argmax V_L move) gives the closure
//! outcome. FREE_GAP: stop once the mean root width V_U - V_L is at or under it. FREE_LAMBDA (default 1/16) damps the open-move
//! weight (an open move's subtree costs lambda of the policy's, and lambda^k after k open moves). FREE_RMAX (default 1.5e8) stops the
//! run when a closure passes that many states.
//! Base (repr_freesolve): a reach-restricted solve of the record's free12_2048 stage, by rounds.
//! Stage as in repr_freeclos: walls 16384 8192 4096 2048 (anonymous: real distinct values cannot merge before the win), the stage is won
//! when a move makes a second 2048, no legal move loses. States merge on the masked key (walls -> 15) up to the 8 turns.
//! Round r: (1) forward closure from the roots under the policy of round r-1 (round 0: the f94 greedy move; a state outside the
//! policy map also takes the f94 move), one move a state, states under visit 2^-CLOS_FLOOR not expanded; the expanded states are the
//! reach R. (2) backward solve over R with every legal move: a child outside R takes the border value, 0 for V_L (exit counts as a loss)
//! and 1 for V_U. V_L <= V* <= V_U at every state of R (Lean, 2026-11-25: monotone in the border; V_L is reached by playing argmax V_L
//! with exits as losses). (3) the new policy is argmax V_L (the old move kept on ties). Prints per round: |R|, the closure outcome
//! (won, dead, floor mass), the mean V_L and V_U over the roots, the share of R decisions certified (best V_L >= every other move's
//! V_U) and changed. FREE_ROUNDS (default 3). CLOS_SAMPLE / CLOS_OFFSET pick the roots. CLOS_NET and the f94 layout env are required.
use g2048::{blkt::fsym, board::Tables};
use rayon::prelude::*;
use std::collections::BTreeMap;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn mask(b: u64) -> u64 { let mut m = b; for i in 0..16 { if (b >> (4 * i)) & 15 >= 11 { m |= 15 << (4 * i); } } m }
fn key(b: u64) -> u64 { let m = mask(b); (0..8).map(|s| fsym(m, s)).min().unwrap() }
// the legal moves of b sorted by the key of their afterstate: a move's rank names it in every turn of the board (a merged state keeps
// the first board seen, so a direction is only valid in that board's frame; the rank is valid in all 8)
fn ranked(t: &Tables, b: u64) -> Vec<(u64, usize)> { let mut v: Vec<(u64, usize)> = (0..4).filter_map(|d| { let (x, _) = t.mv(b, d); if x == b { None } else { Some((key(x), d)) } }).collect(); v.sort_unstable(); v }
fn rcanon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
static LIVEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static SHAPES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
// free12 stop layout features, the same definitions and tie order as f12stopfit.py
fn stopfeat(b: u64) -> Option<[f64; 12]> {
    let c: Vec<u64> = (0..16).map(|i| (b >> (4 * i)) & 15).collect(); let pos = |v: u64| c.iter().position(|&x| x == v);
    let (p14, p13, p12, p11) = (pos(14)?, pos(13)?, pos(12)?, pos(11)?); let adj = |p: usize, q: usize| (p / 4).abs_diff(q / 4) + (p % 4).abs_diff(q % 4) == 1;
    let corner = (p14 / 4 == 0 || p14 / 4 == 3) && (p14 % 4 == 0 || p14 % 4 == 3); let ps = [p14, p13, p12, p11];
    let line = ps.iter().all(|&p| p / 4 == p14 / 4) || ps.iter().all(|&p| p % 4 == p14 % 4);
    let mut sm: Vec<(u64, usize)> = c.iter().enumerate().filter(|(_, &v)| v > 0 && v < 11).map(|(i, &v)| (v, i)).collect(); sm.sort_unstable_by(|a, b| b.cmp(a));
    let (t5v, t5p) = sm.first().map_or((0, usize::MAX), |&(v, i)| (v, i)); let ed = |i: usize| i / 4 == 0 || i / 4 == 3 || i % 4 == 0 || i % 4 == 3;
    let edge = sm.iter().filter(|x| ed(x.1)).count() as f64 / sm.len().max(1) as f64;
    let mut path = 0; let mut cur = p11; for &(_, i) in &sm { if adj(cur, i) { path += 1; cur = i; } else { break; } }
    let fr = (0..16).filter(|&i| c[i] == 0 && sm.iter().take(3).any(|x| adj(i, x.1))).count();
    let b2f = |x: bool| x as u8 as f64;
    Some([1.0, b2f(corner), b2f(adj(p14, p13)), b2f(adj(p13, p12)), b2f(adj(p12, p11)), b2f(line), c.iter().filter(|&&x| x == 0).count() as f64, edge, b2f(t5p != usize::MAX && adj(p11, t5p)), b2f(t5v == 10), path as f64, fr as f64])
}
fn n11(x: u64) -> usize { (0..16).filter(|&c| (x >> (4 * c)) & 15 == 11).count() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect();
    let env = |k: &str, d: f64| std::env::var(k).ok().map_or(d, |v| v.parse().unwrap());
    let floor = 2f64.powf(-env("CLOS_FLOOR", 26.0)); let rounds = env("FREE_ROUNDS", 3.0) as usize;
    let net = g2048::net::Net::load_from_sum(&std::env::var("CLOS_NET").expect("CLOS_NET"), "8x6", if std::env::var("FREE_STAGE11").is_ok() { 28672 } else { 30720 }).0;
    let pool: Vec<u64> = pool.into_iter().skip(env("CLOS_OFFSET", 0.0) as usize).step_by(env("CLOS_SAMPLE", 1.0) as usize).collect();
    let st11 = std::env::var("FREE_STAGE11").is_ok(); let stop12 = st11 && std::env::var("FREE_STOP12").is_ok(); let base: u64 = if st11 { 28672 } else { 30720 };
    let walls = |b: u64| { let mut v: Vec<u64> = (0..16).map(|i| (b >> (4 * i)) & 15).collect(); v.sort_unstable_by(|x, y| y.cmp(x)); if st11 { v[0] == 14 && v[1] == 13 && v[2] == 12 && v[3] < 11 } else { v[0] == 14 && v[1] == 13 && v[2] == 12 && v[3] == 11 && v[4] < 11 } };
    let n0: usize = a[2].parse().unwrap(); let roots: Vec<u64> = pool.iter().copied().filter(|&b| walls(b)).take(n0).collect();
    let n = roots.len(); let w0 = 1.0 / n as f64;
    let unks = std::env::var("FREE_UNKSTRICT").map_or(false, |v| v == "1"); if unks { println!("FREE_UNKSTRICT: a state without a live move takes (0, 1)"); }
    if std::env::var("FREE_FRONTIER").map_or(false, |v| v == "1") { assert!(unks && std::env::var("FREE_PI").is_ok() && std::env::var("FREE_POLICY").is_ok() && env("FREE_ROUNDS", 3.0) as usize == 1, "FREE_FRONTIER needs FREE_PI, FREE_UNKSTRICT=1, FREE_POLICY and FREE_ROUNDS=1"); println!("FREE_FRONTIER: a state without a live move is a leaf (0, 1), not expanded"); }
    let live: Vec<(u64, u8)> = std::env::var("FREE_POLICY").ok().map_or(Vec::new(), |f| std::fs::read(f).unwrap().chunks_exact(10).map(|c| (u64::from_le_bytes(c[..8].try_into().unwrap()), c[8])).collect());
    assert!(live.windows(2).all(|w| w[0].0 < w[1].0), "FREE_POLICY must be sorted by key");
    let unk: Option<std::sync::Mutex<Vec<u64>>> = std::env::var("FREE_UNKNOWN").ok().map(|_| std::sync::Mutex::new(Vec::new()));
    let front = std::env::var("FREE_FRONTIER").map_or(false, |v| v == "1"); let pim = std::env::var("FREE_PI").is_ok(); let missb = std::env::var("FREE_MISSB").is_ok() && !pim; assert!(!missb || std::env::var("FREE_BORDER").is_ok(), "FREE_MISSB needs FREE_BORDER");
    let smiss = std::env::var("FREE_STOPMISS").ok(); let strict = std::env::var("FREE_STOPSTRICT").is_ok();
    let open0: f64 = std::env::var("FREE_OPEN0").ok().map_or(0.0, |v| v.parse().unwrap());
    let mut bdump = std::env::var("FREE_BOARDDUMP").ok().map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap()));
    let mut gdump = std::env::var("FREE_GAINDUMP").ok().map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap()));
    let stop: u64 = std::env::var("FREE_STOP").ok().map_or(u64::MAX, |v| v.parse().unwrap());
    if !live.is_empty() || stop < u64::MAX { println!("live policy: {} keys; stop at tile sum {stop}", live.len()); }
    let border: Vec<(u64, f32)> = std::env::var("FREE_BORDER").ok().map_or(Vec::new(), |f| std::fs::read_to_string(f).unwrap().lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|l| { let p: Vec<&str> = l.split_whitespace().collect(); (p[0].parse().unwrap(), p[1].parse().unwrap()) }).collect());
    let sfit: Vec<f64> = std::env::var("FREE_STOPFIT").ok().map_or(Vec::new(), |f| std::fs::read_to_string(f).unwrap().lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|l| l.split_whitespace().nth(1).unwrap().parse().unwrap()).collect());
    assert!(sfit.is_empty() || sfit.len() == 12, "FREE_STOPFIT needs 12 coefficients");
    let sval = |b: u64| -> Option<f32> { if sfit.is_empty() { return None; } let f = stopfeat(b)?; let z: f64 = f.iter().zip(&sfit).map(|(x, w)| x * w).sum(); Some((1.0 / (1.0 + (-z).exp())) as f32) };
    if let Ok(f) = std::env::var("FREE_STOPFIT_TEST") { for c in std::fs::read(f).unwrap().chunks_exact(8) { let b = u64::from_le_bytes(c.try_into().unwrap()); println!("{b:016x} {:.6}", sval(b).unwrap_or(-1.0)); } return; }
    let mut stv: Vec<(u64, f32)> = std::env::var("FREE_STOPVAL").ok().map_or(Vec::new(), |f| std::fs::read(f).unwrap().chunks_exact(12).map(|c| (u64::from_le_bytes(c[..8].try_into().unwrap()), f32::from_le_bytes(c[8..].try_into().unwrap()))).collect());
    stv.sort_unstable_by_key(|x| x.0); stv.dedup_by_key(|x| x.0); if !stv.is_empty() { println!("exact stop values for {} real boards, mean {:.5}", stv.len(), stv.iter().map(|x| x.1 as f64).sum::<f64>() / stv.len() as f64); }
    static SHIT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); static SMISS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let sexact = |b: u64| -> Option<f32> { if stv.is_empty() { return None; } match stv.binary_search_by_key(&b, |x| x.0) { Ok(i) => { SHIT.fetch_add(1, std::sync::atomic::Ordering::Relaxed); Some(stv[i].1) } Err(_) => { SMISS.fetch_add(1, std::sync::atomic::Ordering::Relaxed); None } } };
    let wb = |s: u64| -> f32 { let mut w = border[0].1; for &(lo, v) in &border { if lo <= s { w = v; } } w };
    if !border.is_empty() { println!("border values from FREE_BORDER: {} bins, {:.4} at 30742, {:.4} at 31744, {:.4} at 32512", border.len(), wb(30742), wb(31744), wb(32512)); }
    let extra: Vec<u64> = std::env::var("FREE_EXTRA").ok().map_or(Vec::new(), |f| std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| walls(b)).collect());
    let mut extrak: Vec<u64> = extra.iter().map(|&b| key(b)).collect(); extrak.sort_unstable(); extrak.dedup();
    let probes: Vec<(String, u64)> = std::env::var("FREE_PROBE").ok().map_or(Vec::new(), |f| std::fs::read_to_string(f).unwrap().lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|l| { let p: Vec<&str> = l.split_whitespace().collect(); (p[..3].join(" "), u64::from_str_radix(p[3], 16).unwrap()) }).collect());
    if !extra.is_empty() || !probes.is_empty() { println!("{} extra roots (every move at full weight), {} probes", extra.len(), probes.len()); }
    println!("{n} roots with the walls 16384 8192 4096{}; floor 2^-{:.1}; small sum of the roots: mean {:.1}", if st11 { " (free11)" } else { " 2048" }, -floor.log2(), roots.iter().map(|&b| (tsum(b) - base) as f64).sum::<f64>() / n as f64);
    // f94 greedy; ties (equal value) go to the least afterstate key, so the choice is the same in every turn of a merged state
    let tiefirst = std::env::var("FREE_TIE").map_or(false, |v| v == "first"); let repfirst = std::env::var("FREE_REP").map_or(false, |v| v == "first");
    if tiefirst || repfirst { println!("FREE_TIE first {tiefirst}, FREE_REP first {repfirst}"); }
    static TIES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let greedy = |b: u64| -> Option<usize> { let v: Vec<(f32, u64, usize)> = (0..4).filter_map(|d| { let (x, r) = t.mv(b, d); if x == b { None } else { Some((r as f32 + net.v(x), key(x), d)) } }).collect();
        if v.is_empty() { return None; } let best = v.iter().map(|x| x.0).fold(f32::MIN, f32::max);
        let tied: Vec<&(f32, u64, usize)> = v.iter().filter(|x| x.0 == best).collect(); if tied.iter().map(|x| x.1).collect::<std::collections::BTreeSet<_>>().len() > 1 { TIES.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
        if tiefirst { tied.into_iter().min_by_key(|x| x.2).map(|x| x.2) } else { tied.into_iter().min_by_key(|x| x.1).map(|x| x.2) } };
    let mut pol: Vec<(u64, u8, [u8; 4])> = Vec::new(); let gapstop = env("FREE_GAP", 0.0); let mut lambda = env("FREE_LAMBDA", 0.0625); let lmax = env("FREE_LMAX", 1.2e7) as usize; let rmax = env("FREE_RMAX", 1.5e8) as usize; let mut nexp = 0usize;
    'rounds: for round in 0..rounds { 'retry: loop {
        let t0 = std::time::Instant::now(); nexp = 0;
        let mv_of = |k: u64, b: u64| -> Option<(usize, [u8; 4], bool)> {
            if let Ok(i) = pol.binary_search_by_key(&k, |x| x.0) { let rk = ranked(&t, b); let r = pol[i].1 as usize;
                if r < rk.len() { let mut g = [0u8; 4]; for (j, &(_, d)) in rk.iter().enumerate() { g[d] = pol[i].2[j]; } return Some((rk[r].1, g, false)); } }
            if round == 0 && !live.is_empty() { if let Ok(i) = live.binary_search_by_key(&k, |x| x.0) {
                let lg: Vec<usize> = (0..4).filter(|&d| t.mv(b, d).0 != b).collect(); let mut dk: Vec<u64> = lg.iter().map(|&d| key(t.mv(b, d).0)).collect(); dk.sort_unstable(); dk.dedup();
                let m = live[i].1; if let Some(&d) = lg.iter().find(|&&d| m >> dk.binary_search(&key(t.mv(b, d).0)).unwrap() & 1 == 1) { LIVEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed); return Some((d, [0u8; 4], true)); } } }
            if round == 0 && !front { if let Some(u) = unk.as_ref() { u.lock().unwrap().push(b); } }
            greedy(b).map(|d| (d, [0u8; 4], false)) };
        // (1) forward closure; R per layer: (key, board, move played) sorted by key
        let mut lay: BTreeMap<u64, Vec<(u64, u64, f64, f64, f64, f64, f64)>> = BTreeMap::new(); for &b in &roots { lay.entry(tsum(b)).or_default().push((key(b), b, w0, w0, w0, w0, w0)); } for &b in &extra { lay.entry(tsum(b)).or_default().push((key(b), b, w0, 0.0, w0, w0, 0.0)); }
        // entries (key, board, w, wp, heaviest single contribution); a merged state plays the board of its heaviest contribution
        let merge = |mut v: Vec<(u64, u64, f64, f64, f64, f64, f64)>| { if repfirst { v.par_sort_unstable_by_key(|x| x.0); } else { v.par_sort_unstable_by(|x, y| x.0.cmp(&y.0).then(y.4.partial_cmp(&x.4).unwrap()).then(x.1.cmp(&y.1))); } let mut m: Vec<(u64, u64, f64, f64, f64, f64, f64)> = Vec::with_capacity(v.len());
            for x in v { if let Some(l) = m.last_mut() { if l.0 == x.0 { if rcanon(l.1) != rcanon(x.1) { SHAPES.fetch_add(1, std::sync::atomic::Ordering::Relaxed); } l.2 += x.2; l.3 += x.3; l.5 += x.5; l.6 += x.6; continue; } } m.push(x); } m };
        let mut nopen = 0u64;
        let mut cutset: BTreeMap<u64, Vec<u64>> = BTreeMap::new(); let mut ncut = 0usize; let mut ndev = 0usize;
        let mut rset: Vec<(u64, Vec<(u64, u64, u8)>)> = Vec::new(); let mut rflag: Vec<Vec<u8>> = Vec::new(); let mut rwp: Vec<Vec<f32>> = Vec::new(); let mut rw: Vec<Vec<f32>> = Vec::new(); let (mut won, mut dead, mut fl) = (0f64, 0f64, 0f64); let (mut cwon, mut cdead, mut cfl, mut cunk) = (0f64, 0f64, 0f64, 0f64); let (mut um, mut uw) = (0f64, 0f64); let mut ub = [0f64; 32]; let mut us = 0f64; let mut fpol: Vec<u64> = Vec::new(); let mut fdev: Vec<u64> = Vec::new();
        while let Some((&s, _)) = lay.iter().next() {
            let m = merge(lay.remove(&s).unwrap());
            if s >= stop { assert!(!border.is_empty(), "FREE_STOP needs FREE_BORDER"); ncut += m.len(); if !missb { cutset.insert(s, m.iter().map(|x| x.0).collect()); } continue; }
            let (v, low): (Vec<_>, Vec<_>) = m.into_iter().map(|x| (x.0, x.1, x.2, x.3, x.5, x.6)).partition(|x| x.2 >= floor); fl += low.iter().map(|x| x.3).sum::<f64>(); cfl += low.iter().map(|x| x.5).sum::<f64>(); if !border.is_empty() && !low.is_empty() { ncut += low.len(); if !missb { cutset.insert(s, low.iter().map(|x| x.0).collect()); } }
            ndev += v.iter().filter(|x| x.3 == 0.0).count(); let dirs: Vec<Option<(usize, [u8; 4], bool)>> = v.par_iter().map(|&(k, b, _, _, _, _)| mv_of(k, b)).collect();
            let mut kids: Vec<(u64, u64, u64, f64, f64, f64, f64, f64)> = Vec::new(); let mut keep: Vec<(u64, u64, u8)> = Vec::with_capacity(v.len()); let mut kfl: Vec<u8> = Vec::with_capacity(v.len()); let mut kwp: Vec<f32> = Vec::with_capacity(v.len()); let mut kw: Vec<f32> = Vec::with_capacity(v.len());
            for (i, &(k, b, w, wp, wce0, wcp0)) in v.iter().enumerate() {
                // clean weights stop under the floor (clean floor mass) and at a state without a live move (clean unknown mass)
                let (mut wce, mut wcp) = (wce0, wcp0); if wce < floor { cfl += wcp; wce = 0.0; wcp = 0.0; }
                kwp.push(wp as f32); kw.push(w as f32); kfl.push((wp > 0.0) as u8 | ((dirs[i].map_or(false, |x| x.2) as u8) << 1)); let Some((d, gaps, tl)) = dirs[i] else { dead += wp; cdead += wcp; keep.push((k, b, 255)); continue; };
                if !tl { cunk += wcp; wce = 0.0; wcp = 0.0; if front { um += wp; uw += w; ub[(s.saturating_sub(31744) / 64).min(31) as usize] += wp; us += wp * s as f64; if wp > 0.0 { fpol.push(b); } else { fdev.push(b); } keep.push((k, b, 254)); continue; } }
                keep.push((k, b, d as u8));
                let allm = extrak.binary_search(&k).is_ok(); for e in 0..4 { let g = if e == d || allm { 1.0 } else if round == 0 && open0 > 0.0 { if wp > 0.0 { open0 } else { 0.0 } } else { lambda * gaps[e] as f64 / 255.0 }; if g <= 0.0 { continue; } if e != d { nopen += 1; }
                    let gc = if e == d || allm { 1.0 } else if round == 0 && open0 > 0.0 && wcp > 0.0 { open0 } else { 0.0 };
                    let (af, _) = t.mv(b, e); if af == b { continue; } let pw = if e == d { wp } else { 0.0 }; let pwc = if e == d { wcp } else { 0.0 };
                    if n11(af) >= 2 || (stop12 && n11(af) >= 1) { won += pw; cwon += pwc; continue; }
                    let ne = (0..16).filter(|&c| (af >> (4 * c)) & 15 == 0).count() as f64;
                    for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9), (2u64, 0.1)] { let ch = af | tile << (4 * c); kids.push((s + 2 * tile, key(ch), ch, w * g * pp / ne, pw * pp / ne, w * g * pp / ne, wce * gc * pp / ne, pwc * pp / ne)); } } }
            }
            nexp += keep.len(); let pend: usize = lay.values().map(|x| x.len()).sum::<usize>() + kids.len();
            if nexp > rmax || pend > lmax { print!("round {round}: the closure passed FREE_RMAX {rmax} or FREE_LMAX {lmax} (R {nexp}, pending {pend}) at tile sum {s} ({} layers, lambda {lambda}, f94 ties on {} greedy calls)", rset.len(), TIES.swap(0, std::sync::atomic::Ordering::Relaxed)); SHAPES.swap(0, std::sync::atomic::Ordering::Relaxed);
                if round == 0 || lambda == 0.0 { println!(": stop"); return; } lambda = if lambda < 1.0 / 4096.0 { 0.0 } else { lambda / 4.0 }; println!(": retry with lambda {lambda}"); continue 'retry; }
            if rset.len() % 64 == 0 { println!("  round {round} layer {} tile sum {s}: {} states, {nexp} so far, under the floor {fl:.4}", rset.len(), keep.len()); }
            rset.push((s, keep)); rflag.push(kfl); rwp.push(kwp); rw.push(kw);
            for (s2, k, b, w, wp, c, wce, wcp) in kids { lay.entry(s2).or_default().push((k, b, w, wp, c, wce, wcp)); }
            for x in lay.values_mut() { if x.len() > 1 << 22 { *x = merge(std::mem::take(x)); } }
        }
        if ncut > 0 { println!("round {round}: {ncut} states cut under the floor or at the stop are valued at the border"); }
        if round == 0 && !live.is_empty() { println!("round 0: {} decisions took the live move", LIVEN.load(std::sync::atomic::Ordering::Relaxed)); }
        if round == 0 && open0 > 0.0 { println!("round 0: {nopen} deviation moves expanded at weight {open0}; {ndev} expanded states are reached only through a deviation"); }
        if round == 0 && front { for (nm, v) in [("FREE_UNKNOWN", &mut fpol), ("FREE_UNKDEV", &mut fdev)] { v.sort_unstable(); v.dedup(); if let Ok(f) = std::env::var(nm) { let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect(); std::fs::write(&f, bytes).unwrap(); println!("round 0: {nm}: {} frontier boards written to {f}", v.len()); } else { println!("round 0: {nm} unset: {} frontier boards not written", v.len()); } }
            println!("round 0: frontier mass (policy weight at states without a live move) {um:.5}, their expansion weight {uw:.5}; {} policy boards, {} deviation-only boards", fpol.len(), fdev.len());
            println!("round 0: frontier mass by 64-sum band from 31744 (mean tile sum {:.1}): {}", us / um.max(1e-300), ub.iter().enumerate().filter(|x| *x.1 > 0.0).map(|(i, x)| format!("{}:{x:.4}", 31744 + 64 * i)).collect::<Vec<_>>().join(" ")); }
        if round == 0 && !front { if let (Some(u), Ok(f)) = (unk.as_ref(), std::env::var("FREE_UNKNOWN")) { let mut v = u.lock().unwrap(); v.sort_unstable(); v.dedup(); let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect(); std::fs::write(&f, bytes).unwrap(); println!("round 0: {} boards without a live move written to {f}", v.len()); } }
        drop(std::mem::take(&mut pol)); let nr: usize = rset.iter().map(|x| x.1.len()).sum(); let t1 = t0.elapsed().as_secs_f64();
        if let Ok(f) = std::env::var("FREE_STOPDUMP") { if round == 0 {
            let mut sb: Vec<u64> = rset.par_iter().filter(|x| x.0 + 4 >= stop).flat_map_iter(|(s, st)| { let s = *s; let t = &t; st.iter().filter(|x| x.2 < 254).flat_map(move |&(_, b, _)| {
                let mut o: Vec<u64> = Vec::new(); for d in 0..4 { let (x, _) = t.mv(b, d); if x == b || n11(x) >= 2 { continue; }
                    for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } for tile in [1u64, 2u64] { if s + 2 * tile >= stop { o.push(x | tile << (4 * c)); } } } } o }).collect::<Vec<u64>>() }).collect();
            sb.par_sort_unstable(); sb.dedup(); let bytes: Vec<u8> = sb.iter().flat_map(|x| x.to_le_bytes()).collect(); std::fs::write(&f, bytes).unwrap(); println!("round 0: {} distinct real stop boards written to {f}", sb.len()); } }
        // (2) backward solve: values (V_L, V_U) per layer, the layers of s+2 and s+4 kept
        let mut vals: BTreeMap<u64, Vec<(f32, f32)>> = BTreeMap::new(); let idx: BTreeMap<u64, usize> = rset.iter().enumerate().map(|(i, x)| (x.0, i)).collect();
        let (mut cert, mut chg, mut ndec) = (0u64, 0u64, 0u64); let mut pist = [[0u64; 4]; 2]; let mut pwid = [0f64; 2]; let mut newpol: Vec<(u64, u8, [u8; 4])> = Vec::with_capacity(nr);
        let mut rootk: BTreeMap<u64, Vec<u64>> = BTreeMap::new(); for &b in &roots { rootk.entry(tsum(b)).or_default().push(key(b)); }
        let dpre = std::env::var("FREE_DUMP").ok(); let mut dumpf = dpre.as_ref().map(|p| std::io::BufWriter::new(std::fs::File::create(format!("{p}_r{round}.bin")).unwrap()));
        let refk: u64 = (nr as u64 / 1000).max(1); let mut ndump = 0u64; let mut refs: Vec<String> = Vec::new();
        let (mut rl, mut ru, mut rmiss) = (0f64, 0f64, 0usize); let mut smass = [0f64; 4]; let mut smap: std::collections::HashMap<u64, (f64, f64)> = std::collections::HashMap::new(); let mut pres: Vec<(f64, f64, f64)> = vec![(0.0, 1.0, 0.0); probes.len()];
        for li in (0..rset.len()).rev() {
            let (s, ref st) = rset[li];
            let cutv = |s2: u64, k: u64, rb: u64| -> (f32, f32) { if pim { return if s2 >= stop { match sexact(rb) { Some(v) => (v, v), None if strict => (0.0, 1.0), None => { let v = sval(rb).unwrap_or_else(|| wb(s2)); (v, v) } } } else { (0.0, 1.0) }; } if missb { return (wb(s2), 1.0); } match cutset.get(&s2) { Some(c) if c.binary_search(&k).is_ok() => (wb(s2), 1.0), _ => (0.0, 1.0) } };
            let look = |s2: u64, k: u64, rb: u64| -> (f32, f32) { match (idx.get(&s2), vals.get(&s2)) { (Some(&j), Some(vv)) => match rset[j].1.binary_search_by_key(&k, |x| x.0) { Ok(p) => vv[p], Err(_) => cutv(s2, k, rb) }, _ => cutv(s2, k, rb) } };
            let res: Vec<((f32, f32), u8, bool, [u8; 4], u8, u8, u8, f32, (f32, f32, f32, u8))> = st.par_iter().enumerate().map(|(si, &(_, b, played))| {
                if played == 255 { return ((0.0, 0.0), 255, true, [0u8; 4], 0, 0, 0, 0.0, (0.0, 0.0, 0.0, 0)); } if played == 254 { return ((0.0, 1.0), 254, true, [0u8; 4], 0, 0, 0, 0.0, (0.0, 0.0, 0.0, 0)); }
                let mut q: Vec<(usize, f32, f32)> = Vec::with_capacity(4);
                for d in 0..4 { let (x, _) = t.mv(b, d); if x == b { continue; } if n11(x) >= 2 { q.push((d, 1.0, 1.0)); continue; } if stop12 && n11(x) >= 1 { let v = wb(tsum(x)); q.push((d, v, v)); continue; }
                    let ne = (0..16).filter(|&c| (x >> (4 * c)) & 15 == 0).count() as f32; let (mut l, mut u) = (0f32, 0f32);
                    for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let (cl, cu) = look(s + 2 * tile, key(x | tile << (4 * c)), x | tile << (4 * c)); l += pp / ne * cl; u += pp / ne * cu; } }
                    q.push((d, l, u)); }
                let pl = q.iter().find(|x| x.0 == played as usize).map(|x| x.1).unwrap_or(-1.0);
                let best = q.iter().cloned().fold((played as usize, pl, 0f32), |acc, x| if x.1 > acc.1 + 1e-6 { x } else { acc });
                let bu = q.iter().map(|x| x.2).fold(0f32, f32::max); let bl = q.iter().map(|x| x.1).fold(0f32, f32::max);
                let ok = q.iter().all(|x| x.0 == best.0 || x.2 <= best.1);
                // policy and gaps by rank (see ranked)
                let mut dk: Vec<u64> = q.iter().map(|x| key(t.mv(b, x.0).0)).collect(); dk.sort_unstable(); dk.dedup();
                let rof = |d: usize| dk.binary_search(&key(t.mv(b, d).0)).unwrap();
                let bmask: u8 = 1 << rof(best.0); let nmask: u8 = q.iter().filter(|x| x.1 >= best.1 - 1e-4).fold(0u8, |m, x| m | 1 << rof(x.0)); let pmask: u8 = 1 << rof(played as usize); let gain = best.1 - pl;
                let rk = ranked(&t, b); let mut gaps = [0u8; 4]; let mut br = 0usize;
                for (j, &(_, d)) in rk.iter().enumerate() { if d == best.0 { br = j; } if let Some(x) = q.iter().find(|x| x.0 == d) { if d != best.0 && x.2 > best.1 + 1e-6 { gaps[j] = ((x.2 - best.1).min(1.0) * 255.0).ceil() as u8; } } }
                let pq = q.iter().find(|x| x.0 == played as usize).map(|x| (x.1, x.2)).unwrap(); let pr = rof(played as usize);
                let alt = q.iter().filter(|x| rof(x.0) != pr).fold(None::<(usize, f32)>, |acc, x| match acc { Some(a) if a.1 >= x.1 => Some(a), _ => Some((x.0, x.1)) });
                let pif = match alt { Some((ad, al)) => (al, pq.0, pq.1, 1u8 << rof(ad)), None => (0.0, pq.0, pq.1, 0u8) };
                let vv = if pim { if unks && (rflag[li][si] >> 1) & 1 == 0 { (0.0, 1.0) } else { pq } } else { (bl, bu) };
                (vv, br as u8, ok, gaps, bmask, nmask, pmask, gain, pif) }).collect();
            if round == 0 && pim && smiss.is_some() && s + 4 >= stop { let (pv, wv) = (&rwp[li], &rw[li]);
                let part: Vec<([f64; 4], Vec<(u64, f64, f64)>)> = st.par_iter().enumerate().map(|(i, &(k, b, played))| { let mut a = [0f64; 4]; let mut mb: Vec<(u64, f64, f64)> = Vec::new(); if played >= 254 { return (a, mb); }
                    let (wp, w) = (pv[i] as f64, wv[i] as f64); let allm = extrak.binary_search(&k).is_ok();
                    for e in 0..4 { let g = if e == played as usize || allm { 1.0 } else if open0 > 0.0 && wp > 0.0 { open0 } else { 0.0 }; if g <= 0.0 { continue; }
                        let (x, _) = t.mv(b, e); if x == b || n11(x) >= 2 { continue; } let pw = if e == played as usize { wp } else { 0.0 }; let ne = (0..16).filter(|&c| (x >> (4 * c)) & 15 == 0).count() as f64;
                        for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9), (2u64, 0.1)] { if s + 2 * tile < stop { continue; } let ch = x | tile << (4 * c); let (mp, mw) = (pw * pp / ne, w * g * pp / ne);
                            if stv.binary_search_by_key(&ch, |y| y.0).is_ok() { a[0] += mp; a[2] += mw; } else { a[1] += mp; a[3] += mw; mb.push((ch, mp, mw)); } } } }
                    (a, mb) }).collect();
                for (a, mb) in part { for j in 0..4 { smass[j] += a[j]; } for (ch, mp, mw) in mb { let e = smap.entry(ch).or_insert((0.0, 0.0)); e.0 += mp; e.1 += mw; } } }
            if let Some(f) = dumpf.as_mut() { use std::io::Write; let mut buf: Vec<u8> = Vec::with_capacity(10 * res.len());
                for (i, r) in res.iter().enumerate() { if r.1 >= 254 { continue; } buf.extend_from_slice(&st[i].0.to_le_bytes()); buf.push(r.4); buf.push(r.5); ndump += 1;
                    if ndump % refk == 0 { let sy = (ndump / refk) as usize % 8; let b2 = fsym(st[i].1, sy);
                        let lg: Vec<usize> = (0..4).filter(|&d| t.mv(b2, d).0 != b2).collect(); let mut dk: Vec<u64> = lg.iter().map(|&d| key(t.mv(b2, d).0)).collect(); dk.sort_unstable(); dk.dedup();
                        let dirs = |m: u8| -> u8 { lg.iter().filter(|&&d| m >> dk.binary_search(&key(t.mv(b2, d).0)).unwrap() & 1 == 1).fold(0u8, |a, &d| a | 1 << d) };
                        refs.push(format!("{b2:016x} {:016x} {} {}", key(b2), dirs(r.4), dirs(r.5))); } }
                f.write_all(&buf).unwrap(); }
            if round == 0 { if let Some(g) = gdump.as_mut() { use std::io::Write; let mut buf: Vec<u8> = Vec::new(); let fl = &rflag[li];
                for (i, r) in res.iter().enumerate() { if r.1 >= 254 { continue; }
                    if pim { if fl[i] & 1 == 0 { continue; } if let Some(bd) = bdump.as_mut() { bd.write_all(&st[i].0.to_le_bytes()).unwrap(); bd.write_all(&st[i].1.to_le_bytes()).unwrap(); } let (qa, ql, qu, am) = r.8; buf.extend_from_slice(&st[i].0.to_le_bytes()); buf.push(am); buf.push(r.6); buf.push(fl[i] >> 1);
                        for x in [qa, ql, qu, rwp[li][i]] { buf.extend_from_slice(&x.to_le_bytes()); }
                        let lv = (fl[i] >> 1) as usize; pist[lv][0] += 1; if am != 0 { if qa > qu { pist[lv][1] += 1; } if qa > ql + 1e-2 { pist[lv][2] += 1; } if qa > ql + 1e-3 { pist[lv][3] += 1; } } pwid[lv] += (qu - ql) as f64; continue; }
                    buf.extend_from_slice(&st[i].0.to_le_bytes()); buf.push(r.4); buf.push(r.6); buf.extend_from_slice(&r.7.to_le_bytes()); }
                g.write_all(&buf).unwrap(); } }
            for (i, r) in res.iter().enumerate() { if r.1 < 254 { ndec += 1; cert += r.2 as u64; chg += (ranked(&t, st[i].1)[r.1 as usize].1 != st[i].2 as usize) as u64; newpol.push((st[i].0, r.1, r.3)); } }
            if let Some(rk) = rootk.get(&s) { for &k in rk { match st.binary_search_by_key(&k, |x| x.0) { Ok(p) => { rl += res[p].0 .0 as f64 * w0; ru += res[p].0 .1 as f64 * w0; } Err(_) => rmiss += 1 } } }
            vals.insert(s, res.into_iter().map(|r| r.0).collect());
            for (pi, &(_, af)) in probes.iter().enumerate() { if tsum(af) + 2 != s { continue; }
                if n11(af) >= 2 { pres[pi] = (1.0, 1.0, 1.0); continue; }
                let look2 = |s2: u64, k: u64| -> Option<(f32, f32)> { match (idx.get(&s2), vals.get(&s2)) { (Some(&j), Some(vv)) => rset[j].1.binary_search_by_key(&k, |x| x.0).ok().map(|p| vv[p]), _ => None } };
                let ne = (0..16).filter(|&c| (af >> (4 * c)) & 15 == 0).count() as f64; let (mut l, mut u, mut h) = (0f64, 0f64, 0f64);
                for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9), (2u64, 0.1)] { let q = pp / ne; match look2(tsum(af) + 2 * tile, key(af | tile << (4 * c))) { Some((cl, cu)) => { l += q * cl as f64; u += q * cu as f64; h += q; } None => { let (cl, cu) = cutv(tsum(af) + 2 * tile, key(af | tile << (4 * c)), af | tile << (4 * c)); l += q * cl as f64; u += q * cu as f64; } } } }
                pres[pi] = (l, u, h); }
            vals.retain(|&k, _| k <= s + 4);
        }
        assert!(rmiss == 0, "{rmiss} roots not in R");
        if let Some(p) = dpre.as_ref() { drop(dumpf.take()); std::fs::write(format!("{p}_r{round}_ref.txt"), refs.join("\n") + "\n").unwrap(); println!("round {round}: dump {p}_r{round}.bin: {ndump} decision states, {} reference rows", refs.len()); }
        if pim && gdump.is_some() { for lv in 0..2 { let p = pist[lv]; println!("round {round} PI, {} states with policy weight, move from {}: certified override (Q_L alt > Q_U played) {} ({:.5}); Q_L alt > Q_L played + 1e-2: {} ({:.5}); + 1e-3: {} ({:.5}); mean width of the played move {:.5}",
            p[0], if lv == 1 { "FREE_POLICY" } else { "f94" }, p[1], p[1] as f64 / p[0].max(1) as f64, p[2], p[2] as f64 / p[0].max(1) as f64, p[3], p[3] as f64 / p[0].max(1) as f64, pwid[lv] / p[0].max(1) as f64); } }
        if !stv.is_empty() { let (h, m) = (SHIT.swap(0, std::sync::atomic::Ordering::Relaxed), SMISS.swap(0, std::sync::atomic::Ordering::Relaxed)); println!("round {round}: stop lookups with an exact value {h}, without {m} ({:.4} exact)", h as f64 / (h + m).max(1) as f64); }
        if let (Some(f), true) = (smiss.as_ref(), round == 0 && pim) {
            println!("round {round}: reach at the stop a root, policy weight: exact {:.5}, without {:.5} ({:.4} of it without); expansion weight: exact {:.5}, without {:.5} ({:.4} without); {} distinct boards without", smass[0], smass[1], smass[1] / (smass[0] + smass[1]).max(1e-300), smass[2], smass[3], smass[3] / (smass[2] + smass[3]).max(1e-300), smap.len());
            let mut v: Vec<(u64, (f64, f64))> = smap.drain().collect(); v.sort_by(|p, q| (q.1).0.partial_cmp(&(p.1).0).unwrap().then((q.1).1.partial_cmp(&(p.1).1).unwrap()));
            let bytes: Vec<u8> = v.iter().flat_map(|(b, (p, w))| { let mut x = b.to_le_bytes().to_vec(); x.extend_from_slice(&p.to_le_bytes()); x.extend_from_slice(&w.to_le_bytes()); x }).collect(); std::fs::write(f, bytes).unwrap(); }
        newpol.par_sort_unstable_by_key(|x| x.0); pol = newpol;
        println!("round {round}: f94 ties between different afterstates on {} greedy calls", TIES.swap(0, std::sync::atomic::Ordering::Relaxed));
        println!("round {round}: lambda {lambda}, R {nr} states ({ndec} decisions, {nopen} open-move expansions), {} layers; closure, policy weight: won {won:.5} dead {dead:.5} under the floor {fl:.5}; roots V_L {rl:.5} V_U {ru:.5} width {:.5}; certified {:.4}, changed {:.4}; {t1:.0} s closure, {:.0} s solve",
            rset.len(), ru - rl, cert as f64 / ndec.max(1) as f64, chg as f64 / ndec.max(1) as f64, t0.elapsed().as_secs_f64() - t1);
        if round == 0 { println!("round 0: clean masses (policy weight through live moves only, clean expansion weight at or over the floor): won {cwon:.6} dead {cdead:.6} under the floor {cfl:.6} unknown {cunk:.6}; sum {:.6}", cwon + cdead + cfl + cunk); }
        println!("round {round}: {} merges joined real boards of different shapes", SHAPES.swap(0, std::sync::atomic::Ordering::Relaxed));
        for (pi, (lab, af)) in probes.iter().enumerate() { println!("probe {lab} {af:016x}: V_L {:.5} V_U {:.5} held {:.4}", pres[pi].0, pres[pi].1, pres[pi].2); }
        if ru - rl <= gapstop { println!("root width {:.5} at or under FREE_GAP {gapstop}: stop", ru - rl); break 'rounds; }
        break 'retry; } }
}
