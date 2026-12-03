//! blkt: the exact solver of the blocks game (see src/bin/blk.rs for the game and the method) and the reader of its
//! move-mask tables (BlkMask), used by src/bin/luck.rs.
use rayon::prelude::*;
use std::arch::x86_64::{_pdep_u64, _pext_u64};

pub const X: u64 = 15;
pub const LOW: u64 = 0x1111_1111_1111_1111;
pub fn hv(e: usize) -> usize { if e == 0 { 0 } else { 1 << (e - 1) } }

/// move table of a line of `len` cells towards cell 0: new line, bit 16 = a tile 2^g was made
fn line_table(len: usize, g: usize, rev: bool) -> Vec<u32> {
    let flip = |r: usize| -> usize { let mut o = 0; for i in 0..len { o |= ((r >> (4 * i)) & 15) << (4 * (len - 1 - i)); } o };
    (0..1usize << (4 * len)).map(|r0| { let r = if rev { flip(r0) } else { r0 };
        let mut t = [0u64; 4]; let (mut m, mut win, mut merged) = (0usize, false, true);
        for i in 0..len { let v = ((r >> (4 * i)) & 15) as u64; if v == 0 { continue; }
            if !merged && t[m - 1] == v && v != X { t[m - 1] = v + 1; if v + 1 == g as u64 { win = true; } merged = true; }
            else { t[m] = v; m += 1; merged = false; } }
        let mut o = 0usize; for i in 0..len { o |= (t[i] as usize) << (4 * i); }
        (if rev { flip(o) } else { o }) as u32 | if win { 1 << 16 } else { 0 } }).collect()
}

pub struct Blk {
    pub rows: usize, pub g: usize, pub n: usize, pub nl: usize, pub m: usize,
    pub rl: Vec<u32>, pub rr: Vec<u32>, cu: Vec<u32>, cd: Vec<u32>, colmask: [u64; 4],
    pub lidx: Vec<u32>, pub bm: Vec<u64>, pub fm: Vec<u64>, pub masks: Vec<u32>,
    /// per chunk of four tiles: half-sum of a pattern (u16::MAX = not a content), index in its class, the classes
    pub hs: Vec<Vec<u16>>, pub idx: Vec<Vec<u32>>, pub lists: Vec<Vec<Vec<u16>>>,
    /// t[j][r] = number of contents of the chunks 0..=j with half-sum r; pre[j][r * w[j] + v] = number of those whose
    /// chunk j has a half-sum below v
    pub t: Vec<Vec<u64>>, pub pre: Vec<Vec<u64>>, pub w: Vec<usize>, pub hmax: usize,
    /// per set of block cells: the symmetry that turns it onto its listed layout (0 without --sym)
    pub symof: Vec<u8>,
    /// home condition of the win (empty = none): for each of the 8 turns, (the cells of the blocks, the cells where the
    /// new tile 2^g may stand), one bit per cell at the low bit of its nibble. A win elsewhere is worth `away`.
    pub home: Vec<(u64, u64)>, pub away: f32,
}

impl Blk {
    pub fn new(rows: usize, g: usize, k: usize, only: Option<Vec<u32>>, usesym: bool) -> Blk {
        assert!(rows >= 2 && rows <= 4 && g >= 3 && g <= 11);
        let nc = 4 * rows; let n = nc - k; let m = (n + 3) / 4; let top = hv(g - 1);
        let nib = |x: u32| -> u64 { let mut o = 0u64; for c in 0..nc { if x >> c & 1 == 1 { o |= X << (4 * c); } } o };
        let allm: Vec<u32> = (0u32..1 << nc).filter(|x| x.count_ones() as usize == k).collect();
        let mut symof = vec![0u8; 1 << nc]; let mut repof: Vec<u32> = Vec::new();
        let masks: Vec<u32> = if usesym {
            assert!(rows == 4);
            for t in 0..1000u64 { let b = t.wrapping_mul(0x9E3779B97F4A7C15) ^ (t << 37); for s in 0..8 { assert!(fsym(b, s) == sym(b, s)); } }
            repof = vec![u32::MAX; 1 << nc];
            let allowed: Vec<u32> = match only {
                Some(ref o) => { assert!(o.iter().all(|x| x.count_ones() as usize == k)); o.clone() }
                None => allm.clone(),
            };
            let mut in_allowed = vec![false; 1 << nc];
            for &x in &allowed { in_allowed[x as usize] = true; }
            for &x in &allowed {
                let (mut best, mut bs) = (x, 0usize);
                for s in 0..8 {
                    let t = sym(nib(x), s);
                    let mk = unsafe { _pext_u64(t & (t >> 1) & (t >> 2) & (t >> 3), LOW) } as u32;
                    if in_allowed[mk as usize] && mk < best { best = mk; bs = s; }
                }
                repof[x as usize] = best;
                symof[x as usize] = bs as u8;
            }
            let mut mlist: Vec<u32> = allowed.iter().copied().filter(|&x| repof[x as usize] == x).collect();
            mlist.sort_unstable();
            mlist.dedup();
            mlist
        } else {
            match only {
                Some(o) => { assert!(o.iter().all(|x| x.count_ones() as usize == k)); o }
                None => allm.clone(),
            }
        };
        let nl = masks.len();
        let mut lidx = vec![u32::MAX; 1 << nc]; for (i, &x) in masks.iter().enumerate() { lidx[x as usize] = i as u32; }
        if usesym {
            for x in 0..(1 << nc) {
                if repof[x] != u32::MAX { lidx[x] = lidx[repof[x] as usize]; }
            }
        }
        let all = if nc == 16 { u64::MAX } else { (1u64 << (4 * nc)) - 1 };
        let bm: Vec<u64> = masks.iter().map(|&x| nib(x)).collect(); let fm: Vec<u64> = bm.iter().map(|&b| all & !b).collect();
        let mut colmask = [0u64; 4]; for c in 0..4 { for r in 0..rows { colmask[c] |= X << (4 * (4 * r + c)); } }
        let (mut hs, mut idx, mut lists) = (Vec::new(), Vec::new(), Vec::new());
        for j in 0..m { let len = (n - 4 * j).min(4); let vm = len * top;
            let mut h = vec![u16::MAX; 1 << 16]; let mut ix = vec![0u32; 1 << 16]; let mut ls: Vec<Vec<u16>> = vec![Vec::new(); vm + 1];
            for p in 0..1usize << (4 * len) { let mut s = 0; let mut ok = true;
                for i in 0..len { let d = (p >> (4 * i)) & 15; if d >= g { ok = false; } s += hv(d.min(g - 1)); }
                if ok { h[p] = s as u16; ix[p] = ls[s].len() as u32; ls[s].push(p as u16); } }
            hs.push(h); idx.push(ix); lists.push(ls); }
        let hmax = n * top;
        let (mut t, mut pre, mut w): (Vec<Vec<u64>>, Vec<Vec<u64>>, Vec<usize>) = (Vec::new(), Vec::new(), Vec::new());
        for j in 0..m { let vm = lists[j].len() - 1; w.push(vm + 2);
            let mut tj = vec![0u64; hmax + 1]; let mut pj = vec![0u64; (hmax + 1) * (vm + 2)];
            for r in 0..=hmax { let mut acc = 0u64;
                for v in 0..=vm { pj[r * (vm + 2) + v] = acc;
                    if v <= r { acc += lists[j][v].len() as u64 * if j == 0 { (r == v) as u64 } else { t[j - 1][r - v] }; } }
                pj[r * (vm + 2) + vm + 1] = acc; tj[r] = acc; }
            t.push(tj); pre.push(pj); }
        Blk { rows, g, n, nl, m, rl: line_table(4, g, false), rr: line_table(4, g, true), cu: line_table(rows, g, false), cd: line_table(rows, g, true),
            colmask, lidx, bm, fm, masks, hs, idx, lists, t, pre, w, hmax, symof, home: Vec::new(), away: 0.0 }
    }
    pub fn len(&self, h: usize) -> usize { if h > self.hmax { 0 } else { self.t[self.m - 1][h] as usize } }
    /// place of a content (tiles packed four bits each) inside its layer of half-sum h
    #[inline(always)] pub fn rank(&self, h: usize, c: u64) -> usize { unsafe {
        match self.m {
            1 => *self.idx.get_unchecked(0).get_unchecked(c as usize & 0xFFFF) as usize,
            2 => {
                let p1 = (c >> 16) as usize & 0xFFFF;
                let v1 = *self.hs.get_unchecked(1).get_unchecked(p1) as usize;
                let k = *self.pre.get_unchecked(1).get_unchecked(h * *self.w.get_unchecked(1) + v1)
                    + *self.idx.get_unchecked(1).get_unchecked(p1) as u64 * *self.t.get_unchecked(0).get_unchecked(h - v1);
                (k + *self.idx.get_unchecked(0).get_unchecked(c as usize & 0xFFFF) as u64) as usize
            }
            3 => {
                let p2 = (c >> 32) as usize & 0xFFFF;
                let v2 = *self.hs.get_unchecked(2).get_unchecked(p2) as usize;
                let k2 = *self.pre.get_unchecked(2).get_unchecked(h * *self.w.get_unchecked(2) + v2)
                    + *self.idx.get_unchecked(2).get_unchecked(p2) as u64 * *self.t.get_unchecked(1).get_unchecked(h - v2);
                let r1 = h - v2;
                let p1 = (c >> 16) as usize & 0xFFFF;
                let v1 = *self.hs.get_unchecked(1).get_unchecked(p1) as usize;
                let k1 = k2 + *self.pre.get_unchecked(1).get_unchecked(r1 * *self.w.get_unchecked(1) + v1)
                    + *self.idx.get_unchecked(1).get_unchecked(p1) as u64 * *self.t.get_unchecked(0).get_unchecked(r1 - v1);
                (k1 + *self.idx.get_unchecked(0).get_unchecked(c as usize & 0xFFFF) as u64) as usize
            }
            _ => {
                let (mut r, mut k) = (h, 0u64);
                for j in (1..self.m).rev() { let p = (c >> (16 * j)) as usize & 0xFFFF; let v = *self.hs.get_unchecked(j).get_unchecked(p) as usize;
                    k += *self.pre.get_unchecked(j).get_unchecked(r * *self.w.get_unchecked(j) + v) + *self.idx.get_unchecked(j).get_unchecked(p) as u64 * *self.t.get_unchecked(j - 1).get_unchecked(r - v);
                    r -= v; }
                (k + *self.idx.get_unchecked(0).get_unchecked(c as usize & 0xFFFF) as u64) as usize
            }
        }
    } }
    pub fn unrank(&self, h: usize, p: usize) -> u64 {
        let (mut r, mut q, mut c) = (h, p as u64, 0u64);
        for j in (1..self.m).rev() { let w = self.w[j]; let row = &self.pre[j][r * w..(r + 1) * w];
            let mut v = 0; while row[v + 1] <= q { v += 1; }
            q -= row[v]; let tt = self.t[j - 1][r - v]; c |= (self.lists[j][v][(q / tt) as usize] as u64) << (16 * j); q %= tt; r -= v; }
        c | self.lists[0][r][q as usize] as u64
    }
    /// O(1)-amortized sequential cursor over `unrank(h, p_start..)` — replaces 64-bit divisions + linear scan
    /// with a single L1 table read for all ~500-1500 consecutive states sharing the same upper chunks!
    #[inline] pub fn unrank_cursor(&self, h: usize, p_start: usize) -> UnrankCursor<'_> {
        let mut cur = UnrankCursor { blk: self, h, next_p: p_start, hi: 0, lo: &[], q0: 0 };
        cur.refill();
        cur
    }
    #[inline(always)] pub unsafe fn mv(&self, b: u64, d: usize) -> (u64, bool) {
        let (mut o, mut w) = (0u64, 0u32);
        if d < 2 {
            let t = if d == 0 { &self.rl } else { &self.rr };
            if self.rows == 4 {
                let e0 = *t.get_unchecked((b as usize) & 0xFFFF);
                let e1 = *t.get_unchecked(((b >> 16) as usize) & 0xFFFF);
                let e2 = *t.get_unchecked(((b >> 32) as usize) & 0xFFFF);
                let e3 = *t.get_unchecked(((b >> 48) as usize) & 0xFFFF);
                o = ((e0 & 0xFFFF) as u64)
                    | (((e1 & 0xFFFF) as u64) << 16)
                    | (((e2 & 0xFFFF) as u64) << 32)
                    | (((e3 & 0xFFFF) as u64) << 48);
                w = e0 | e1 | e2 | e3;
            } else {
                for r in 0..self.rows { let e = *t.get_unchecked((b >> (16 * r)) as usize & 0xFFFF); o |= ((e & 0xFFFF) as u64) << (16 * r); w |= e; }
            }
        } else {
            let t = if d == 2 { &self.cu } else { &self.cd };
            let e0 = *t.get_unchecked(_pext_u64(b, self.colmask[0]) as usize);
            let e1 = *t.get_unchecked(_pext_u64(b, self.colmask[1]) as usize);
            let e2 = *t.get_unchecked(_pext_u64(b, self.colmask[2]) as usize);
            let e3 = *t.get_unchecked(_pext_u64(b, self.colmask[3]) as usize);
            o = _pdep_u64((e0 & 0xFFFF) as u64, self.colmask[0])
                | _pdep_u64((e1 & 0xFFFF) as u64, self.colmask[1])
                | _pdep_u64((e2 & 0xFFFF) as u64, self.colmask[2])
                | _pdep_u64((e3 & 0xFFFF) as u64, self.colmask[3]);
            w = e0 | e1 | e2 | e3;
        }
        (o, w >> 16 != 0)
    }
    /// the board turned onto its listed layout, and that layout (u32::MAX = none)
    #[inline(always)] pub unsafe fn canon(&self, b: u64) -> (u64, usize) {
        let m = _pext_u64(b & (b >> 1) & (b >> 2) & (b >> 3), LOW) as usize; let s = *self.symof.get_unchecked(m) as usize;
        (if s == 0 { b } else { fsym(b, s) }, *self.lidx.get_unchecked(m) as usize) }
    /// pass A: values of the boards of layer h seen as afterstates
    pub fn pass_a(&self, h: usize, v1: &[f32], v2: &[f32]) -> Vec<f32> {
        let nl = self.nl; let mut a = vec![0f32; self.len(h) * nl]; let rb = (4096 / nl).max(1);
        a.par_chunks_mut(nl * rb).enumerate().for_each(|(blk, rows)| { for (q, row) in rows.chunks_mut(nl).enumerate() { let p = blk * rb + q; let c = self.unrank(h, p); let mut ne = 0;
            for j in 0..self.n { if (c >> (4 * j)) & 15 != 0 { continue; } ne += 1;
                let (p1, p2) = (self.rank(h + 1, c | 1 << (4 * j)), self.rank(h + 2, c | 2 << (4 * j)));
                let (x1, x2) = (&v1[p1 * nl..(p1 + 1) * nl], &v2[p2 * nl..(p2 + 1) * nl]);
                for ((o, &u), &v) in row.iter_mut().zip(x1).zip(x2) { *o += 0.9 * u + 0.1 * v; } }
            if ne > 1 { let s = 1.0 / ne as f32; for o in row.iter_mut() { *o *= s; } } } });
        a
    }
    /// pass V: values of the states of layer h, one read of A per move
    /// the home condition: `blocks` = block cells of the home layout (bit per cell), `near` = cells where the new tile may stand
    pub fn set_home(&mut self, blocks: u32, near: u32, away: f32) { assert!(self.rows == 4);
        let spread = |m: u32| -> u64 { (0..16).map(|i| ((m >> i & 1) as u64) << (4 * i)).sum() };
        self.home = (0..8).map(|k| (fsym(spread(blocks), k), fsym(spread(near), k))).collect(); self.away = away; }
    /// value of a board on which a tile 2^g has just been made
    #[inline(always)] fn win_value(&self, b2: u64) -> f32 { if self.home.is_empty() { return 1.0; }
        let xm = b2 & (b2 >> 1) & (b2 >> 2) & (b2 >> 3) & LOW; let d = b2 ^ (self.g as u64).wrapping_mul(LOW); let gm = !(d | d >> 1 | d >> 2 | d >> 3) & LOW;
        if self.home.iter().any(|&(hm, nm)| xm == hm && gm & nm != 0) { 1.0 } else { self.away } }
    pub fn pass_v(&self, h: usize, a: &[f32], eps: Option<f32>) -> (Vec<f32>, Vec<u8>) {
        let nl = self.nl; let mut v0 = vec![0f32; self.len(h) * nl]; let rb = (4096 / nl).max(1);
        let mut mk = vec![0u8; if eps.is_some() { self.len(h) * nl } else { 0 }];
        let body = |blk: usize, rows: &mut [f32], mrows: &mut [u8]| { for (q, row) in rows.chunks_mut(nl).enumerate() { let p = blk * rb + q; let c = self.unrank(h, p);
            for (l, o) in row.iter_mut().enumerate() { unsafe {
                let b = _pdep_u64(c, *self.fm.get_unchecked(l)) | *self.bm.get_unchecked(l); let mut best = 0f32; let mut vals = [-1f32; 4];
                for d in 0..4 { let (b2, win) = self.mv(b, d); if b2 == b { continue; }
                    let val = if win { self.win_value(b2) } else { let (b2, l2) = self.canon(b2);
                        if l2 == u32::MAX as usize { 0.0 } else { *a.get_unchecked(self.rank(h, _pext_u64(b2, *self.fm.get_unchecked(l2))) * nl + l2) } };
                    vals[d] = val; if val > best { best = val; } }
                *o = best;
                // the mask of the moves within eps of the best; 0 = no advice (a lost state, or every legal move is in the mask)
                if let Some(e) = eps { if best > 0.0 { let (mut m, mut legal) = (0u8, 0u8);
                    for d in 0..4 { if vals[d] >= 0.0 { legal |= 1 << d; if vals[d] >= best - e { m |= 1 << d; } } }
                    if m != legal { *mrows.get_unchecked_mut(q * nl + l) = m; } } } } } } };
        if eps.is_some() { v0.par_chunks_mut(nl * rb).zip(mk.par_chunks_mut(nl * rb)).enumerate().for_each(|(blk, (rows, mrows))| body(blk, rows, mrows)); }
        else { v0.par_chunks_mut(nl * rb).enumerate().for_each(|(blk, rows)| body(blk, rows, &mut [])); }
        (v0, mk)
    }
    /// values of the four moves (left, right, up, down) of one state; -1 = the move changes nothing
    pub fn moves(&self, h: usize, a: &[f32], l: usize, c: u64) -> [f32; 4] { unsafe {
        let b = _pdep_u64(c, self.fm[l]) | self.bm[l]; let mut o = [-1f32; 4];
        for d in 0..4 { let (b2, win) = self.mv(b, d); if b2 == b { continue; }
            o[d] = if win { self.win_value(b2) } else { let (b2, l2) = self.canon(b2);
                if l2 == u32::MAX as usize { 0.0 } else { a[self.rank(h, _pext_u64(b2, self.fm[l2])) * self.nl + l2] } }; }
        o } }
}

/// sym with shifts and masks (4 rows)
#[inline(always)] pub fn fsym(mut b: u64, k: usize) -> u64 {
    if k & 4 != 0 { let a = (b & 0xF0F00F0FF0F00F0F) | ((b & 0x0000F0F00000F0F0) << 12) | ((b & 0x0F0F00000F0F0000) >> 12);
        b = (a & 0xFF00FF0000FF00FF) | ((a & 0x00FF00FF00000000) >> 24) | ((a & 0x00000000FF00FF00) << 24); }
    if k & 1 != 0 { b = ((b & 0xF000F000F000F000) >> 12) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x000F000F000F000F) << 12); }
    if k & 2 != 0 { b = (b >> 48) | ((b >> 16) & 0xFFFF0000) | ((b << 16) & 0xFFFF00000000) | (b << 48); }
    b }

/// the board turned by symmetry k (bit 2: transpose, bit 0: mirror the columns, bit 1: mirror the rows)
pub fn sym(b: u64, k: usize) -> u64 { let mut o = 0u64;
    for r in 0..4 { for c in 0..4 { let (mut r2, mut c2) = (r, c); if k & 4 != 0 { std::mem::swap(&mut r2, &mut c2); } if k & 1 != 0 { c2 = 3 - c2; } if k & 2 != 0 { r2 = 3 - r2; }
        o |= ((b >> (4 * (4 * r + c))) & 15) << (4 * (4 * r2 + c2)); } } o }


/// Reader of a move-mask table written by `blk ... --maskout DIR` (4 rows). A board is in the table when its tiles of
/// 2^g and more are k pairwise distinct tiles. The answer is, per direction of the caller, whether the move is within
/// eps of the exact best move of the blocks game. None = no advice (board outside, lost state, or all moves equal).
pub struct BlkMask { pub x: Blk, files: Vec<Option<std::fs::File>>, pub eps: f32 }
impl BlkMask {
    pub fn open(dir: &str) -> BlkMask {
        let meta = std::fs::read_to_string(format!("{dir}/meta.txt")).unwrap(); let p: Vec<&str> = meta.split_whitespace().collect();
        let (rows, g, k, usesym): (usize, usize, usize, bool) = (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap(), p[3] == "1");
        assert!(rows == 4); let x = Blk::new(rows, g, k, None, usesym); assert!(x.nl == p[4].parse::<usize>().unwrap());
        let files = (0..=x.hmax).map(|h| std::fs::File::open(format!("{dir}/L{h}.bin")).ok()).collect();
        BlkMask { x, files, eps: p[5].parse().unwrap() }
    }
    /// `after(d)` = the real board after the caller's move d (the board itself when the move is illegal)
    pub fn advise(&self, b: u64, after: impl Fn(usize) -> u64) -> Option<[bool; 4]> { unsafe {
        use std::os::unix::fs::FileExt;
        let x = &self.x; let (mut bb, mut h, mut seen, mut nb) = (0u64, 0usize, 0u32, 0usize);
        for i in 0..16 { let e = ((b >> (4 * i)) & 15) as usize;
            if e >= x.g { if seen >> e & 1 == 1 { return None; } seen |= 1 << e; nb += 1; bb |= X << (4 * i); } else { bb |= (e as u64) << (4 * i); h += hv(e); } }
        if nb != x.n_blocks() || h == 0 || h > x.hmax { return None; }
        let (tb, l) = x.canon(bb); if l == u32::MAX as usize { return None; }
        let m = _pext_u64(bb & (bb >> 1) & (bb >> 2) & (bb >> 3), LOW) as usize; let s = x.symof[m] as usize;
        let f = self.files[h].as_ref()?; let i = x.rank(h, _pext_u64(tb, x.fm[l])) * x.nl + l; let mut buf = [0u8; 1];
        f.read_exact_at(&mut buf, (i / 2) as u64).unwrap(); let mask = (buf[0] >> (4 * (i & 1))) & 15;
        if mask == 0 { return None; }
        let recode = |y: u64| -> u64 { let mut o = 0u64; for i in 0..16 { let e = (y >> (4 * i)) & 15; o |= (if e as usize >= x.g { X } else { e }) << (4 * i); } o };
        let mut out = [false; 4]; let mut any = false;
        for e in 0..4 { let (ab, _) = x.mv(bb, e); if ab == bb { continue; }
            let ta = if s == 0 { ab } else { fsym(ab, s) };
            if !(0..4).any(|d2| mask >> d2 & 1 == 1 && x.mv(tb, d2).0 == ta) { continue; }
            for d in 0..4 { let z = after(d); if z != b && recode(z) == recode(ab) { out[d] = true; any = true; } } }
        if any { Some(out) } else { None } } }
}

pub struct UnrankCursor<'a> {
    blk: &'a Blk,
    h: usize,
    next_p: usize,
    hi: u64,
    lo: &'a [u16],
    q0: usize,
}

impl<'a> UnrankCursor<'a> {
    #[inline(never)]
    fn refill(&mut self) {
        let len_h = self.blk.len(self.h);
        if self.next_p >= len_h {
            self.lo = &[];
            self.q0 = 0;
            return;
        }
        let (mut r, mut q, mut c) = (self.h, self.next_p as u64, 0u64);
        for j in (1..self.blk.m).rev() {
            let w = self.blk.w[j];
            let row = &self.blk.pre[j][r * w..(r + 1) * w];
            let mut v = 0;
            while row[v + 1] <= q { v += 1; }
            q -= row[v];
            let tt = self.blk.t[j - 1][r - v];
            c |= (self.blk.lists[j][v][(q / tt) as usize] as u64) << (16 * j);
            q %= tt;
            r -= v;
        }
        self.hi = c;
        self.lo = &self.blk.lists[0][r];
        self.q0 = q as usize;
    }

    #[inline(always)]
    pub fn next_content(&mut self) -> u64 {
        if self.q0 >= self.lo.len() {
            self.refill();
        }
        let c = self.hi | (unsafe { *self.lo.get_unchecked(self.q0) } as u64);
        self.q0 += 1;
        self.next_p += 1;
        c
    }
}
impl Blk { pub fn n_blocks(&self) -> usize { 4 * self.rows - self.n } }
