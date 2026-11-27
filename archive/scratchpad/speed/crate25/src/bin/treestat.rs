//! treestat TRACE EVERY (architecture agent, 2026-11-23, strategy ideas 6 and 8): structural statistics of the live search tree
//! on the boards to move of a --trace --tracex file (per game: board, afterstate, ..., last board, 0). No network.
//! Tree: the live depth rule (--plyempty 0:6,1:6,2:5, else 4-ply, cprob 0.05), chance nodes shared by (board, depth), leaves
//! counted once per afterstate, as nodecount.
//! Idea 6 (cross-move reuse): for consecutive boards to move t, t+1 of one game, the share of t+1's distinct leaves that were
//! leaves of t, and the share of t+1's (chance node, depth) pairs that were in t's tree.
//! Idea 8 (per-root folding of f94 reads): per root, 64 weight reads a leaf (8 patterns x 8 orientations); the share of those reads
//! whose (pattern, index) is distinct within the root's leaf set, i.e. the reads a per-root cache could not serve.
//! Every EVERY-th board to move is a root (both t and t+1 are taken there).
use g2048::{board::*, net};
use std::collections::HashSet;

fn ply_of(b: u64) -> u32 { match count_empty(b) { 0 | 1 => 6, 2 => 5, _ => 4 } }
struct C<'a> { t: &'a Tables, chance: HashSet<(u64, u32)>, leaves: HashSet<u64> }
impl<'a> C<'a> {
    fn max(&mut self, s: u64, depth: u32, p: f32) {
        for d in 0..4 { let (x, _) = self.t.mv(s, d); if x == s { continue; } if depth == 0 { self.leaves.insert(x); } else { self.chance(x, depth, p); } }
    }
    fn chance(&mut self, x: u64, depth: u32, p: f32) {
        let depth = if depth > 1 && p < 0.05 { 1 } else { depth };
        match pkey(x, depth, p, 0.05) { Some(k) => { if !self.chance.insert((x, k)) { return; } } None => {} }
        let ne = count_empty(x) as f32;
        for i in 0..16 { if (x >> (4 * i)) & 0xF != 0 { continue; } for (tile, q) in [(1u64, 0.9f32), (2u64, 0.1f32)] { self.max(x | tile << (4 * i), depth - 1, p * q / ne); } }
    }
}
fn tree(t: &Tables, b: u64) -> C<'_> { let mut c = C { t, chance: HashSet::new(), leaves: HashSet::new() }; c.max(b, ply_of(b) - 1, 1.0); c }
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
    let w: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let every: usize = a[2].parse().unwrap(); let t = Tables::new();
    let masks = net::M8;
    // per tile-sum band (24576, 28672, 30720, 31744, 32256, 32512): [roots, leaves, reused leaves, chance pairs, reused pairs, reads, distinct reads]
    let bands = [0u64, 24576, 28672, 30720, 31744, 32256, 32512];
    let mut acc = vec![[0f64; 7]; bands.len()];
    let mut games = 0; let mut g: Vec<u64> = Vec::new();
    for &x in &w {
        if x != 0 { g.push(x); continue; }
        games += 1; let boards: Vec<u64> = g.iter().step_by(2).copied().collect(); g.clear();
        let mut i = 0;
        while i + 1 < boards.len() { if i % every != 0 { i += 1; continue; }
            let (b0, b1) = (boards[i], boards[i + 1]);
            let (c0, c1) = (tree(&t, b0), tree(&t, b1));
            let k = bands.iter().rposition(|&s| net::tile_sum(b1) >= s).unwrap();
            let lr = c1.leaves.iter().filter(|x| c0.leaves.contains(x)).count();
            let cr = c1.chance.iter().filter(|x| c0.chance.contains(x)).count();
            let mut dist: HashSet<(u8, u32)> = HashSet::new();
            for &l in &c1.leaves { for o in net::syms(l) { for (p, m) in masks.iter().enumerate() { dist.insert((p as u8, pext(o, *m) as u32)); } } }
            let e = &mut acc[k];
            e[0] += 1.0; e[1] += c1.leaves.len() as f64; e[2] += lr as f64; e[3] += c1.chance.len() as f64; e[4] += cr as f64; e[5] += 64.0 * c1.leaves.len() as f64; e[6] += dist.len() as f64;
            i += 1;
        }
    }
    println!("{} games of {}, every {}th board to move", games, a[1], every);
    for (k, e) in acc.iter().enumerate() { if e[0] == 0.0 { continue; }
        println!("tile sum >= {:5}: {:6.0} roots | leaves {:7.0} a root, {:5.1}% were leaves of the move before | chance nodes {:6.0}, {:5.1}% in the tree before | f94 reads distinct within the root {:5.1}%",
            bands[k], e[0], e[1] / e[0], 100.0 * e[2] / e[1], e[3] / e[0], 100.0 * e[4] / e[3], 100.0 * e[6] / e[5]); }
}
fn pext(x: u64, m: u64) -> u64 { let (mut r, mut bit, mut mm) = (0u64, 0u32, m); while mm != 0 { let low = mm & mm.wrapping_neg(); if x & low != 0 { r |= 1 << bit; } bit += 1; mm ^= low; } r }
