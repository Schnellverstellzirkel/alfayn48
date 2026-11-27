//! relax: the blocks game of the last rungs (MATH.md Lemma 122), shared by src/bin/relax.rs and the players.
//! Tiles 2^G and above are inert blocks X. Tables are solved by src/bin/relax.rs.
use std::fs::File;
use std::os::unix::fs::FileExt;

pub const X: u64 = 15;

pub fn transpose(x: u64) -> u64 {
    let a1 = x & 0xF0F00F0FF0F00F0F; let a2 = x & 0x0000F0F00000F0F0; let a3 = x & 0x0F0F00000F0F0000;
    let a = a1 | (a2 << 12) | (a3 >> 12);
    let b1 = a & 0xFF00FF0000FF00FF; let b2 = a & 0x00FF00FF00000000; let b3 = a & 0x00000000FF00FF00;
    b1 | (b2 >> 24) | (b3 << 24)
}
pub fn mask_of(b: u64) -> usize { let mut m = 0; for i in 0..16 { if (b >> (4 * i)) & 15 == X { m |= 1 << i; } } m }

pub struct Geo { pub g: usize, pub k: usize, pub n: usize, pub rl: Vec<u32>, pub rr: Vec<u32>, pub perm: [[usize; 16]; 8], pub sym: Vec<u8>, pub rank: Vec<u32>,
    pub canon: Vec<usize>, pub pw: Vec<usize>, pub pos: Vec<u32>, pub hof: Vec<u16>, pub lists: Vec<Vec<u32>>, pub off: Vec<u64>, pub moff: Vec<u64>, pub hmax: usize,
    /// bytes per stored value of the table that `lookup` reads: 4 (f32) or 2 (u16, value x 65535)
    pub vb: usize,
    /// value of a goal merge that is not clean (see `clean`); 1 = every goal merge counts in full
    pub dirty: f32,
    /// true: a goal merge is clean when the blocks are home, wherever the new tile is (`home`); false: `clean`
    pub tfree: bool }

impl Geo {
    pub fn new(g: usize, k: usize) -> Geo {
        assert!(g >= 3 && g <= 10 && k >= 1 && k <= 15);
        let n = 16 - k;
        let rowl = |r: usize| -> u32 {
            let mut t = [0u64; 4]; let (mut m, mut win, mut merged) = (0usize, false, false);
            for i in 0..4 { let v = ((r >> (4 * i)) & 15) as u64; if v == 0 { continue; }
                if m > 0 && !merged && t[m - 1] == v && v != X { t[m - 1] = v + 1; if v + 1 == g as u64 { win = true; } merged = true; }
                else { t[m] = v; m += 1; merged = false; } }
            (t[0] | t[1] << 4 | t[2] << 8 | t[3] << 12) as u32 | if win { 0x10000 } else { 0 }
        };
        let rev = |r: usize| ((r & 15) << 12) | ((r >> 4 & 15) << 8) | ((r >> 8 & 15) << 4) | (r >> 12 & 15);
        let rl: Vec<u32> = (0..65536).map(rowl).collect();
        let rr: Vec<u32> = (0..65536).map(|r| { let x = rl[rev(r)]; rev((x & 0xFFFF) as usize) as u32 | (x & 0x10000) }).collect();
        let mut perm = [[0usize; 16]; 8];
        for t in 0..8 { for r in 0..4 { for c in 0..4 { let (mut a, mut b) = (r, c);
            if t & 1 != 0 { std::mem::swap(&mut a, &mut b); } if t & 2 != 0 { b = 3 - b; } if t & 4 != 0 { a = 3 - a; }
            perm[t][4 * r + c] = 4 * a + b; } } }
        let tm = |t: usize, m: usize| -> usize { let mut o = 0; for i in 0..16 { if m >> i & 1 != 0 { o |= 1 << perm[t][i]; } } o };
        let (mut sym, mut rank, mut canon) = (vec![0u8; 65536], vec![u32::MAX; 65536], Vec::new());
        for m in 0..65536usize { if m.count_ones() as usize != k { continue; }
            let (mut bm, mut bt) = (m, 0); for t in 1..8 { let x = tm(t, m); if x < bm { bm = x; bt = t; } }
            sym[m] = bt as u8;
            if bm == m { rank[m] = canon.len() as u32; canon.push(m); } else { rank[m] = rank[bm]; } }
        let tot = g.pow(n as u32); let pw: Vec<usize> = (0..n).map(|j| g.pow(j as u32)).collect();
        let hmax = n << (g - 2);
        let mut hof = vec![0u16; tot]; let mut lists = vec![Vec::new(); hmax + 3]; let mut pos = vec![0u32; tot];
        for c in 0..tot { let (mut x, mut h) = (c, 0usize); for _ in 0..n { let d = x % g; x /= g; if d > 0 { h += 1 << (d - 1); } }
            hof[c] = h as u16; pos[c] = lists[h].len() as u32; lists[h].push(c as u32); }
        let mut off = vec![0u64; hmax + 4]; for h in 0..hmax + 3 { off[h + 1] = off[h] + 4 * (canon.len() * lists[h].len()) as u64; }
        // the mask format: one nibble per state (the moves within EPS of the best), each layout padded to whole bytes
        let mut moff = vec![0u64; hmax + 4]; for h in 0..hmax + 3 { moff[h + 1] = moff[h] + (canon.len() * ((lists[h].len() + 1) / 2)) as u64; }
        Geo { g, k, n, rl, rr, perm, sym, rank, canon, pw, pos, hof, lists, off, moff, hmax, vb: 4, dirty: 1.0, tfree: false }
    }
    pub fn mv(&self, b: u64, d: usize) -> (u64, bool) {
        let x = if d >= 2 { transpose(b) } else { b }; let t = if d & 1 == 0 { &self.rl } else { &self.rr };
        let (mut o, mut w) = (0u64, 0u32);
        for r in 0..4 { let e = t[(x >> (16 * r)) as usize & 0xFFFF]; o |= ((e & 0xFFFF) as u64) << (16 * r); w |= e; }
        (if d >= 2 { transpose(o) } else { o }, w & 0x10000 != 0)
    }
    pub fn apply(&self, t: usize, b: u64) -> u64 { let mut o = 0; for i in 0..16 { o |= ((b >> (4 * i)) & 15) << (4 * self.perm[t][i]); } o }
    /// the board turned so that its block layout is the canonical one, and the rank of that layout
    pub fn canon_of(&self, b: u64) -> (u64, usize) {
        let m = mask_of(b); let t = self.sym[m] as usize;
        (if t == 0 { b } else { self.apply(t, b) }, self.rank[m] as usize)
    }
    pub fn board(&self, m: usize, c: usize) -> u64 {
        let (mut b, mut x) = (0u64, c);
        for i in 0..16 { if m >> i & 1 != 0 { b |= X << (4 * i); } else { b |= ((x % self.g) as u64) << (4 * i); x /= self.g; } }
        b
    }
    pub fn content(&self, bp: u64) -> usize {
        let (mut c, mut j) = (0, 0);
        for i in 0..16 { let v = (bp >> (4 * i)) & 15; if v == X { continue; } c += v as usize * self.pw[j]; j += 1; }
        c
    }
    /// value of each move of a board to move at half-sum h, from the layers h + 1 and h + 2 (-1 for an illegal move)
    pub fn values4(&self, b: u64, h: usize, v1: &Layer, v2: &Layer) -> [f32; 4] {
        let mut o = [-1f32; 4]; let (l1, l2) = (self.lists[h + 1].len(), self.lists[h + 2].len());
        for d in 0..4 { let (a, win) = self.mv(b, d); if a == b { continue; } if win { o[d] = self.goal_value(a); continue; }
            let (ap, r) = self.canon_of(a);
            let (mut c0, mut j, mut emp, mut ne) = (0usize, 0usize, [0usize; 16], 0usize);
            for i in 0..16 { let v = (ap >> (4 * i)) & 15; if v == X { continue; }
                if v == 0 { emp[ne] = j; ne += 1; } else { c0 += v as usize * self.pw[j]; } j += 1; }
            let mut s = 0f64;
            for e in &emp[..ne] { let w = self.pw[*e];
                s += 0.9 * v1.at(r * l1 + self.pos[c0 + w] as usize) as f64 + 0.1 * v2.at(r * l2 + self.pos[c0 + 2 * w] as usize) as f64; }
            o[d] = (s / ne as f64) as f32; }
        o
    }
    /// A goal-merge afterstate (blocks X, the new tile = nibble g) is clean when, in one of the 8 orientations, four
    /// blocks fill row 0, the other blocks sit in row 1, and the new tile touches the last block of the snake (the
    /// leftmost block of row 1, or the corner of row 0 when row 1 holds none). The chain is then in place for the cascade.
    pub fn clean(&self, a: u64) -> bool {
        for t in 0..8 { let o = if t == 0 { a } else { self.apply(t, a) };
            if o & 0xFFFF != 0xFFFF { continue; }
            let (mut cnt, mut tail) = (4usize, 3usize);
            for c in (0..4).rev() { if (o >> (16 + 4 * c)) & 15 == X { cnt += 1; tail = 4 + c; } }
            if cnt != self.k { continue; }
            let Some(tc) = (0..16usize).find(|&i| (o >> (4 * i)) & 15 == self.g as u64) else { continue };
            let (dr, dc) = ((tc / 4).abs_diff(tail / 4), (tc % 4).abs_diff(tail % 4));
            if dr + dc == 1 { return true; } }
        false
    }
    /// the blocks are home: in one of the 8 orientations four of them fill row 0 and the others sit in row 1
    pub fn home(&self, bb: u64) -> bool {
        (0..8).any(|t| { let o = if t == 0 { bb } else { self.apply(t, bb) };
            o & 0xFFFF == 0xFFFF && 4 + (0..4).filter(|c| (o >> (16 + 4 * c)) & 15 == X).count() == self.k })
    }
    pub fn goal_value(&self, a: u64) -> f32 {
        if self.dirty >= 1.0 { return 1.0; }
        // with tfree the new tile (nibble g) is ignored: it is taken off the board before the test of the blocks
        let ok = if self.tfree { let mut o = a; for i in 0..16 { if (a >> (4 * i)) & 15 == self.g as u64 { o &= !(15u64 << (4 * i)); } } self.home(o) } else { self.clean(a) };
        if ok { 1.0 } else { self.dirty }
    }
    /// the stored nibble of a board whose layout is canonical: bit d = move d is within EPS of the best
    pub fn mask_at(&self, f: &File, bp: u64) -> u8 {
        let r = self.rank[mask_of(bp)] as usize; let c = self.content(bp); let h = self.hof[c] as usize; let p = self.pos[c] as usize; let mut buf = [0u8; 1];
        f.read_exact_at(&mut buf, self.moff[h] + (r * ((self.lists[h].len() + 1) / 2) + p / 2) as u64).unwrap();
        (buf[0] >> (4 * (p & 1))) & 15
    }
    /// for each move of the blocks board bb (any orientation): is it one of the stored near-best moves
    pub fn allowed(&self, f: &File, bb: u64) -> [bool; 4] {
        let ts = self.sym[mask_of(bb)] as usize; let bp = if ts == 0 { bb } else { self.apply(ts, bb) };
        let nib = self.mask_at(f, bp); let mut o = [false; 4];
        for d in 0..4 { let (z, win) = self.mv(bb, d); if z == bb { continue; }
            let zp = if ts == 0 { z } else { self.apply(ts, z) };
            o[d] = (0..4).any(|dd| nib >> dd & 1 != 0 && { let (y, w) = self.mv(bp, dd); w == win && y == zp }); }
        o
    }
    /// value of a board to move at half-sum h, from the layers h + 1 and h + 2
    pub fn value(&self, b: u64, h: usize, v1: &Layer, v2: &Layer) -> f32 {
        let mut best = 0f32; let (l1, l2) = (self.lists[h + 1].len(), self.lists[h + 2].len());
        for d in 0..4 { let (a, win) = self.mv(b, d); if a == b { continue; }
            if win { let w = self.goal_value(a); if w >= 1.0 { return 1.0; } if w > best { best = w; } continue; }
            let (ap, r) = self.canon_of(a);
            let (mut c0, mut j, mut emp, mut ne) = (0usize, 0usize, [0usize; 16], 0usize);
            for i in 0..16 { let v = (ap >> (4 * i)) & 15; if v == X { continue; }
                if v == 0 { emp[ne] = j; ne += 1; } else { c0 += v as usize * self.pw[j]; } j += 1; }
            let mut s = 0f64;
            for e in &emp[..ne] { let w = self.pw[*e];
                s += 0.9 * v1.at(r * l1 + self.pos[c0 + w] as usize) as f64 + 0.1 * v2.at(r * l2 + self.pos[c0 + 2 * w] as usize) as f64; }
            let val = (s / ne as f64) as f32; if val > best { best = val; } }
        best
    }
    pub fn lookup(&self, f: &File, b: u64) -> f32 {
        let (bp, r) = self.canon_of(b); let c = self.content(bp); let h = self.hof[c] as usize;
        let at = (self.off[h] / 4 + (r * self.lists[h].len() + self.pos[c] as usize) as u64) * self.vb as u64;
        if self.vb == 4 { let mut buf = [0u8; 4]; f.read_exact_at(&mut buf, at).unwrap(); f32::from_le_bytes(buf) }
        else { let mut buf = [0u8; 2]; f.read_exact_at(&mut buf, at).unwrap(); u16::from_le_bytes(buf) as f32 / 65535.0 }
    }
    /// read the value format of a table from its length
    pub fn set_format(&mut self, f: &File) {
        let n = self.off[self.hmax + 3] / 4; let len = f.metadata().unwrap().len();
        self.vb = if len == n * 4 { 4 } else { assert_eq!(len, n * 2, "not a value table of this level"); 2 };
    }
    /// value from an empty region with one random spawn, for the block layout m
    pub fn start(&self, f: &File, m: usize) -> f64 {
        let mut s = 0f64;
        for i in 0..16 { if m >> i & 1 != 0 { continue; } let b = self.board(m, 0);
            s += 0.9 * self.lookup(f, b | 1 << (4 * i)) as f64 + 0.1 * self.lookup(f, b | 2 << (4 * i)) as f64; }
        s / self.n as f64
    }
}


/// a value layer kept in memory: f32, or u16 (value x 65535) to halve the memory of the large solves
pub struct Layer { pub f: Vec<f32>, pub h: Vec<u16> }
impl Layer {
    pub fn empty() -> Layer { Layer { f: Vec::new(), h: Vec::new() } }
    pub fn new(v: Vec<f32>, half: bool) -> Layer { if half { Layer { h: v.iter().map(|&x| (x * 65535.0).round() as u16).collect(), f: Vec::new() } } else { Layer { f: v, h: Vec::new() } } }
    #[inline(always)] pub fn at(&self, i: usize) -> f32 { if self.h.is_empty() { self.f[i] } else { self.h[i] as f32 * (1.0 / 65535.0) } }
}

/// a real board (exponents) as a board of the blocks game: None unless its tiles 2^g and above are k distinct tiles
pub fn to_blocks(rb: u64, g: usize, k: usize) -> Option<u64> {
    let (mut b, mut seen, mut cnt) = (0u64, 0u32, 0);
    for i in 0..16 { let e = (rb >> (4 * i)) & 15; if e as usize >= g { if seen >> e & 1 != 0 { return None; } seen |= 1 << e; cnt += 1; b |= X << (4 * i); } else { b |= e << (4 * i); } }
    if cnt == k { Some(b) } else { None }
}
