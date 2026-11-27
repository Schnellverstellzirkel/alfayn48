//! survd (tech A 2026-11-26): exact survival over a short horizon. S_D(b) is the probability that the game is still alive after
//! D more moves under the play that maximizes that probability (spawn 2 with p 0.9, 4 with p 0.1, each empty cell alike).
//!   survd D BOARDS.txt     BOARDS.txt: one hex board per line (anything after the board is kept)
//! Prints "BOARD REST | S_D of L R U D (-1 = illegal) | best". The board to move counts as alive; S_0 = 1.
use g2048::board::Tables;
use std::collections::HashMap;
fn s(t: &Tables, b: u64, d: u32, memo: &mut Vec<HashMap<u64, f64>>) -> f64 {
    if d == 0 { return 1.0; }
    if let Some(&v) = memo[d as usize].get(&b) { return v; }
    let mut best = 0f64;
    for m in 0..4 { let a = t.mv(b, m).0; if a == b { continue; } let v = after(t, a, d, memo); if v > best { best = v; } }
    memo[d as usize].insert(b, best); best
}
// value of an afterstate with d moves left to survive (the move to it is the first of the d)
fn after(t: &Tables, a: u64, d: u32, memo: &mut Vec<HashMap<u64, f64>>) -> f64 {
    let e: Vec<usize> = (0..16).filter(|&i| (a >> (4 * i)) & 15 == 0).collect(); let n = e.len() as f64; let mut v = 0f64;
    for &i in &e { v += 0.9 / n * s(t, a | (1u64 << (4 * i)), d - 1, memo) + 0.1 / n * s(t, a | (2u64 << (4 * i)), d - 1, memo); }
    v
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let dd: u32 = a[1].parse().unwrap();
    for l in std::fs::read_to_string(&a[2]).unwrap().lines() {
        let mut it = l.splitn(2, ' '); let hx = it.next().unwrap(); let rest = it.next().unwrap_or("");
        let b = u64::from_str_radix(hx, 16).unwrap(); let mut memo: Vec<HashMap<u64, f64>> = (0..=dd).map(|_| HashMap::new()).collect();
        let q: Vec<f64> = (0..4).map(|m| { let x = t.mv(b, m).0; if x == b { -1.0 } else { after(&t, x, dd, &mut memo) } }).collect();
        let best = q.iter().cloned().fold(-1f64, f64::max);
        println!("{hx} {rest} | {:.6} {:.6} {:.6} {:.6} | {:.6}", q[0], q[1], q[2], q[3], best);
    }
}
