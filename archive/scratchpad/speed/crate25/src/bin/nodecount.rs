//! nodecount POOL BOARDS CPROB DEPTHS (architecture agent, 2026-11-23): the size of the search tree per move, for sizing a
//! structure-pruned deeper search. No network: the counts do not depend on values (probability pruning as in search.rs:
//! a branch under CPROB is searched one ply further only; the chance nodes are shared by board and remaining depth, as the
//! tables of the fast path share them; leaves are counted once per afterstate, as the card dedups them).
//! Cuts: none; "row" = no move that changes a cell of the row of the largest tile; "big" = no move that changes the cells of
//! the largest and second largest tiles. As G2048_FREEZE: a merge with reward >= the second largest tile is allowed, and when
//! every legal move is cut, all are searched.
use g2048::board::*;
use std::collections::HashSet;

struct C<'a> { t: &'a Tables, cprob: f32, mask: u64, rmin: u32, chance: HashSet<(u64, u32)>, leaves: HashSet<u64>, maxn: u64, cap: u64, unshared: u64 }
impl<'a> C<'a> {
    fn ok(&self, s: u64) -> [Option<(u64, u32)>; 4] {
        let mut m = [None; 4]; let mut any = false;
        for d in 0..4 { let (x, r) = self.t.mv(s, d); if x == s { continue; } if self.mask == 0 || (x ^ s) & self.mask == 0 || r >= self.rmin { m[d] = Some((x, r)); any = true; } }
        if !any { for d in 0..4 { let (x, r) = self.t.mv(s, d); if x != s { m[d] = Some((x, r)); } } }
        m
    }
    fn max(&mut self, s: u64, depth: u32, p: f32) {
        if self.chance.len() as u64 + self.leaves.len() as u64 > self.cap { return; }
        self.maxn += 1;
        for mv in self.ok(s).into_iter().flatten() { let x = mv.0; if depth == 0 { self.leaves.insert(x); } else { self.chance(x, depth, p); } }
    }
    fn chance(&mut self, x: u64, depth: u32, p: f32) {
        let depth = if depth > 1 && self.cprob > 0.0 && p < self.cprob { 1 } else { depth };
        match pkey(x, depth, p, self.cprob) { Some(k) => { if !self.chance.insert((x, k)) { return; } } None => { self.unshared += 1; } }
        let ne = count_empty(x) as f32;
        for i in 0..16 { if (x >> (4 * i)) & 0xF != 0 { continue; }
            for (tile, q) in [(1u64, 0.9f32), (2u64, 0.1f32)] { self.max(x | tile << (4 * i), depth - 1, p * q / ne); } }
    }
}
/// the key of a chance node in the fast path's table (search.rs pkey): depth under 3 alone; depth 3 with the two cut bits of its
/// children; depth 4 to 7 with the exact path probability; depth 8 and more not shared (None)
fn pkey(a: u64, depth: u32, prob: f32, cprob: f32) -> Option<u32> {
    if depth < 3 || !(cprob > 0.0) { return Some(depth); }
    if depth == 3 { let ne = count_empty(a) as f32; return Some(3 | ((prob * 0.9f64 as f32 / ne < cprob) as u32) << 8 | ((prob * 0.1f64 as f32 / ne < cprob) as u32) << 9); }
    if depth >= 8 || !(prob <= 1.0) { return None; }
    Some(prob.to_bits() | (depth - 4) << 30)
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let nb: usize = a[2].parse().unwrap(); let cprob: f32 = a[3].parse().unwrap();
    let depths: Vec<u32> = a[4].split(',').map(|v| v.parse().unwrap()).collect();
    let t = Tables::new(); let cap = 30_000_000u64;
    let step = (pool.len() / nb).max(1);
    let boards: Vec<u64> = pool.iter().step_by(step).take(nb).copied().collect();
    println!("pool {} | {} boards | cprob {} | mean empty cells {:.2}", a[1], boards.len(), cprob, boards.iter().map(|&b| count_empty(b) as f64).sum::<f64>() / boards.len() as f64);
    for &d in &depths { for cut in ["none", "row", "big"] {
        let (mut ch, mut lv, mut capped) = (Vec::new(), Vec::new(), 0);
        for &b in &boards {
            let cells: Vec<(u64, usize)> = (0..16).map(|i| ((b >> (4 * i)) & 0xF, i)).collect();
            let mut srt = cells.clone(); srt.sort_by(|x, y| y.cmp(x));
            let (mask, rmin) = match cut {
                "row" => { let r = srt[0].1 / 4; (0xFFFFu64 << (16 * r), 1u32 << srt[1].0) }
                "big" => { ((0xFu64 << (4 * srt[0].1)) | (0xFu64 << (4 * srt[1].1)), 1u32 << srt[1].0) }
                _ => (0, 0) };
            let mut c = C { t: &t, cprob, mask, rmin, chance: HashSet::new(), leaves: HashSet::new(), maxn: 0, cap, unshared: 0 };
            // the root: a max node at the board, `d` plies (depth d-1 below each first move, as choose(b, ply) does)
            c.max(b, d - 1, 1.0);
            if c.chance.len() as u64 + c.leaves.len() as u64 > cap { capped += 1; }
            ch.push((c.chance.len() as u64 + c.unshared) as f64); lv.push(c.leaves.len() as f64);
        }
        let mean = |v: &Vec<f64>| v.iter().sum::<f64>() / v.len() as f64;
        let mut s = lv.clone(); s.sort_by(|x, y| x.partial_cmp(y).unwrap());
        println!("ply {} cut {:4}: chance nodes {:.0}, leaves mean {:.0}, median {:.0}, p90 {:.0}{}", d, cut, mean(&ch), mean(&lv), s[s.len() / 2], s[s.len() * 9 / 10], if capped > 0 { format!(" ({} boards capped)", capped) } else { String::new() });
    } }
}
