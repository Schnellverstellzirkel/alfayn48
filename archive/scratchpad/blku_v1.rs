//! blku: the REAL game on a listed set of arrangements, across the stages (journal 2026-11-15 03:50).
//! The chain = every tile of 2^g and more, with its value and its real merges (a doubled chain tile is allowed).
//! An arrangement = the chain tiles in place (up to the 8 turns). The other cells hold tiles below 2^g (the content).
//! A move that leads to an arrangement outside the list is worth 0, and a tile 2^target is worth 1. Nothing else is
//! invented: no win rule, no home rule. The value is the exact probability to make the target tile for a player who
//! must stay inside the list, so it is a lower bound of the real optimum, and real play that stays inside the list
//! is a strategy of this game.
//! Families: arrangements with the same chain values share their layers. The layers follow the TOTAL tile sum S,
//! which grows by 2 or 4 at every move: a family of chain sum cs holds, at S, the contents of half-sum (S - cs) / 2.
use crate::blkl::{ge_mask, Val, write_sparse_z, ZLayer};
use crate::blkt::*;
use rayon::prelude::*;
use std::arch::x86_64::{_pdep_u64, _pext_u64};

#[inline(always)] fn has(b: u64, v: u64) -> bool { let z = b ^ (v * LOW); let y = z | (z >> 1) | (z >> 2) | (z >> 3); (!y & LOW) != 0 }
/// The final cascade has started: two tiles of the same value w >= v, and every value above w up to 14 present once.
/// (Two 1024s in the middle of an earlier large merge do not count.)
pub fn doubled(b: u64, v: u64) -> bool { let mut cnt = [0u8; 16]; for i in 0..16 { cnt[((b >> (4 * i)) & 15) as usize] += 1; }
    (v as usize..15).any(|w| cnt[w] == 2 && (w + 1..15).all(|u| cnt[u] == 1)) }
pub fn canon_arr(a: u64) -> u64 { (0..8).map(|s| fsym(a, s)).min().unwrap() }
pub fn tile_sum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }

pub struct Fam { pub k: usize, pub cs: u64, pub x: Blk, pub arr: Vec<u64>, pub nl: usize }
pub struct Uni {
    pub g: usize, pub target: u64, pub hcap: usize, pub fams: Vec<Fam>,
    /// no state above this total tile sum (2^target plus the overtime)
    pub scap: u64,
    /// a board with two tiles of the same value >= dup counts as won (0 = off): the rest of the cascade is taken as sure
    pub dup: u64,
    /// no advice is written on a state whose best value is under vmin (the table does not know such boards well enough)
    pub vmin: f32,
    /// value of a move that leads to an arrangement outside the list (0 = the strict game, a lower bound; 1 = an upper
    /// bound of the same game with every arrangement allowed)
    pub outv: f32,
    keys: Vec<u64>, vals: Vec<(u16, u32, u8)>, hmask: usize,
}
impl Uni {
    /// arrs: chain boards (tiles of 2^g and more only)
    pub fn new(g: usize, target: u64, hcap: usize, arrs: &[u64]) -> Uni {
        let mut all: Vec<u64> = arrs.iter().map(|&a| canon_arr(a)).collect(); all.sort(); all.dedup();
        // family key: the sorted chain values
        let sig = |a: u64| -> Vec<u8> { let mut v: Vec<u8> = (0..16).map(|i| ((a >> (4 * i)) & 15) as u8).filter(|&e| e != 0).collect(); v.sort(); v };
        let mut order: Vec<Vec<u8>> = all.iter().map(|&a| sig(a)).collect(); order.sort(); order.dedup();
        let mut fams: Vec<Fam> = Vec::new();
        for s in &order { let arr: Vec<u64> = all.iter().copied().filter(|&a| sig(a) == *s).collect(); let k = s.len(); let cs: u64 = s.iter().map(|&e| 1u64 << e).sum();
            let masks: Vec<u32> = arr.iter().map(|&a| unsafe { _pext_u64(ge_mask(a, g) & LOW, LOW) } as u32).collect();
            let x = Blk::new(4, g, k, Some(masks), false); let nl = arr.len(); fams.push(Fam { k, cs, x, arr, nl }); }
        let total: usize = fams.iter().map(|f| f.nl).sum(); let cap = (16 * total).next_power_of_two().max(64);
        let (mut keys, mut vals) = (vec![u64::MAX; cap], vec![(0u16, 0u32, 0u8); cap]);
        for (fi, f) in fams.iter().enumerate() { for (i, &a) in f.arr.iter().enumerate() { for s in 0..8 {
            let t = fsym(a, s); let inv = (0..8).find(|&q| fsym(t, q) == a).unwrap();
            let mut p = (t.wrapping_mul(0x9E3779B97F4A7C15) >> 20) as usize & (cap - 1);
            loop { if keys[p] == t { break; } if keys[p] == u64::MAX { keys[p] = t; vals[p] = (fi as u16, i as u32, inv as u8); break; } p = (p + 1) & (cap - 1); } } } }
        Uni { g, target, hcap, fams, keys, vals, hmask: cap - 1, scap: (1u64 << target) + 80, dup: 0, vmin: 0.0, outv: 0.0 }
    }
    /// family, arrangement and turn of a board (None = its arrangement is not listed)
    #[inline(always)] pub fn find(&self, b: u64) -> Option<(usize, usize, usize)> { unsafe {
        let a = b & ge_mask(b, self.g); let mut p = (a.wrapping_mul(0x9E3779B97F4A7C15) >> 20) as usize & self.hmask;
        loop { let kk = *self.keys.get_unchecked(p); if kk == a { let (f, i, s) = *self.vals.get_unchecked(p); return Some((f as usize, i as usize, s as usize)); }
            if kk == u64::MAX { return None; } p = (p + 1) & self.hmask; } } }
    /// the content layer of family f at total tile sum s (None = no such layer)
    #[inline(always)] pub fn layer(&self, f: usize, s: u64) -> Option<usize> { let cs = self.fams[f].cs; if s < cs || s > self.scap { return None; } let h = ((s - cs) / 2) as usize; if h > self.hcap || h > self.fams[f].x.hmax { None } else { Some(h) } }
    /// value of one move of a board of total sum s: -1 = the move changes nothing. a[f] = the afterstate values of family f at s
    #[inline(always)] unsafe fn move_value<T: Val>(&self, s: u64, a: &[Vec<T>], x: &Blk, b: u64, d: usize) -> f32 {
        let (b2, _) = x.mv(b, d); if b2 == b { return -1.0; }
        if has(b2, self.target) || (self.dup > 0 && doubled(b2, self.dup)) { return 1.0; }
        let Some((f2, j2, t2)) = self.find(b2) else { return self.outv };
        let Some(h2) = self.layer(f2, s) else { return 0.0 }; let af = a.get_unchecked(f2); if af.is_empty() { return 0.0; }
        let fam = self.fams.get_unchecked(f2); let tb = if t2 == 0 { b2 } else { fsym(b2, t2) };
        af.get_unchecked(fam.x.rank(h2, _pext_u64(tb, *fam.x.fm.get_unchecked(j2))) * fam.nl + j2).f() }
    pub fn pass_a<T: Val>(&self, f: usize, h: usize, v1: &[T], v2: &[T]) -> Vec<T> {
        let fam = &self.fams[f]; let nl = fam.nl; let n = fam.x.n; let mut a = vec![T::default(); fam.x.len(h) * nl]; let rb = (4096 / nl).max(1);
        a.par_chunks_mut(nl * rb).enumerate().for_each(|(blk, rows)| { let mut acc = vec![0f32; nl];
            for (q, row) in rows.chunks_mut(nl).enumerate() { let c = fam.x.unrank(h, blk * rb + q); let mut ne = 0; acc.iter_mut().for_each(|y| *y = 0.0);
                for j in 0..n { if (c >> (4 * j)) & 15 != 0 { continue; } ne += 1;
                    if !v1.is_empty() { let p1 = fam.x.rank(h + 1, c | 1 << (4 * j)); for (y, u) in acc.iter_mut().zip(&v1[p1 * nl..(p1 + 1) * nl]) { *y += 0.9 * u.f(); } }
                    if !v2.is_empty() { let p2 = fam.x.rank(h + 2, c | 2 << (4 * j)); for (y, u) in acc.iter_mut().zip(&v2[p2 * nl..(p2 + 1) * nl]) { *y += 0.1 * u.f(); } } }
                let sc = if ne > 0 { 1.0 / ne as f32 } else { 0.0 }; for (o, y) in row.iter_mut().zip(&acc) { *o = T::of(*y * sc); } } });
        a
    }
    pub fn pass_v<T: Val>(&self, f: usize, h: usize, s: u64, a: &[Vec<T>], eps: Option<f32>) -> (Vec<T>, Vec<u8>) {
        let fam = &self.fams[f]; let nl = fam.nl; let mut v0 = vec![T::default(); fam.x.len(h) * nl]; let rb = (4096 / nl).max(1);
        let mut mk = vec![0u8; if eps.is_some() { v0.len() } else { 0 }];
        let body = |blk: usize, rows: &mut [T], mrows: &mut [u8]| { for (q, row) in rows.chunks_mut(nl).enumerate() { let c = fam.x.unrank(h, blk * rb + q);
            for (l, o) in row.iter_mut().enumerate() { unsafe {
                let b = _pdep_u64(c, *fam.x.fm.get_unchecked(l)) | *fam.arr.get_unchecked(l); let mut best = 0f32; let mut vals = [-1f32; 4];
                for d in 0..4 { let v = self.move_value(s, a, &fam.x, b, d); vals[d] = v; if v > best { best = v; } }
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
        let (f, j, t) = self.find(b)?; let s = tile_sum(b); let h = self.layer(f, s)?; let tb = if t == 0 { b } else { fsym(b, t) };
        Some((s, f, h, j, unsafe { _pext_u64(tb, self.fams[f].x.fm[j]) }, t)) }
    /// values of the four moves (left, right, up, down on the TURNED board)
    pub fn moves<T: Val>(&self, s: u64, a: &[Vec<T>], f: usize, j: usize, c: u64) -> [f32; 4] { unsafe {
        let fam = &self.fams[f]; let b = _pdep_u64(c, fam.x.fm[j]) | fam.arr[j]; let mut o = [-1f32; 4]; for d in 0..4 { o[d] = self.move_value(s, a, &fam.x, b, d); } o } }
    pub fn save_meta(&self, dir: &str, eps: f32) { std::fs::create_dir_all(dir).unwrap();
        std::fs::write(format!("{dir}/meta.txt"), format!("{} {} {} {} {eps} {} {}\n", self.g, self.target, self.hcap, self.fams.len(), self.scap, self.dup)).unwrap();
        let all: Vec<u8> = self.fams.iter().flat_map(|f| f.arr.iter().flat_map(|v| v.to_le_bytes())).collect(); std::fs::write(format!("{dir}/arr.bin"), all).unwrap(); }
}
pub fn write_layer(dir: &str, f: usize, h: usize, mk: &[u8]) -> u64 { let sub = format!("{dir}/F{f}"); std::fs::create_dir_all(&sub).unwrap(); write_sparse_z(&sub, h, mk) }

/// Reader of a table written by `blku --maskout DIR`
pub struct UMask { pub t: Uni, zl: Vec<Vec<Option<ZLayer>>>, pub eps: f32 }
impl UMask {
    pub fn open(dir: &str) -> UMask {
        let meta = std::fs::read_to_string(format!("{dir}/meta.txt")).unwrap(); let p: Vec<&str> = meta.split_whitespace().collect();
        let (g, target, hcap, nf): (usize, u64, usize, usize) = (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap());
        let arrs: Vec<u64> = std::fs::read(format!("{dir}/arr.bin")).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut t = Uni::new(g, target, hcap, &arrs); assert!(t.fams.len() == nf); t.scap = p[5].parse().unwrap(); t.dup = p[6].parse().unwrap();
        let zl = (0..nf).map(|f| (0..=hcap.min(t.fams[f].x.hmax)).map(|h| ZLayer::open(&format!("{dir}/F{f}"), h)).collect()).collect();
        UMask { t, zl, eps: p[4].parse().unwrap() }
    }
    pub fn advise(&self, b: u64, after: impl Fn(usize) -> u64) -> Option<[bool; 4]> { unsafe {
        let (_, f, h, j, c, s) = self.t.locate(b)?; let z = self.zl[f][h].as_ref()?; let fam = &self.t.fams[f];
        let mask = z.read(fam.x.rank(h, c) * fam.nl + j); if mask == 0 { return None; }
        let tb = if s == 0 { b } else { fsym(b, s) }; let mut out = [false; 4]; let mut any = false;
        for d2 in 0..4 { if mask >> d2 & 1 == 0 { continue; } let ta = fam.x.mv(tb, d2).0;
            for d in 0..4 { let y = after(d); if y != b && (if s == 0 { y } else { fsym(y, s) }) == ta { out[d] = true; any = true; } } }
        if any { Some(out) } else { None } } }
}
