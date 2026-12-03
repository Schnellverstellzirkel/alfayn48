//! blku: the REAL game on a listed set of arrangements, across the stages (journal 2026-11-15 03:50).
//! The chain = every tile of 2^g and more, with its value and its real merges (a doubled chain tile is allowed).
//! An arrangement = the chain tiles in place (up to the 8 turns). The other cells hold tiles below 2^g (the content).
//! A move that leads to an arrangement outside the list is worth 0, and a tile 2^target is worth 1. Nothing else is
//! invented: no win rule, no home rule. The value is the exact probability to make the target tile for a player who
//! must stay inside the list, so it is a lower bound of the real optimum, and real play that stays inside the list
//! is a strategy of this game.
//! Families: arrangements with the same chain values share their layers. The layers follow the TOTAL tile sum S,
//! which grows by 2 or 4 at every move: a family of chain sum cs holds, at S, the contents of half-sum (S - cs) / 2.
//! Regimes (2026-11-15 08:30): the threshold g may depend on the total tile sum (`gsteps`: from S0 use g0, from S1
//! use g1, ...). A move keeps the tile sum, so a state and its afterstates share their regime; only a spawn can cross
//! into the next regime, and pass A looks such successors up one by one.
use crate::blkl::{ge_mask, Val, write_sparse_z, ZLayer};
use crate::blkt::*;
use rayon::prelude::*;
use std::arch::x86_64::{_pdep_u64, _pext_u64};

/// the chance that the board still has a legal move after one spawn (an afterstate always has an empty cell; with two or more a move
/// stays legal, so only a single empty cell can kill: the spawned 2 or 4 must find an equal neighbour, or the board some other pair)
/// four cheap features of an afterstate for the exit value of --exitval lin (Lean agent, 2026-11-27; the same as SQ/pi/feat.py):
/// empty cells (capped at 4), the largest tile in a corner (1 or 0), rows and columns whose nonzero tiles both rise and fall (capped
/// at 3), surv1; the caps keep the linear terms inside the data of st11k's round 0 pool (empty 1 to 4; value by breaks 1.00, 0.74, 0.27,
/// then 0.06 and below)
#[inline(always)] pub fn lin_feats(b: u64) -> [f32; 4] {
    let z = !(b | (b >> 1) | (b >> 2) | (b >> 3)) & LOW; let t = |i: u32| ((b >> (4 * i)) & 15) as u8;
    let mut mx = 0u8; for i in 0..16 { mx = mx.max(t(i)); }
    let home = (t(0) == mx || t(3) == mx || t(12) == mx || t(15) == mx) as u8 as f32; let mut br = 0u32;
    for k in 0..8u32 { let (mut p, mut inc, mut dec) = (0u8, false, false);
        for j in 0..4u32 { let v = t(if k < 4 { 4 * k + j } else { 4 * j + (k - 4) }); if v == 0 { continue; }
            if p != 0 { if v > p { inc = true } else if v < p { dec = true } } p = v; }
        br += (inc && dec) as u32; }
    [z.count_ones().min(4) as f32, home, br.min(3) as f32, surv1(b)] }
#[inline(always)] pub fn surv1(b: u64) -> f32 { let z = !(b | (b >> 1) | (b >> 2) | (b >> 3)) & LOW; if z.count_ones() != 1 { return 1.0; }
    let pos = z.trailing_zeros() / 4; let pair = |c: u64| -> bool { let h = c ^ (c >> 4); let hz = !(h | (h >> 1) | (h >> 2) | (h >> 3)) & LOW & 0x0FFF0FFF0FFF0FFF;
        let v = c ^ (c >> 16); let vz = !(v | (v >> 1) | (v >> 2) | (v >> 3)) & LOW & 0x0000FFFFFFFFFFFF; (hz | vz) != 0 };
    let (a, d) = (pair(b | 1u64 << (4 * pos)), pair(b | 2u64 << (4 * pos))); (if a { p2() } else { 0.0 }) + (if d { p4() } else { 0.0 }) }
#[inline(always)] fn has(b: u64, v: u64) -> bool { if v >= 16 { return false; } let z = b ^ (v * LOW); let y = z | (z >> 1) | (z >> 2) | (z >> 3); (!y & LOW) != 0 }
/// The final cascade has started: two tiles of the same value w >= v, and every value above w up to 14 present once.
/// (Two 1024s in the middle of an earlier large merge do not count.)
pub fn doubled(b: u64, v: u64) -> bool { doubled_t(b, v, 15) }
/// The same for a solve that ends when the tile 2^target is made (target under 15: the tiles above it are walls).
pub fn doubled_t(b: u64, v: u64, target: u64) -> bool { let mut cnt = [0u8; 16]; for i in 0..16 { cnt[((b >> (4 * i)) & 15) as usize] += 1; }
    let t = target as usize; (v as usize..t).any(|w| cnt[w] == 2 && (w + 1..t).all(|u| cnt[u] == 1)) }
/// Exact Cascade-Connectivity Terminal Condition (--dupadj):
/// True iff there exists w in v..target with cnt[w]==2, cnt[u]==1 for all u in w+1..target,
/// AND the two w-tiles are orthogonally adjacent (spawn-proof merge!),
/// AND (if w+1 < target) at least one w-tile is orthogonally adjacent to (w+1),
/// AND every consecutive pair (u, u+1) for u in (w+1)..(target-1) is orthogonally adjacent.
#[inline(always)]
pub fn doubled_t_adj(b: u64, v: u64, target: u64) -> bool {
    let adj = |p1: usize, p2: usize| -> bool {
        (p1 / 4).abs_diff(p2 / 4) + (p1 % 4).abs_diff(p2 % 4) == 1
    };
    let mut cnt = [0u8; 16];
    let mut pos1 = [0u8; 16];
    let mut pos2 = [0u8; 16];
    for i in 0..16usize {
        let e = ((b >> (4 * i)) & 15) as usize;
        if cnt[e] == 0 { pos1[e] = i as u8; }
        else if cnt[e] == 1 { pos2[e] = i as u8; }
        cnt[e] += 1;
    }
    let t = target as usize;
    for w in (v as usize)..t {
        if cnt[w] == 2 && (w + 1..t).all(|u| cnt[u] == 1) {
            let wa = pos1[w] as usize;
            let wb = pos2[w] as usize;
            if !adj(wa, wb) { continue; }
            if w + 1 < t {
                let pn = pos1[w + 1] as usize;
                let top4_border = |top: usize| -> bool {
                    let p0 = pos1[top] as usize;
                    let p1 = pos1[top - 1] as usize;
                    let p2 = pos1[top - 2] as usize;
                    let p3 = pos1[top - 3] as usize;
                    let r0 = p0 / 4;
                    let c0 = p0 % 4;
                    ((r0 == 0 || r0 == 3) && p1 / 4 == r0 && p2 / 4 == r0 && p3 / 4 == r0)
                        || ((c0 == 0 || c0 == 3) && p1 % 4 == c0 && p2 % 4 == c0 && p3 % 4 == c0)
                };
                let link_w = adj(wa, pn)
                    || adj(wb, pn)
                    || (w == 10 && t == 15 && (adj(wa, pos1[14] as usize) || adj(wb, pos1[14] as usize)) && top4_border(14))
                    || (w == 11 && t == 16 && (adj(wa, pos1[15] as usize) || adj(wb, pos1[15] as usize)) && top4_border(15));
                if !link_w { continue; }
                let mut ok = true;
                for u in (w + 1)..(t - 1) {
                    let pu = pos1[u] as usize;
                    let pnext = pos1[u + 1] as usize;
                    // In DPDF, 10(1K) sits under 14(16K) (pre-32K) or 11(2K) sits under 15(32K) (K=9 post-32K),
                    // which only guarantees a safe across-row merge when the top-4 wall sits on a border row/col!
                    let link_ok = adj(pu, pnext)
                        || (u == 10 && t == 15 && adj(pu, pos1[14] as usize) && top4_border(14))
                        || (u == 11 && t == 16 && adj(pu, pos1[15] as usize) && top4_border(15));
                    if !link_ok { ok = false; break; }
                }
                if !ok { continue; }
            }
            return true;
        }
    }
    false
}
/// Chance that the new tile is a 4 (0.1 in the game). The laboratory can change it with G2048_P4.
pub fn p4() -> f32 { static P: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); *P.get_or_init(|| std::env::var("G2048_P4").ok().and_then(|v| v.parse().ok()).unwrap_or(0.1)) }
#[inline(always)] pub fn p2() -> f32 { 1.0 - p4() }
/// the eight turns of a pattern (cells that must hold a given value) as (mask, pattern) pairs
pub fn pattern8(p: u64) -> Vec<(u64, u64)> { (0..8).map(|t| { let q = fsym(p, t); let mut m = 0u64; for i in 0..16 { if (q >> (4 * i)) & 15 != 0 { m |= 15u64 << (4 * i); } } (m, q) }).collect() }
#[inline(always)] pub fn fits(b: u64, pats: &[(u64, u64)]) -> bool { pats.iter().any(|&(m, q)| b & m == q) }
/// Relabelling of the parked large tiles: a board with exactly three tiles of 2048 and more, all different, read as
/// 16384 8192 4096. The unit "make a 2048 beside three parked tiles" then serves every stage of the game. None when the
/// board already has that form or does not fit.
pub fn rel3(b: u64) -> Option<u64> { let mut big: Vec<(u64, usize)> = (0..16).filter_map(|i| { let e = (b >> (4 * i)) & 15; if e >= 11 { Some((e, i)) } else { None } }).collect();
    if big.len() != 3 { return None; } big.sort_by(|x, y| y.0.cmp(&x.0)); if big[0].0 == big[1].0 || big[1].0 == big[2].0 || (big[0].0 == 14 && big[1].0 == 13 && big[2].0 == 12) { return None; }
    let mut o = b; for (k, &(_, i)) in big.iter().enumerate() { o = (o & !(15u64 << (4 * i))) | ((14 - k as u64) << (4 * i)); } Some(o) }
/// Relabelling of two parked large tiles: a board with exactly two tiles of 2048 and more, both of 4096 and more and
/// different, read as 16384 8192 (the unit "make a 2048 beside two parked tiles"). None when it already has that form.
pub fn rel2(b: u64) -> Option<u64> { let mut big: Vec<(u64, usize)> = (0..16).filter_map(|i| { let e = (b >> (4 * i)) & 15; if e >= 11 { Some((e, i)) } else { None } }).collect();
    if big.len() != 2 { return None; } big.sort_by(|x, y| y.0.cmp(&x.0)); if big[0].0 == big[1].0 || big[1].0 < 12 || (big[0].0 == 14 && big[1].0 == 13) { return None; }
    let mut o = b; for (k, &(_, i)) in big.iter().enumerate() { o = (o & !(15u64 << (4 * i))) | ((14 - k as u64) << (4 * i)); } Some(o) }
pub fn canon_arr(a: u64) -> u64 { (0..8).map(|s| fsym(a, s)).min().unwrap() }
pub fn tile_sum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }

pub struct Fam { pub k: usize, pub cs: u64, pub x: Blk, pub arr: Vec<u64>, pub nl: usize, pub g: usize, pub reg: usize }
pub struct Uni {
    pub g: usize, pub target: u64, pub hcap: usize, pub fams: Vec<Fam>,
    /// regimes: (first total tile sum, threshold g), in increasing order of the tile sum; the cap on the content half-sum of each
    pub gsteps: Vec<(u64, usize)>, pub hcaps: Vec<usize>,
    /// no state above this total tile sum (2^target plus the overtime)
    pub scap: u64,
    /// a board with two tiles of the same value >= dup counts as won (0 = off): the rest of the cascade is taken as sure
    pub dup: u64,
    /// home condition: when the target appears (home_w) or the cascade shortcut fires (home_d) the board must match one
    /// of these (mask, pattern) pairs, else the move is worth `away`. Empty = no condition.
    pub home_w: Vec<(u64, u64)>, pub home_d: Vec<(u64, u64)>, pub away: f32,
    /// no advice is written on a state whose best value is under vmin (the table does not know such boards well enough)
    pub vmin: f32,
    /// value of a move that leads to an arrangement outside the list (0 = the strict game, a lower bound; 1 = an upper
    /// bound of the same game with every arrangement allowed)
    pub outv: f32,
    /// per-board exit values (Lean agent, 2026-11-26): O(1) flat open-addressed hash table over the canonical exit
    /// afterstates of the tile sum being solved (replaces ~20-step cache-missing binary_search per exit move).
    /// Empty = every exit is worth outv. Set via `set_exits` before each layer (`exits_of` collects them).
    pub exk: Vec<u64>, pub exv: Vec<f32>,
    ex_ht: Vec<(u64, f32)>, ex_mask: usize,
    /// exits worth outv times their exact one-spawn survival (surv1): an exit afterstate with one empty cell that a spawn fills with
    /// no merge left is a certain death (st13c's exit pool: 119 such exits, stage success 0.000 against 0.571 for the others)
    pub exit_s1: bool,
    /// exits worth clamp(outv + c . lin_feats, 0, 1) (Lean agent, 2026-11-27, blkud --exitval lin:FILE): a second key beside the tile
    /// sum, fitted on the policy's own exits; None (the default) leaves every other exit rule as it was
    pub exit_lin: Option<[f32; 4]>,
    /// terminals (the target made, or the cascade shortcut) worth clamp(c0 + c . lin_feats, 0, 1) of the terminal afterstate instead
    /// of 1 (Lean agent, 2026-11-27, blkud --winlin c0,c1,c2,c3,c4): the real continuation of the next stage, fitted on real games;
    /// None (the default) keeps 1 and the home rules
    pub win_lin: Option<[f32; 5]>,
    pub dup_adj: bool,
    keys: Vec<u64>, kreg: Vec<u8>, vals: Vec<(u16, u32, u8)>, hmask: usize,
}
impl Uni {
    /// one regime: arrs = chain boards (tiles of 2^g and more only)
    pub fn new(g: usize, target: u64, hcap: usize, arrs: &[u64]) -> Uni { let a: Vec<(usize, u64)> = arrs.iter().map(|&x| (0usize, x)).collect(); Self::new_multi(&[(0, g)], &[hcap], target, &a) }
    /// several regimes: arrs = (regime, chain board at the threshold of that regime)
    pub fn new_multi(gsteps: &[(u64, usize)], hcaps: &[usize], target: u64, arrs: &[(usize, u64)]) -> Uni {
        let mut all: Vec<(usize, u64)> = arrs.iter().map(|&(r, a)| (r, canon_arr(a))).collect(); all.sort(); all.dedup();
        // family key: the regime and the sorted chain values
        let sig = |a: u64| -> Vec<u8> { let mut v: Vec<u8> = (0..16).map(|i| ((a >> (4 * i)) & 15) as u8).filter(|&e| e != 0).collect(); v.sort(); v };
        let mut order: Vec<(usize, Vec<u8>)> = all.iter().map(|&(r, a)| (r, sig(a))).collect(); order.sort(); order.dedup();
        let mut fams: Vec<Fam> = Vec::new();
        for (r, s) in &order { let g = gsteps[*r].1; let arr: Vec<u64> = all.iter().filter(|x| x.0 == *r && sig(x.1) == *s).map(|x| x.1).collect(); let k = s.len(); let cs: u64 = s.iter().map(|&e| 1u64 << e).sum();
            let masks: Vec<u32> = arr.iter().map(|&a| unsafe { _pext_u64(ge_mask(a, g) & LOW, LOW) } as u32).collect();
            let x = Blk::new(4, g, k, Some(masks), false); let nl = arr.len(); fams.push(Fam { k, cs, x, arr, nl, g, reg: *r }); }
        let total: usize = fams.iter().map(|f| f.nl).sum(); let cap = (16 * total).next_power_of_two().max(64);
        let (mut keys, mut kreg, mut vals) = (vec![u64::MAX; cap], vec![0u8; cap], vec![(0u16, 0u32, 0u8); cap]);
        for (fi, f) in fams.iter().enumerate() { for (i, &a) in f.arr.iter().enumerate() { for s in 0..8 {
            let t = fsym(a, s); let inv = (0..8).find(|&q| fsym(t, q) == a).unwrap();
            let mut p = ((t ^ (f.reg as u64).wrapping_mul(0xD6E8FEB86659FD93)).wrapping_mul(0x9E3779B97F4A7C15) >> 20) as usize & (cap - 1);
            loop { if keys[p] == t && kreg[p] == f.reg as u8 { break; } if keys[p] == u64::MAX { keys[p] = t; kreg[p] = f.reg as u8; vals[p] = (fi as u16, i as u32, inv as u8); break; } p = (p + 1) & (cap - 1); } } } }
        Uni { g: gsteps[0].1, target, hcap: hcaps[0], fams, gsteps: gsteps.to_vec(), hcaps: hcaps.to_vec(), keys, kreg, vals, hmask: cap - 1, scap: (1u64 << target) + 80, dup: 0, dup_adj: false, home_w: Vec::new(), home_d: Vec::new(), away: 0.0, vmin: 0.0, outv: 0.0, exk: Vec::new(), exv: Vec::new(), ex_ht: Vec::new(), ex_mask: 0, exit_s1: false, exit_lin: None, win_lin: None }
    }
    #[inline(always)]
    pub fn is_dup(&self, b: u64) -> bool {
        if self.dup == 0 { return false; }
        if self.dup_adj { doubled_t_adj(b, self.dup, self.target) } else { doubled_t(b, self.dup, self.target) }
    }
    pub fn raw_ht(&self) -> (&[u64], &[u8], &[(u16, u32, u8)], usize) {
        (&self.keys, &self.kreg, &self.vals, self.hmask)
    }
    /// the regime of a total tile sum
    #[inline(always)] pub fn reg_of(&self, s: u64) -> usize { let mut r = 0; while r + 1 < self.gsteps.len() && s >= self.gsteps[r + 1].0 { r += 1; } r }
    /// family, arrangement and turn of a board of regime r (None = its arrangement is not listed)
    #[inline(always)] pub fn find(&self, b: u64, r: usize) -> Option<(usize, usize, usize)> { unsafe {
        let a = b & ge_mask(b, self.gsteps.get_unchecked(r).1); let mut p = ((a ^ (r as u64).wrapping_mul(0xD6E8FEB86659FD93)).wrapping_mul(0x9E3779B97F4A7C15) >> 20) as usize & self.hmask;
        loop { let kk = *self.keys.get_unchecked(p); if kk == a && *self.kreg.get_unchecked(p) == r as u8 { let (f, i, s) = *self.vals.get_unchecked(p); return Some((f as usize, i as usize, s as usize)); }
            if kk == u64::MAX { return None; } p = (p + 1) & self.hmask; } } }
    /// the content layer of family f at total tile sum s (None = no such layer)
    #[inline(always)] pub fn layer(&self, f: usize, s: u64) -> Option<usize> { let fam = &self.fams[f]; let cs = fam.cs; if s < cs || s > self.scap || self.reg_of(s) != fam.reg { return None; }
        let h = ((s - cs) / 2) as usize; if h > self.hcaps[fam.reg] || h > fam.x.hmax { None } else { Some(h) } }
    /// value of one post-move board `b2` (known `b2 != b`) of total sum s. a[f] = the afterstate values of family f at s
    #[inline(always)] unsafe fn move_value_after<T: Val>(&self, s: u64, r: usize, a: &[Vec<T>], b2: u64) -> f32 {
        if let Some(c) = &self.win_lin { if has(b2, self.target) || self.is_dup(b2) { let f = lin_feats(b2); return (c[0] + c[1] * f[0] + c[2] * f[1] + c[3] * f[2] + c[4] * f[3]).clamp(0.0, 1.0); } }
        if has(b2, self.target) { return if self.home_w.is_empty() || fits(b2, &self.home_w) { 1.0 } else { self.away }; }
        if self.is_dup(b2) { return if self.home_d.is_empty() || fits(b2, &self.home_d) { 1.0 } else { self.away }; }
        let Some((f2, j2, t2)) = self.find(b2, r) else { return if !self.exk.is_empty() { self.exit_value(b2) } else if let Some(c) = &self.exit_lin { let f = lin_feats(b2); (self.outv + c[0] * f[0] + c[1] * f[1] + c[2] * f[2] + c[3] * f[3]).clamp(0.0, 1.0) } else if self.exit_s1 { self.outv * surv1(b2) } else { self.outv } };
        let Some(h2) = self.layer(f2, s) else { return 0.0 }; let af = a.get_unchecked(f2); if af.is_empty() { return 0.0; }
        let fam = self.fams.get_unchecked(f2); let tb = if t2 == 0 { b2 } else { fsym(b2, t2) };
        af.get_unchecked(fam.x.rank(h2, _pext_u64(tb, *fam.x.fm.get_unchecked(j2))) * fam.nl + j2).f() }
    /// value of one move of a board of total sum s: -1 = the move changes nothing. a[f] = the afterstate values of family f at s
    #[inline(always)] unsafe fn move_value<T: Val>(&self, s: u64, r: usize, a: &[Vec<T>], x: &Blk, b: u64, d: usize) -> f32 {
        let (b2, _) = x.mv(b, d); if b2 == b { return -1.0; }
        self.move_value_after(s, r, a, b2) }
    /// Install per-board exit values into an O(1) open-addressed hash table (<=50% load).
    pub fn set_exits(&mut self, k: Vec<u64>, v: Vec<f32>) {
        assert_eq!(k.len(), v.len());
        if k.is_empty() {
            self.exk.clear();
            self.exv.clear();
            self.ex_ht.clear();
            self.ex_mask = 0;
            return;
        }
        let cap = (k.len() * 2).next_power_of_two().max(16);
        let mask = cap - 1;
        let mut ht = vec![(u64::MAX, 0.0f32); cap];
        for (&key, &val) in k.iter().zip(&v) {
            let mut h = (key ^ (key >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            h ^= h >> 27;
            let mut p = (h as usize) & mask;
            loop {
                if ht[p].0 == u64::MAX || ht[p].0 == key {
                    ht[p] = (key, val);
                    break;
                }
                p = (p + 1) & mask;
            }
        }
        self.exk = k;
        self.exv = v;
        self.ex_ht = ht;
        self.ex_mask = mask;
    }
    pub fn clear_exits(&mut self) {
        self.exk.clear();
        self.exv.clear();
        self.ex_ht.clear();
        self.ex_mask = 0;
    }
    /// value of an exit afterstate from the per-board O(1) hash table of the current layer (a board missing from it is a bug of the collection)
    #[inline(always)] fn exit_value(&self, b: u64) -> f32 {
        let c = canon_arr(b);
        if !self.ex_ht.is_empty() {
            let mut h = (c ^ (c >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            h ^= h >> 27;
            let mut p = (h as usize) & self.ex_mask;
            unsafe {
                loop {
                    let (kk, vv) = *self.ex_ht.get_unchecked(p);
                    if kk == c { return vv; }
                    if kk == u64::MAX { panic!("exit afterstate {b:016x} (canonical {c:016x}) was not collected"); }
                    p = (p + 1) & self.ex_mask;
                }
            }
        }
        match self.exk.binary_search(&c) { Ok(i) => unsafe { *self.exv.get_unchecked(i) }, Err(_) => panic!("exit afterstate {b:016x} (canonical {c:016x}) was not collected") }
    }
    /// the distinct canonical exit afterstates of tile sum s, sorted: every move of a listed state of sum s that changes the board,
    /// makes no target or doubled tile, and leads to an arrangement outside the list (the moves move_value values at outv)
    pub fn exits_of(&self, s: u64) -> Vec<u64> {
        let r = self.reg_of(s); let mut jobs: Vec<(usize, usize, usize, usize)> = Vec::new();
        for f in 0..self.fams.len() { if let Some(h) = self.layer(f, s) { let fam = &self.fams[f]; let n = fam.x.len(h); let rb = (65536 / fam.nl).max(1);
            let mut p = 0; while p < n { jobs.push((f, h, p, (p + rb).min(n))); p += rb; } } }
        let mut v: Vec<u64> = jobs.par_iter().flat_map_iter(|&(f, h, lo, hi)| { let fam = &self.fams[f]; let mut o: Vec<u64> = Vec::new();
            let mut cur = fam.x.unrank_cursor(h, lo);
            for _p in lo..hi { let c = cur.next_content();
                for l in 0..fam.nl {
                    let (fm_l, bm_l, arr_l) = unsafe { (*fam.x.fm.get_unchecked(l), *fam.x.bm.get_unchecked(l), *fam.arr.get_unchecked(l)) };
                    let b = unsafe { _pdep_u64(c, fm_l) } | arr_l;
                    for d in 0..4 {
                        let (b2, made_g) = unsafe { fam.x.mv(b, d) };
                        if b2 == b || (!made_g && (b2 & bm_l) == arr_l) || has(b2, self.target) || self.is_dup(b2) { continue; }
                        if self.find(b2, r).is_none() { o.push(canon_arr(b2)); }
                    }
                }
            }
            o.sort_unstable(); o.dedup(); o.into_iter() }).collect();
        v.par_sort_unstable(); v.dedup(); v }
    /// the ring of the list at tile sum s (Lean agent, 2026-11-26): every exit move of every listed state of sum s, counted by the
    /// canonical arrangement (tiles of 2^g and more) of its afterstate. These are the arrangements one move away: a chain tile slides,
    /// two chain tiles merge, or two content tiles merge into a new chain tile.
    pub fn exit_arrs(&self, s: u64) -> std::collections::HashMap<u64, u64> { type M = std::collections::HashMap<u64, u64>;
        let r = self.reg_of(s); let mut jobs: Vec<(usize, usize, usize, usize)> = Vec::new();
        for f in 0..self.fams.len() { if let Some(h) = self.layer(f, s) { let fam = &self.fams[f]; let n = fam.x.len(h); let rb = (65536 / fam.nl).max(1);
            let mut p = 0; while p < n { jobs.push((f, h, p, (p + rb).min(n))); p += rb; } } }
        jobs.par_iter().fold(M::new, |mut m, &(f, h, lo, hi)| { let fam = &self.fams[f];
            let mut cur = fam.x.unrank_cursor(h, lo);
            for _p in lo..hi { let c = cur.next_content();
                for l in 0..fam.nl {
                    let (fm_l, bm_l, arr_l) = unsafe { (*fam.x.fm.get_unchecked(l), *fam.x.bm.get_unchecked(l), *fam.arr.get_unchecked(l)) };
                    let b = unsafe { _pdep_u64(c, fm_l) } | arr_l;
                    for d in 0..4 {
                        let (b2, made_g) = unsafe { fam.x.mv(b, d) };
                        if b2 == b || (!made_g && (b2 & bm_l) == arr_l) || has(b2, self.target) || self.is_dup(b2) { continue; }
                        if self.find(b2, r).is_none() { *m.entry(canon_arr(b2 & ge_mask(b2, fam.g))).or_insert(0) += 1; }
                    }
                }
            }
            m }).reduce(M::new, |mut a, b| { for (k, v) in b { *a.entry(k).or_insert(0) += v; } a }) }
    /// the arrangements of the exit moves of one real board (empty when the board is not in the table)
    pub fn board_exit_arrs(&self, b: u64) -> Vec<u64> { let s = tile_sum(b); let r = self.reg_of(s);
        let Some((f, _, _)) = self.find(b, r) else { return Vec::new() }; if self.layer(f, s).is_none() { return Vec::new(); } let fam = &self.fams[f]; let mut o = Vec::new();
        for d in 0..4 { let (b2, _) = unsafe { fam.x.mv(b, d) }; if b2 == b || has(b2, self.target) || self.is_dup(b2) { continue; }
            if self.find(b2, r).is_none() { o.push(canon_arr(b2 & ge_mask(b2, fam.g))); } } o }
    /// value of the board b (total tile sum s) read in the state values `v` of its own regime (all families)
    #[inline(always)] fn state_value<T: Val>(&self, s: u64, v: &[Vec<T>], b: u64) -> f32 {
        let Some((f, j, t)) = self.find(b, self.reg_of(s)) else { return 0.0 }; let Some(h) = self.layer(f, s) else { return 0.0 }; if v[f].is_empty() { return 0.0; }
        let fam = &self.fams[f]; let tb = if t == 0 { b } else { fsym(b, t) }; v[f][fam.x.rank(h, unsafe { _pext_u64(tb, fam.x.fm[j]) }) * fam.nl + j].f() }
    /// pass A of the layer s (content layer h) of family f. v1all, v2all = the state values of every family at s+2, s+4.
    pub fn pass_a_s<T: Val>(&self, f: usize, h: usize, s: u64, v1all: &[Vec<T>], v2all: &[Vec<T>]) -> Vec<T> {
        let fam = &self.fams[f]; let (c1, c2) = (self.reg_of(s + 2) != fam.reg, self.reg_of(s + 4) != fam.reg);
        if !c1 && !c2 { return self.pass_a(f, h, &v1all[f], &v2all[f]); }
        // a spawn crosses into the next regime: every successor board is looked up on its own
        let (w2, w4) = (p2(), p4());
        let nl = fam.nl; let n = fam.x.n; let mut a = vec![T::default(); fam.x.len(h) * nl]; let rb = (4096 / nl).max(1);
        a.par_chunks_mut(nl * rb).enumerate().for_each(|(blk, rows)| { let mut cur = fam.x.unrank_cursor(h, blk * rb); for row in rows.chunks_mut(nl) { let c = cur.next_content();
            for (l, o) in row.iter_mut().enumerate() { let (mut sum, mut ne) = (0f32, 0);
                for j in 0..n { if (c >> (4 * j)) & 15 != 0 { continue; } ne += 1;
                    let b1 = unsafe { _pdep_u64(c | 1 << (4 * j), fam.x.fm[l]) } | fam.arr[l]; let b2 = unsafe { _pdep_u64(c | 2 << (4 * j), fam.x.fm[l]) } | fam.arr[l];
                    sum += w2 * if c1 { self.state_value(s + 2, v1all, b1) } else if v1all[f].is_empty() { 0.0 } else { v1all[f][fam.x.rank(h + 1, c | 1 << (4 * j)) * nl + l].f() };
                    sum += w4 * if c2 { self.state_value(s + 4, v2all, b2) } else if v2all[f].is_empty() { 0.0 } else { v2all[f][fam.x.rank(h + 2, c | 2 << (4 * j)) * nl + l].f() }; }
                *o = T::of(if ne > 0 { sum / ne as f32 } else { 0.0 }); } } });
        a
    }
    pub fn pass_a<T: Val>(&self, f: usize, h: usize, v1: &[T], v2: &[T]) -> Vec<T> {
        let (w2, w4) = (p2(), p4());
        let fam = &self.fams[f]; let nl = fam.nl; let n = fam.x.n; let mut a = vec![T::default(); fam.x.len(h) * nl]; let rb = (4096 / nl).max(1);
        let has_v1 = !v1.is_empty();
        let has_v2 = !v2.is_empty();
        a.par_chunks_mut(nl * rb).enumerate().for_each(|(blk, rows)| {
            let mut acc2 = vec![0f32; nl];
            let mut acc4 = vec![0f32; nl];
            let mut cur = fam.x.unrank_cursor(h, blk * rb);
            for row in rows.chunks_mut(nl) {
                let c = cur.next_content();
                let mut ne = 0u32;
                acc2.fill(0.0);
                acc4.fill(0.0);
                for j in 0..n {
                    if (c >> (4 * j)) & 15 != 0 { continue; }
                    ne += 1;
                    if has_v1 {
                        let p1 = fam.x.rank(h + 1, c | (1u64 << (4 * j)));
                        let src1 = &v1[p1 * nl..(p1 + 1) * nl];
                        for l in 0..nl { acc2[l] += src1[l].f(); }
                    }
                    if has_v2 {
                        let p2 = fam.x.rank(h + 2, c | (2u64 << (4 * j)));
                        let src2 = &v2[p2 * nl..(p2 + 1) * nl];
                        for l in 0..nl { acc4[l] += src2[l].f(); }
                    }
                }
                if ne > 0 {
                    let s2 = w2 / (ne as f32);
                    let s4 = w4 / (ne as f32);
                    for l in 0..nl { row[l] = T::of(acc2[l] * s2 + acc4[l] * s4); }
                } else {
                    for o in row.iter_mut() { *o = T::of(0.0); }
                }
            }
        });
        a
    }
    pub fn pass_v<T: Val>(&self, f: usize, h: usize, s: u64, a: &[Vec<T>], eps: Option<f32>) -> (Vec<T>, Vec<u8>) {
        let fam = &self.fams[f]; let nl = fam.nl; let mut v0 = vec![T::default(); fam.x.len(h) * nl]; let rb = (4096 / nl).max(1); let r = fam.reg;
        let mut mk = vec![0u8; if eps.is_some() { v0.len() } else { 0 }];
        let af_self = &a[f];
        let can_fast_fam = self.target >= fam.g as u64 && (self.dup == 0 || self.dup >= fam.g as u64) && !af_self.is_empty();
        let arr_safe: Vec<bool> = fam.arr.iter().map(|&al| {
            can_fast_fam && !has(al, self.target) && !(self.dup > 0 && doubled_t(al, self.dup, self.target))
        }).collect();
        let body = |blk: usize, rows: &mut [T], mrows: &mut [u8]| { let mut cur = fam.x.unrank_cursor(h, blk * rb); for (q, row) in rows.chunks_mut(nl).enumerate() { let c = cur.next_content();
            for (l, o) in row.iter_mut().enumerate() { unsafe {
                let fm_l = *fam.x.fm.get_unchecked(l);
                let bm_l = *fam.x.bm.get_unchecked(l);
                let arr_l = *fam.arr.get_unchecked(l);
                let safe_l = *arr_safe.get_unchecked(l);
                let b = _pdep_u64(c, fm_l) | arr_l; let mut best = 0f32; let mut vals = [-1f32; 4];
                for d in 0..4 {
                    let (b2, made_g) = fam.x.mv(b, d);
                    let v = if b2 == b {
                        -1.0
                    } else if !made_g && safe_l && (b2 & bm_l) == arr_l {
                        af_self.get_unchecked(fam.x.rank(h, _pext_u64(b2, fm_l)) * nl + l).f()
                    } else {
                        self.move_value_after(s, r, a, b2)
                    };
                    vals[d] = v; if v > best { best = v; }
                }
                *o = T::of(best);
                if let Some(e) = eps { if best > self.vmin { let (mut m, mut legal) = (0u8, 0u8);
                    for d in 0..4 { if vals[d] >= 0.0 { legal |= 1 << d; if vals[d] >= best - e { m |= 1 << d; } } }
                    if m != legal { *mrows.get_unchecked_mut(q * nl + l) = m; } } } } } } };
        if eps.is_some() { v0.par_chunks_mut(nl * rb).zip(mk.par_chunks_mut(nl * rb)).enumerate().for_each(|(blk, (rows, mrows))| body(blk, rows, mrows)); }
        else { v0.par_chunks_mut(nl * rb).enumerate().for_each(|(blk, rows)| body(blk, rows, &mut [])); }
        (v0, mk)
    }
    /// a real board: (total sum, family, layer, arrangement, content of the turned board, turn)
    pub fn locate(&self, b: u64) -> Option<(u64, usize, usize, usize, u64, usize)> {
        let s = tile_sum(b); let (f, j, t) = self.find(b, self.reg_of(s))?; let h = self.layer(f, s)?; let tb = if t == 0 { b } else { fsym(b, t) };
        Some((s, f, h, j, unsafe { _pext_u64(tb, self.fams[f].x.fm[j]) }, t)) }
    /// values of the four moves (left, right, up, down on the TURNED board)
    pub fn moves<T: Val>(&self, s: u64, a: &[Vec<T>], f: usize, j: usize, c: u64) -> [f32; 4] { unsafe {
        let fam = &self.fams[f]; let b = _pdep_u64(c, fam.x.fm[j]) | fam.arr[j]; let mut o = [-1f32; 4]; for d in 0..4 { o[d] = self.move_value(s, fam.reg, a, &fam.x, b, d); } o } }
    pub fn save_meta(&self, dir: &str, eps: f32) { std::fs::create_dir_all(dir).unwrap();
        let gs: Vec<String> = self.gsteps.iter().zip(&self.hcaps).map(|(x, h)| format!("{}:{}:{}", x.0, x.1, h)).collect();
        std::fs::write(format!("{dir}/meta.txt"), format!("{} {} {} {} {eps} {} {} {}\n", self.g, self.target, self.hcap, self.fams.len(), self.scap, self.dup, gs.join(","))).unwrap();
        let all: Vec<u8> = self.fams.iter().flat_map(|f| f.arr.iter().flat_map(|v| v.to_le_bytes())).collect(); std::fs::write(format!("{dir}/arr.bin"), all).unwrap();
        std::fs::write(format!("{dir}/reg.bin"), self.fams.iter().flat_map(|f| std::iter::repeat(f.reg as u8).take(f.nl)).collect::<Vec<u8>>()).unwrap(); }
}
pub fn write_layer(dir: &str, f: usize, h: usize, mk: &[u8]) -> u64 { let sub = format!("{dir}/F{f}"); std::fs::create_dir_all(&sub).unwrap(); write_sparse_z(&sub, h, mk) }

/// Reader of a table written by `blku --maskout DIR`
pub struct UMask { pub t: Uni, pub zl: Vec<Vec<Option<ZLayer>>>, pub eps: f32, pub min_cs: u64, pub max_s: u64 }
impl UMask {
    pub fn open(dir: &str) -> UMask {
        let meta = std::fs::read_to_string(format!("{dir}/meta.txt")).unwrap(); let p: Vec<&str> = meta.split_whitespace().collect();
        let (g, target, hcap, nf): (usize, u64, usize, usize) = (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap());
        let arrs: Vec<u64> = std::fs::read(format!("{dir}/arr.bin")).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        // tables written before the regimes have no eighth field and no reg.bin: one regime
        let (gsteps, hcaps): (Vec<(u64, usize)>, Vec<usize>) = match p.get(7) { Some(x) => x.split(',').map(|y| { let q: Vec<&str> = y.split(':').collect(); ((q[0].parse().unwrap(), q[1].parse().unwrap()), q[2].parse::<usize>().unwrap()) }).unzip(), None => (vec![(0, g)], vec![hcap]) };
        let regs: Vec<usize> = match std::fs::read(format!("{dir}/reg.bin")) { Ok(v) => v.iter().map(|&x| x as usize).collect(), Err(_) => vec![0; arrs.len()] };
        let pairs: Vec<(usize, u64)> = regs.iter().copied().zip(arrs.iter().copied()).collect();
        let mut t = Uni::new_multi(&gsteps, &hcaps, target, &pairs); assert!(t.fams.len() == nf); t.scap = p[5].parse().unwrap(); t.dup = p[6].parse().unwrap();
        let zl = (0..nf).map(|f| (0..=t.hcaps[t.fams[f].reg].min(t.fams[f].x.hmax)).map(|h| ZLayer::open(&format!("{dir}/F{f}"), h)).collect()).collect();
        let min_cs = t.fams.iter().map(|f| f.cs).min().unwrap_or(u64::MAX);
        let max_s = t.fams.iter().map(|f| f.cs.saturating_add(2 * (t.hcaps[f.reg].min(f.x.hmax) as u64))).max().unwrap_or(0).min(t.scap);
        UMask { t, zl, eps: p[4].parse().unwrap(), min_cs, max_s }
    }
    pub fn advise(&self, b: u64, after: impl Fn(usize) -> u64) -> Option<[bool; 4]> { unsafe {
        let ts = tile_sum(b);
        if ts < self.min_cs || ts > self.max_s { return None; }
        let (_, f, h, j, c, s) = self.t.locate(b)?; let z = self.zl[f][h].as_ref()?; let fam = &self.t.fams[f];
        let mask = z.read(fam.x.rank(h, c) * fam.nl + j); if mask == 0 { return None; }
        let tb = if s == 0 { b } else { fsym(b, s) };
        let mut ys = [0u64; 4];
        for d in 0..4 {
            let y = after(d);
            if y != b { ys[d] = if s == 0 { y } else { fsym(y, s) }; }
        }
        let mut out = [false; 4]; let mut any = false;
        for d2 in 0..4 { if mask >> d2 & 1 == 0 { continue; } let ta = fam.x.mv(tb, d2).0;
            for d in 0..4 { if ys[d] == ta && ys[d] != 0 { out[d] = true; any = true; } } }
        if any { Some(out) } else { None } } }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(cells: [u8; 16]) -> u64 {
        let mut b = 0u64;
        for (i, &e) in cells.iter().enumerate() {
            b |= (e as u64 & 15) << (4 * i);
        }
        b
    }

    #[test]
    fn test_k9_target16_dupadj_dpdf_and_snake() {
        // has(b, 16) must NEVER match empty cells via 4-bit wrap!
        let empty = 0u64;
        assert!(!has(empty, 16));
        assert!(has(pack([15, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), 15));

        // DPDF K=9 with adjacent 128-128 at (2,2)-(2,3) under 256 at (1,3) -> EXACT WIN
        let dpdf_win = pack([
            15, 14, 13, 12,
            11, 10,  9,  8,
             0,  0,  7,  7,
             0,  0,  0,  0,
        ]);
        assert!(doubled_t_adj(dpdf_win, 7, 16));

        // Snake K=9 with adjacent 128-128 at (2,2)-(2,3) under 256 at (1,3) -> EXACT WIN
        let snake_win = pack([
            12, 13, 14, 15,
            11, 10,  9,  8,
             0,  0,  7,  7,
             0,  0,  0,  0,
        ]);
        assert!(doubled_t_adj(snake_win, 7, 16));

        // Separated 128-128 -> NOT an instant win (must be solved!)
        let sep_dup = pack([
            15, 14, 13, 12,
            11, 10,  9,  8,
             7,  0,  0,  7,
             0,  0,  0,  0,
        ]);
        assert!(!doubled_t_adj(sep_dup, 7, 16));

        // Disconnected 128-128 (adjacent to each other, but NOT adjacent to 256!) -> NOT an instant win!
        let disc_dup = pack([
            15, 14, 13, 12,
            11, 10,  9,  8,
             7,  7,  0,  0,
             0,  0,  0,  0,
        ]);
        assert!(!doubled_t_adj(disc_dup, 7, 16));

        // G057 regression: DPDF 16K-8K-4K-2K trapped in middle row (Row 1) with 512+512 under 1024 -> MUST NOT score V=1.0!
        let g057_mid_row_dpdf = pack([
             2,  2,  0,  1,
            14, 13, 12, 11,
            10,  9,  9,  2,
             2,  3,  4,  1,
        ]);
        assert!(!doubled_t_adj(g057_mid_row_dpdf, 9, 15));

        // Border-row DPDF (Row 0) with 512+512 under 1024 -> valid DPDF terminal!
        let border_dpdf = pack([
            14, 13, 12, 11,
            10,  9,  9,  2,
             2,  3,  4,  1,
             0,  0,  0,  0,
        ]);
        assert!(doubled_t_adj(border_dpdf, 9, 15));

        // Middle-row Snake (1K directly adjacent to 2K) -> valid terminal even off border!
        let mid_row_snake = pack([
             2,  2,  0,  1,
            14, 13, 12, 11,
             0,  9,  9, 10,
             0,  0,  0,  0,
        ]);
        assert!(doubled_t_adj(mid_row_snake, 9, 15));
    }
}
