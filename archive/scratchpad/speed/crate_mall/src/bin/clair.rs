//! clair (Lean agent, 2026-11-24): the information-relaxation bound with zero penalty at full size, from late
//! arrival boards. For each arrival board and each of K sampled spawn sequences, the whole sequence is revealed
//! first: spawn t takes the k-th empty cell in reading order, k = floor(u_t x empties), and is a 4 when f_t < 0.1.
//! A depth-first search over the moves decides whether some move sequence makes a tile 32768 against that spawn
//! sequence (Brown, Smith and Sun 2010 with W = 0: the mean of that indicator over sequences is an upper bound of
//! the optimal win probability). The board fixes the step (the tile sum after t spawns does not depend on the
//! moves), so failed boards are memoised by the board alone. A search that passes BUDGET nodes is "unresolved" and
//! counts as a win in the bound.
//!   clair TRACE[,TRACE..] NARR K BUDGET SEED     arrivals: the first board of a game with 1024..16384 all present
//! Prints one line per arrival (hex, wins, unresolved, nodes) and a summary line.
use g2048::board::{Board, Tables, count_empty, max_exp};
use std::collections::HashSet;

fn tsum(b: Board) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e > 0 { 1u64 << e } else { 0 } }).sum() }
fn has(b: Board, e: u64) -> bool { (0..16).any(|i| (b >> (4 * i)) & 15 == e) }

struct Ctx<'a> { t: &'a Tables, u: Vec<u64>, four: Vec<bool>, cum: Vec<u64>, fail: HashSet<Board>, nodes: u64, budget: u64, over: bool }

fn place(a: Board, u: u64, four: bool) -> Board {
    let mut x = a; x |= (x >> 2) & 0x3333_3333_3333_3333; x |= x >> 1;
    let mut em = !x & 0x1111_1111_1111_1111; let n = em.count_ones() as u64;
    let mut k = (u * n) >> 32; while k > 0 { em &= em - 1; k -= 1; }
    a | ((if four { 2u64 } else { 1u64 }) << em.trailing_zeros())
}
fn pairs(b: Board) -> u32 {
    let mut p = 0; let c = |i: usize| (b >> (4 * i)) & 15;
    for r in 0..4 { for q in 0..4 { let i = 4 * r + q; let v = c(i); if v == 0 { continue; }
        if q < 3 && c(i + 1) == v { p += 1; } if r < 3 && c(i + 4) == v { p += 1; } } }
    p
}
fn corner(b: Board) -> u32 { let m = max_exp(b) as u64; [0usize, 3, 12, 15].iter().any(|&i| (b >> (4 * i)) & 15 == m) as u32 }

impl<'a> Ctx<'a> {
    fn dfs(&mut self, b: Board) -> bool {
        self.nodes += 1;
        if self.nodes > self.budget { self.over = true; return true; }
        if self.fail.contains(&b) { return false; }
        let s = tsum(b);
        let t = match self.cum.binary_search(&s) { Ok(t) => t, Err(_) => panic!("tile sum off the sequence") };
        if t >= self.u.len() { return false; }
        let mut ch: Vec<(i64, Board)> = Vec::with_capacity(4);
        for d in 0..4 {
            let (a, _) = self.t.mv(b, d);
            if a == b { continue; }
            if max_exp(a) >= 15 { return true; }
            let c = place(a, self.u[t], self.four[t]);
            ch.push((-(count_empty(c) as i64 * 8 + pairs(c) as i64 * 2 + corner(c) as i64 * 3), c));
        }
        ch.sort();
        for (_, c) in ch { if self.dfs(c) || self.over { return true; } }
        self.fail.insert(b);
        false
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let files: Vec<&str> = a[1].split(',').collect();
    let narr: usize = a[2].parse().unwrap(); let k: usize = a[3].parse().unwrap();
    let budget: u64 = a[4].parse().unwrap(); let seed: u64 = a[5].parse().unwrap();
    let mut arr: Vec<Board> = Vec::new();
    for f in &files {
        let bytes = std::fs::read(f).unwrap();
        let w: Vec<u64> = bytes.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut st = 0;
        for i in 0..w.len() {
            if w[i] != 0 { continue; }
            let g = &w[st..i]; st = i + 1;
            if g.len() < 6 { continue; }
            let alt = tsum(g[0]) == tsum(g[1]);
            let boards: Vec<Board> = if alt { g.iter().step_by(2).cloned().collect() } else { g.to_vec() };
            if let Some(&b) = boards.iter().find(|&&b| max_exp(b) < 15 && (10..15).all(|e| has(b, e))) { arr.push(b); }
        }
    }
    let mut rng = g2048::board::Rng(seed ^ 0x9e37_79b9_7f4a_7c15);
    // a fixed spread of arrivals: every n-th after a seeded rotation
    let n0 = arr.len(); let step = (n0 / narr).max(1); let off = rng.below(step as u32) as usize;
    let pick: Vec<Board> = (0..narr).map(|j| arr[(off + j * step) % n0]).collect();
    eprintln!("{} arrivals in the traces, {} picked, {} sequences each, budget {}", n0, pick.len(), k, budget);
    let t = Tables::new();
    let (mut wins, mut unres, mut tot) = (0usize, 0usize, 0usize);
    let child = std::thread::Builder::new().stack_size(1 << 30).spawn(move || {
        for b in pick {
            let (mut w, mut un, mut nodes) = (0, 0, 0u64);
            for _ in 0..k {
                let len = 3000; let mut u = Vec::with_capacity(len); let mut four = Vec::with_capacity(len);
                for _ in 0..len { let r = rng.next(); u.push(r >> 32); four.push((r & 0xFFFF) < 6554); }
                let mut cum = Vec::with_capacity(len + 1); let mut s = tsum(b); cum.push(s);
                for j in 0..len { s += if four[j] { 4 } else { 2 }; cum.push(s); }
                let mut c = Ctx { t: &t, u, four, cum, fail: HashSet::new(), nodes: 0, budget, over: false };
                let r = c.dfs(b); nodes += c.nodes;
                if c.over { un += 1; } else if r { w += 1; }
            }
            println!("{:016x} wins {} unresolved {} of {} nodes {}", b, w, un, k, nodes);
            wins += w; unres += un; tot += k;
        }
        println!("summary: {} sequences, resolved wins {:.4}, unresolved {:.4}, bound {:.4}", tot, wins as f64 / tot as f64, unres as f64 / tot as f64, (wins + unres) as f64 / tot as f64);
    }).unwrap();
    child.join().unwrap();
}
