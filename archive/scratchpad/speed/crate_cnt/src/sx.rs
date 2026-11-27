//! sx: frames with ceilings and a split index (MATH.md Proposition 133). Same game as src/tb.rs in probability mode:
//! a few large tiles fixed on given cells (one or several placements), the other cells free under a ceiling per
//! cell. The free cells of a placement are listed in a chosen order and cut in two groups: the first NB cells
//! ("big" group, any ceiling) and the others ("small" group). A state of a layer (half-sum h of the free cells) is
//! (B, s) with half-sums hB(B) + hS(s) = h, ranked by (hB(B), index of B in its class, index of s in its class):
//!   rank = prefix_h[class of B] + idxB[B] * cntS[h - hB(B)] + rsmall[s].
//! A spawn in a small cell changes s only, so its rank costs one table read, against 39 in the ranking of tb.rs.
//! Spec file: line 1 G; line 2 the chain exponents; then one line per placement:
//!   "place C0:E0 C1:E1 ... | F0 F1 ... F(n-1)"  (fixed cells with their exponents | the free cells in digit order)
//! then "caps M0 M1 ... M(n-1)" (largest exponent of each free digit) and "split NB".
use crate::board::Tables;
use std::fs::File;
use std::os::unix::fs::FileExt;

#[inline(always)] pub fn hval(e: usize) -> usize { if e == 0 { 0 } else { 1 << (e - 1) } }
pub const BAD: u32 = u32::MAX;

pub struct Sx {
    pub g: u64, pub np: usize, pub n: usize, pub nb: usize, pub ns: usize,
    pub fixed: Vec<u64>, pub fmask: Vec<u64>, pub cells: Vec<Vec<usize>>, pub caps: Vec<usize>,
    pub pwb: Vec<usize>, pub pws: Vec<usize>, pub nbig: usize, pub nsmall: usize,
    /// half-sum of a big code and of a small code
    pub hb: Vec<u32>, pub hs: Vec<u16>,
    /// small side: number of codes per half-sum, the codes by half-sum (lss[offs[r]..offs[r + 1]]), index in the class
    pub cnts: Vec<u64>, pub lss: Vec<u32>, pub offs: Vec<usize>, pub rsmall: Vec<u32>, pub rs: usize,
    /// big side: half-sum of each class, codes by class (lbs[offb[c]..offb[c + 1]]), class and index of a code
    pub vcls: Vec<usize>, pub lbs: Vec<u32>, pub offb: Vec<usize>, pub clsb: Vec<u16>, pub idxb: Vec<u32>,
    /// boards of the big and small parts per placement
    pub bboard: Vec<Vec<u64>>, pub sboard: Vec<Vec<u64>>,
    pub hmax: usize, pub lsize: Vec<u64>, pub poff: Vec<u64>, pub perm: [[usize; 16]; 8],
    /// smallest chain exponent and the cell that holds a 2^g in each placement (16 when the chain has none)
    pub twin: Vec<usize>, pub tail: Vec<usize>,
}

impl Sx {
    pub fn load(spec: &str) -> Sx {
        let txt = std::fs::read_to_string(spec).unwrap(); let mut it = txt.lines();
        let g: u64 = it.next().unwrap().trim().parse().unwrap();
        let chain: Vec<u64> = it.next().unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect();
        let (mut fixed, mut fmask, mut cells) = (Vec::new(), Vec::new(), Vec::new());
        let (mut caps, mut nb) = (Vec::new(), 0usize); let (mut twin, mut tail) = (Vec::new(), Vec::new());
        for l in it { let l = l.trim(); if l.is_empty() { continue; }
            if let Some(r) = l.strip_prefix("place ") { let (a, b) = r.split_once('|').unwrap();
                let (mut f, mut m) = (0u64, 0u64); let (mut tw, mut tl, mut te) = (16usize, 16usize, 16u64);
                for x in a.split_whitespace() { let (c, e) = x.split_once(':').unwrap(); let (c, e): (usize, u64) = (c.parse().unwrap(), e.parse().unwrap());
                    assert!(e >= g); f |= e << (4 * c); m |= 15 << (4 * c); if e == g { tw = c; } if e < te { te = e; tl = c; } }
                let fc: Vec<usize> = b.split_whitespace().map(|x| x.parse().unwrap()).collect();
                assert_eq!(fc.len() + (m.count_ones() / 4) as usize, 16); assert!(fc.iter().all(|&c| (m >> (4 * c)) & 15 == 0));
                fixed.push(f); fmask.push(m); cells.push(fc); twin.push(tw); tail.push(tl); }
            else if let Some(r) = l.strip_prefix("caps ") { caps = r.split_whitespace().map(|x| x.parse().unwrap()).collect(); }
            else if let Some(r) = l.strip_prefix("split ") { nb = r.trim().parse().unwrap(); }
            else { panic!("spec line not understood: {l}"); } }
        let np = fixed.len(); let n = caps.len(); assert!(np > 0 && cells.iter().all(|c| c.len() == n) && nb >= 1 && nb < n);
        assert!(caps.iter().all(|&c| c >= 2 && (c as u64) < g) && chain.len() + n == 16);
        let ns = n - nb;
        let mut pwb = vec![1usize; nb + 1]; for j in 0..nb { pwb[j + 1] = pwb[j] * (caps[j] + 1); }
        let mut pws = vec![1usize; ns + 1]; for j in 0..ns { pws[j + 1] = pws[j] * (caps[nb + j] + 1); }
        let (nbig, nsmall) = (pwb[nb], pws[ns]);
        let half = |mut x: usize, pw: &[usize], off: usize, k: usize| -> usize { let mut h = 0; for j in 0..k { let d = x % (caps[off + j] + 1); x /= caps[off + j] + 1; h += hval(d); } let _ = pw; h };
        let hb: Vec<u32> = (0..nbig).map(|x| half(x, &pwb, 0, nb) as u32).collect();
        let hs: Vec<u16> = (0..nsmall).map(|x| half(x, &pws, nb, ns) as u16).collect();
        let rs = *hs.iter().max().unwrap() as usize; let vmax = *hb.iter().max().unwrap() as usize;
        // small side
        let mut cnts = vec![0u64; rs + 4]; for &h in &hs { cnts[h as usize] += 1; }
        let mut offs = vec![0usize; rs + 2]; for r in 0..=rs { offs[r + 1] = offs[r] + cnts[r] as usize; }
        let mut fill = offs.clone(); let mut lss = vec![0u32; nsmall]; let mut rsmall = vec![0u32; nsmall];
        for x in 0..nsmall { let r = hs[x] as usize; rsmall[x] = (fill[r] - offs[r]) as u32; lss[fill[r]] = x as u32; fill[r] += 1; }
        // big side
        let mut present = vec![0u32; vmax + 1]; for &h in &hb { present[h as usize] += 1; }
        let vcls: Vec<usize> = (0..=vmax).filter(|&v| present[v] > 0).collect(); let nc = vcls.len(); assert!(nc < 65535);
        let mut cof = vec![u16::MAX; vmax + 1]; for (c, &v) in vcls.iter().enumerate() { cof[v] = c as u16; }
        let mut offb = vec![0usize; nc + 1]; for c in 0..nc { offb[c + 1] = offb[c] + present[vcls[c]] as usize; }
        let mut fb = offb.clone(); let mut lbs = vec![0u32; nbig]; let mut idxb = vec![0u32; nbig]; let mut clsb = vec![0u16; nbig];
        for x in 0..nbig { let c = cof[hb[x] as usize] as usize; clsb[x] = c as u16; idxb[x] = (fb[c] - offb[c]) as u32; lbs[fb[c]] = x as u32; fb[c] += 1; }
        // boards of the parts
        let part = |p: usize, mut x: usize, off: usize, k: usize| -> u64 { let mut b = 0u64; for j in 0..k { let d = x % (caps[off + j] + 1); x /= caps[off + j] + 1; b |= (d as u64) << (4 * cells[p][off + j]); } b };
        let bboard: Vec<Vec<u64>> = (0..np).map(|p| (0..nbig).map(|x| part(p, x, 0, nb)).collect()).collect();
        let sboard: Vec<Vec<u64>> = (0..np).map(|p| (0..nsmall).map(|x| part(p, x, nb, ns)).collect()).collect();
        let hmax = vmax + rs;
        let mut lsize = vec![0u64; hmax + 4];
        for h in 0..=hmax { let mut l = 0u64; for c in 0..nc { let v = vcls[c]; if v <= h && h - v <= rs { l += (offb[c + 1] - offb[c]) as u64 * cnts[h - v]; } } lsize[h] = l; }
        let mut poff = vec![0u64; hmax + 5]; for h in 0..hmax + 4 { poff[h + 1] = poff[h] + (np as u64 * lsize[h] + 3) / 4; }
        let mut perm = [[0usize; 16]; 8];
        for t in 0..8 { for r in 0..4 { for c in 0..4 { let (mut a, mut b) = (r, c);
            if t & 1 != 0 { std::mem::swap(&mut a, &mut b); } if t & 2 != 0 { b = 3 - b; } if t & 4 != 0 { a = 3 - a; }
            perm[t][4 * r + c] = 4 * a + b; } } }
        Sx { g, np, n, nb, ns, fixed, fmask, cells, caps, pwb, pws, nbig, nsmall, hb, hs, cnts, lss, offs, rsmall, rs, vcls, lbs, offb, clsb, idxb, bboard, sboard, hmax, lsize, poff, perm, twin, tail }
    }
    pub fn states(&self) -> u64 { self.np as u64 * self.lsize.iter().sum::<u64>() }
    pub fn apply(&self, t: usize, b: u64) -> u64 { let mut o = 0; for i in 0..16 { o |= ((b >> (4 * i)) & 15) << (4 * self.perm[t][i]); } o }
    /// prefix of the classes for layer h: pre[c] = number of states of the layer in the classes before c
    pub fn prefix(&self, h: usize) -> Vec<u64> {
        let nc = self.vcls.len(); let mut pre = vec![0u64; nc + 1];
        for c in 0..nc { let v = self.vcls[c]; let k = if v <= h && h - v <= self.rs { (self.offb[c + 1] - self.offb[c]) as u64 * self.cnts[h - v] } else { 0 }; pre[c + 1] = pre[c] + k; }
        pre
    }
    /// codes (B, s) of a board that has the fixed tiles of placement p on their cells, None above a ceiling
    #[inline(always)] pub fn codes(&self, p: usize, a: u64) -> Option<(usize, usize)> {
        let c = unsafe { self.cells.get_unchecked(p) }; let (mut b, mut s) = (0usize, 0usize);
        for j in 0..self.nb { let d = ((a >> (4 * c[j])) & 15) as usize; if d > self.caps[j] { return None; } b += d * self.pwb[j]; }
        for j in 0..self.ns { let d = ((a >> (4 * c[self.nb + j])) & 15) as usize; if d > self.caps[self.nb + j] { return None; } s += d * self.pws[j]; }
        Some((b, s))
    }
    /// codes, or for a board above a ceiling the number of free tiles 2^g and above (0 = only a ceiling was passed)
    #[inline(always)] pub fn codes2(&self, p: usize, a: u64) -> Result<(usize, usize), u32> {
        let c = unsafe { self.cells.get_unchecked(p) }; let (mut b, mut s, mut over, mut big) = (0usize, 0usize, false, 0u32);
        for j in 0..self.n { let d = ((a >> (4 * unsafe { *c.get_unchecked(j) })) & 15) as usize; let cap = unsafe { *self.caps.get_unchecked(j) };
            over |= d > cap; big += (d as u64 >= self.g) as u32;
            if j < self.nb { b += d.min(cap) * self.pwb[j]; } else { s += d.min(cap) * self.pws[j - self.nb]; } }
        if over { Err(big) } else { Ok((b, s)) }
    }
    /// placement of a board in the given orientation
    #[inline(always)] pub fn place_of(&self, a: u64) -> Option<usize> { (0..self.np).find(|&p| a & self.fmask[p] == self.fixed[p]) }
    /// placement, turned board and codes of a board of the frame, over the 8 orientations
    pub fn norm(&self, b: u64) -> Option<(usize, u64, usize, usize, usize)> {
        for t in 0..8 { let b2 = if t == 0 { b } else { self.apply(t, b) };
            if let Some(p) = self.place_of(b2) { if let Some((bb, s)) = self.codes(p, b2) { return Some((p, b2, t, bb, s)); } } }
        None
    }
    /// value of an afterstate outside the frame in probability mode: a single new tile 2^g with the fixed tiles in
    /// place is worth 1 when it touches its twin (or, without a twin, the smallest fixed tile), `w` otherwise.
    /// Anything else (a ceiling passed, fixed tiles moved) is worth 0.
    pub fn goal(&self, a: u64, w: f32) -> f32 {
        let Some(p) = self.place_of(a) else { return 0.0 };
        let (mut cnt, mut cell) = (0, 16usize);
        for &c in &self.cells[p] { let e = (a >> (4 * c)) & 15; if e > self.g { return 0.0; } if e == self.g { cnt += 1; cell = c; } }
        if cnt != 1 { return 0.0; }
        let tgt = if self.twin[p] < 16 { self.twin[p] } else { self.tail[p] };
        if (cell / 4).abs_diff(tgt / 4) + (cell % 4).abs_diff(tgt % 4) == 1 { 1.0 } else { w }
    }
    pub fn board(&self, p: usize, b: usize, s: usize) -> u64 { self.fixed[p] | self.bboard[p][b] | self.sboard[p][s] }
    /// rank of (B, s) inside its layer, with the prefix of that layer
    #[inline(always)] pub fn rank(&self, pre: &[u64], h: usize, b: usize, s: usize) -> u64 {
        pre[self.clsb[b] as usize] + self.idxb[b] as u64 * self.cnts[h - self.hb[b] as usize] + self.rsmall[s] as u64
    }
    /// the stored move of a board of the frame (in the orientation of its placement)
    pub fn pol_at(&self, f: &File, p: usize, b: usize, s: usize) -> usize {
        let h = self.hb[b] as usize + self.hs[s] as usize; let pre = self.prefix(h);
        let i = p as u64 * self.lsize[h] + self.rank(&pre, h, b, s); let mut buf = [0u8; 1];
        f.read_exact_at(&mut buf, self.poff[h] + i / 4).unwrap();
        ((buf[0] >> (2 * (i & 3))) & 3) as usize
    }
    /// value of an in-frame afterstate (placement p, codes b, s, layer h): mean over the spawns of the next values
    #[inline(always)] pub fn after(&self, a: u64, p: usize, b: usize, s: usize, h: usize, v1: &[f32], v2: &[f32], pre1: &[u64], pre2: &[u64]) -> f32 {
        let c = unsafe { self.cells.get_unchecked(p) }; let vb = self.hb[b] as usize; let r = h - vb;
        let (l1, l2) = (p as u64 * self.lsize[h + 1], p as u64 * self.lsize[h + 2]);
        let cb = self.clsb[b] as usize; let ib = self.idxb[b] as u64;
        let (base1, base2) = (l1 + pre1[cb] + ib * self.cnts[r + 1], l2 + pre2[cb] + ib * self.cnts[r + 2]);
        let rsm = self.rsmall[s] as u64; let (mut sum, mut ne) = (0f64, 0u32);
        for j in 0..self.ns { if (a >> (4 * c[self.nb + j])) & 15 != 0 { continue; } ne += 1;
            let (s1, s2) = (s + self.pws[j], s + 2 * self.pws[j]);
            unsafe { sum += 0.9 * *v1.get_unchecked((base1 + *self.rsmall.get_unchecked(s1) as u64) as usize) as f64 + 0.1 * *v2.get_unchecked((base2 + *self.rsmall.get_unchecked(s2) as u64) as usize) as f64; } }
        for j in 0..self.nb { if (a >> (4 * c[j])) & 15 != 0 { continue; } ne += 1;
            let (b1, b2) = (b + self.pwb[j], b + 2 * self.pwb[j]);
            // the small half-sum stays r: the layer and the class of B move by 1 or 2
            let i1 = l1 + pre1[self.clsb[b1] as usize] + self.idxb[b1] as u64 * self.cnts[r] + rsm;
            let i2 = l2 + pre2[self.clsb[b2] as usize] + self.idxb[b2] as u64 * self.cnts[r] + rsm;
            unsafe { sum += 0.9 * *v1.get_unchecked(i1 as usize) as f64 + 0.1 * *v2.get_unchecked(i2 as usize) as f64; } }
        if ne == 0 { 0.0 } else { (sum / ne as f64) as f32 }
    }
    /// value and best move of a board of the frame
    #[inline(always)] pub fn eval(&self, t: &Tables, board: u64, h: usize, v1: &[f32], v2: &[f32], pre1: &[u64], pre2: &[u64], w: f32) -> (f32, u8) {
        let (mut best, mut bd) = (-1f32, 0u8);
        for d in 0..4 { let (a, _) = t.mv(board, d); if a == board { continue; }
            let val = match self.place_of(a) { None => 0.0, Some(p2) => match self.codes2(p2, a) { Err(0) => 0.0, Err(_) => self.goal(a, w), Ok((b2, s2)) => self.after(a, p2, b2, s2, h, v1, v2, pre1, pre2) } };
            if val > best { best = val; bd = d as u8; } }
        (best.max(0.0), bd)
    }
}
