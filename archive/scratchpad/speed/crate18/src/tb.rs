//! tb: exact tables of real play around the chain (MATH.md Proposition 123), shared by src/bin/tb.rs and the players.
//! A frame = the chain (the k pairwise distinct tiles 2^G and above, with their real values) in one of a list of kept
//! placements (the ones real play uses, runs/tbspec.py), the other n = 16 - k cells below 2^G. Inside the frame the
//! game is solved exactly; a move that leaves it (the chain moves to a placement that is not kept, or a tile 2^G is
//! made) is worth its reward plus the network value of its afterstate. Values are expected scores, as the network's.
use std::collections::HashMap;
use std::fs::File;
use std::os::unix::fs::FileExt;

/// The contents of the n free cells (digit j = exponent in the j-th free cell, below g) are ranked inside their layer
/// (half-sum h = sum of 2^(e-1)) in the order of the base-g number with digit n-1 as the most significant.
/// cnt[j][r] = number of ways to fill the digits 0..j with half-sum r; pre[(j * nr + r) * 16 + d] = sum over e < d of
/// cnt[j][r - val(e)]. lsize[h] = cnt[n][h].
pub struct Tb { pub g: u64, pub chain: Vec<u64>, pub k: usize, pub n: usize, pub cbs: Vec<u64>, pub map: HashMap<u64, usize>, pub free: Vec<Vec<usize>>,
    pub pw: Vec<usize>, pub nr: usize, pub cnt: Vec<Vec<usize>>, pub pre: Vec<u32>, pub lsize: Vec<usize>, pub hmax: usize, pub poff: Vec<u64>, pub perm: [[usize; 16]; 8],
    /// cand[16-bit mask of the chain cells] = the codes placement * 8 + turn of the placements with that mask: the turn brings a
    /// board with that mask into the orientation of the placement. cmask[p] = 0xF on the chain cells of placement p.
    pub cand: Vec<Vec<u16>>, pub cmask: Vec<u64>, pub spread: [u16; 256],
    /// voff[h] = offset of layer h in a value file (f32 per state, placement p and rank r at 4 (p lsize[h] + r))
    pub voff: Vec<u64>,
    /// Ready patterns (spec lines "ready P CELL:EXP ..."): for placement P, in its orientation, a board whose cells hold
    /// these exponents is a success of the probability mode (a chain ready to merge into the smallest chain tile).
    /// Stored as (mask, value) pairs. loff[h] = byte offset of layer h in a low-mask file (1 bit per state).
    pub ready: Vec<Vec<(u64, u64)>>, pub loff: Vec<u64>,
    /// Ceilings (spec line "cap CELL:MAXEXP ...", one placement only): a free cell of the placement holds at most
    /// 2^MAXEXP (below 2^g without a cap). capj[j] = number of exponents allowed in the j-th free cell, capc[cell] =
    /// largest exponent allowed in a cell. A board with a free cell above its ceiling is outside the frame.
    pub capj: Vec<usize>, pub capc: [u8; 16], pub capped: bool }

#[inline(always)] pub fn hval(e: usize) -> usize { if e == 0 { 0 } else { 1 << (e - 1) } }

impl Tb {
    /// spec file: line 1 G, line 2 the chain exponents, then "COUNT CHAINBOARD(hex)" per kept placement (canonical:
    /// the smallest u64 among the 8 symmetries of the chain-only board). At most `maxp` placements are read.
    pub fn load(spec: &str, maxp: usize) -> Tb {
        let txt = std::fs::read_to_string(spec).unwrap(); let mut it = txt.lines();
        let g: u64 = it.next().unwrap().trim().parse().unwrap();
        let chain: Vec<u64> = it.next().unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect();
        let lines: Vec<&str> = it.filter(|l| !l.trim().is_empty()).collect();
        let cbs: Vec<u64> = lines.iter().filter(|l| !l.starts_with("ready") && !l.starts_with("cap")).take(maxp).map(|l| u64::from_str_radix(l.split_whitespace().nth(1).unwrap(), 16).unwrap()).collect();
        let mut ready: Vec<Vec<(u64, u64)>> = vec![Vec::new(); cbs.len()];
        for l in lines.iter().filter(|l| l.starts_with("ready")) { let mut w = l.split_whitespace().skip(1); let pi: usize = w.next().unwrap().parse().unwrap();
            let (mut m, mut v) = (0u64, 0u64); for x in w { let (c, e) = x.split_once(':').unwrap(); let (c, e): (u64, u64) = (c.parse().unwrap(), e.parse().unwrap()); m |= 15 << (4 * c); v |= e << (4 * c); }
            if pi < ready.len() { ready[pi].push((m, v)); } }
        let (k, gs) = (chain.len(), g as usize); let n = 16 - k;
        assert!(chain.iter().all(|&e| e >= g) && !cbs.is_empty());
        let mut perm = [[0usize; 16]; 8];
        for t in 0..8 { for r in 0..4 { for c in 0..4 { let (mut a, mut b) = (r, c);
            if t & 1 != 0 { std::mem::swap(&mut a, &mut b); } if t & 2 != 0 { b = 3 - b; } if t & 4 != 0 { a = 3 - a; }
            perm[t][4 * r + c] = 4 * a + b; } } }
        let free: Vec<Vec<usize>> = cbs.iter().map(|&cb| (0..16).filter(|&i| (cb >> (4 * i)) & 15 == 0).collect()).collect();
        assert!(free.iter().all(|f| f.len() == n));
        let map: HashMap<u64, usize> = cbs.iter().enumerate().map(|(i, &c)| (c, i)).collect();
        let pw: Vec<usize> = (0..n).map(|j| gs.pow(j as u32)).collect();
        let mut capc = [(g - 1) as u8; 16]; let mut capped = false;
        for l in lines.iter().filter(|l| l.starts_with("cap ")) { for x in l.split_whitespace().skip(1) { let (c, e) = x.split_once(':').unwrap(); let (c, e): (usize, u8) = (c.parse().unwrap(), e.parse().unwrap());
            assert!(e >= 2 && (e as u64) < g, "a ceiling must allow the spawned tiles and stay below 2^G"); capc[c] = e; capped = true; } }
        assert!(!capped || cbs.len() == 1, "ceilings by cell need a spec with one placement (use capj for several)");
        let mut capj: Vec<usize> = free[0].iter().map(|&c| capc[c] as usize + 1).collect();
        // "capj E0 E1 ...": the ceiling of the j-th free cell of every placement (free cells in increasing cell order)
        if let Some(l) = lines.iter().find(|l| l.starts_with("capj ")) { let e: Vec<usize> = l.split_whitespace().skip(1).map(|x| x.parse().unwrap()).collect();
            assert!(!capped && e.len() == n && e.iter().all(|&x| x >= 2 && (x as u64) < g)); capj = e.iter().map(|x| x + 1).collect(); capped = true; }
        let hmax = n << (g - 2); let nr = hmax + 3;
        let mut cnt = vec![vec![0usize; nr]; n + 1]; cnt[0][0] = 1;
        for j in 0..n { for r in 0..nr { let mut c = 0; for e in 0..capj[j] { if hval(e) <= r { c += cnt[j][r - hval(e)]; } } cnt[j + 1][r] = c; } }
        let mut pre = vec![0u32; n * nr * 16]; crate::net::advise_huge(pre.as_mut_ptr(), pre.len());
        for j in 0..n { for r in 0..nr { let mut c = 0usize; for e in 0..capj[j] { assert!(c <= u32::MAX as usize); pre[(j * nr + r) * 16 + e] = c as u32; if hval(e) <= r { c += cnt[j][r - hval(e)]; } } } }
        let lsize: Vec<usize> = cnt[n].clone();
        let mut poff = vec![0u64; hmax + 4]; for h in 0..hmax + 3 { poff[h + 1] = poff[h] + ((cbs.len() * lsize[h] + 3) / 4) as u64; }
        let cmask: Vec<u64> = cbs.iter().map(|&cb| { let mut m = 0u64; for i in 0..16 { if (cb >> (4 * i)) & 15 != 0 { m |= 15 << (4 * i); } } m }).collect();
        let ap = |t: usize, b: u64| -> u64 { let mut o = 0; for i in 0..16 { o |= ((b >> (4 * i)) & 15) << (4 * perm[t][i]); } o };
        let mut cand: Vec<Vec<u16>> = vec![Vec::new(); 65536];
        for (p, &cb) in cbs.iter().enumerate() { for t0 in 0..8 { let o = ap(t0, cb);       // an orientation of the placement
            let t = (0..8).find(|&t| ap(t, o) == cb).unwrap();                               // the turn that brings it back
            let mut m = 0usize; for i in 0..16 { if (o >> (4 * i)) & 15 != 0 { m |= 1 << i; } }
            let code = (p * 8 + t) as u16;
            if !cand[m].contains(&code) { cand[m].push(code); } } }
        let mut spread = [0u16; 256]; for v in 0..256usize { let mut o = 0u16; for i in 0..8 { if v >> i & 1 != 0 { o |= 1 << (2 * i); } } spread[v] = o; }
        let mut voff = vec![0u64; hmax + 4]; for h in 0..hmax + 3 { voff[h + 1] = voff[h] + 4 * (cbs.len() * lsize[h]) as u64; }
        let mut loff = vec![0u64; hmax + 4]; for h in 0..hmax + 3 { loff[h + 1] = loff[h] + ((cbs.len() * lsize[h] + 7) / 8) as u64; }
        Tb { g, chain, k, n, cbs, map, free, pw, nr, cnt, pre, lsize, hmax, poff, perm, cand, cmask, spread, voff, ready, loff, capj, capc, capped }
    }
    #[inline] pub fn chain_board(&self, b: u64) -> (u64, usize) {
        let (mut o, mut cnt) = (0u64, 0); for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= self.g { o |= e << (4 * i); cnt += 1; } } (o, cnt)
    }
    pub fn apply(&self, t: usize, b: u64) -> u64 { let mut o = 0; for i in 0..16 { o |= ((b >> (4 * i)) & 15) << (4 * self.perm[t][i]); } o }
    /// the placement of a board of the frame, the board turned into the orientation of that placement, and the turn
    #[inline] pub fn norm(&self, b: u64) -> Option<(usize, u64, usize)> {
        // 16-bit mask of the cells with a tile 2^g or above: a nibble plus 16 - g carries into bit 4 of its byte
        let add = (16 - self.g) * 0x0101010101010101;
        let e = (b & 0x0F0F0F0F0F0F0F0F) + add; let o = ((b >> 4) & 0x0F0F0F0F0F0F0F0F) + add;
        let ge = (((e >> 4) & 0x0101010101010101).wrapping_mul(0x0102040810204080) >> 56) as usize;
        let go = (((o >> 4) & 0x0101010101010101).wrapping_mul(0x0102040810204080) >> 56) as usize;
        let m = (self.spread[ge] | self.spread[go] << 1) as usize;
        for &code in unsafe { self.cand.get_unchecked(m) } {
            let (p, t) = (code as usize / 8, code as usize % 8);
            let b2 = if t == 0 { b } else { self.apply(t, b) };
            if b2 & self.cmask[p] == self.cbs[p] { if self.capped && !self.under_caps(p, b2) { continue; } return Some((p, b2, t)); } }
        None
    }
    /// A capped frame read through a relabelling of its fixed tiles (MATH.md Lemma 129): the board, turned, holds on the
    /// chain cells of placement 0 distinct tiles in the same order of sizes as the chain, and every other cell is
    /// under its ceiling. Twin frames (the chain holds a 2^g): the smallest real fixed tile must be that 2^g, and the
    /// play below is the same game until a tile 2^g is made. Other frames (only larger tiles are fixed): every free
    /// tile must be below the smallest real fixed tile, whatever the fixed tiles are, and the play is the same game
    /// until a free tile reaches that size. Returns the placement, the turned real board, the board to look up and the turn. Returns the turned real board, the board with the chain
    /// written over its fixed cells (the one to look up) and the turn. None when the board is in the frame as it is.
    pub fn norm_rel(&self, b: u64) -> Option<(usize, u64, u64, usize)> {
        if !self.capped { return None; }
        for p in 0..self.cbs.len() {
            let cells: Vec<usize> = (0..16).filter(|&i| (self.cbs[p] >> (4 * i)) & 15 != 0).collect();
            let ch: Vec<u64> = cells.iter().map(|&i| (self.cbs[p] >> (4 * i)) & 15).collect();
            let low = *ch.iter().min().unwrap();
            for t in 0..8 { let b2 = if t == 0 { b } else { self.apply(t, b) };
                let tl: Vec<u64> = cells.iter().map(|&i| (b2 >> (4 * i)) & 15).collect();
                if tl == ch { continue; }
                // same order of sizes as the chain, no 32768
                let same_order = (0..tl.len()).all(|x| (0..tl.len()).all(|y| (tl[x] > tl[y]) == (ch[x] > ch[y])));
                // twin frames (the chain holds a 2^g): the real board must hold it too, on the same cell. Other frames
                // (the tile 2^g to make extends the chain): no free tile may reach the smallest real fixed tile, and
                // until then nothing merges with a fixed tile
                let lo_real = *tl.iter().min().unwrap();
                if !same_order || tl.iter().any(|&e| e >= 15 || e == 0) { continue; }
                if low == self.g { if lo_real != low { continue; } }
                else if self.free[p].iter().any(|&c| (b2 >> (4 * c)) & 15 >= lo_real) { continue; }
                if !self.under_caps(p, b2) { continue; }
                return Some((p, b2, (b2 & !self.cmask[p]) | self.cbs[p], t)); } }
        None
    }
    /// every free cell of the board (in the orientation of placement p) is at or below its ceiling
    #[inline] pub fn under_caps(&self, p: usize, b2: u64) -> bool { self.free[p].iter().enumerate().all(|(j, &c)| (((b2 >> (4 * c)) & 15) as usize) < self.capj[j]) }
    /// number of tiles 2^g and above
    #[inline] pub fn big_count(&self, b: u64) -> usize {
        let add = (16 - self.g) * 0x0101010101010101;
        let e = (b & 0x0F0F0F0F0F0F0F0F) + add; let o = ((b >> 4) & 0x0F0F0F0F0F0F0F0F) + add;
        (((e >> 4) & 0x0101010101010101).count_ones() + ((o >> 4) & 0x0101010101010101).count_ones()) as usize
    }
    #[inline(always)] pub fn pre_at(&self, j: usize, r: usize, d: usize) -> usize { unsafe { *self.pre.get_unchecked((j * self.nr + r) * 16 + d) as usize } }
    /// Probability mode: the value of a move that makes a tile 2^g. 1 when the new tile touches its twin (the chain
    /// holds a 2^g) or, if it has none, the smallest tile of the chain (it then extends the chain), `dirty` otherwise.
    pub fn goal_prob(&self, a: u64, dirty: f32) -> f32 {
        let g = self.g; let mut gc = [0usize; 4]; let mut ng = 0; let (mut tail, mut te) = (16usize, 16u64);
        for i in 0..16 { let e = (a >> (4 * i)) & 15; if e == g { if ng < 4 { gc[ng] = i; } ng += 1; } else if e > g && e < te { te = e; tail = i; } }
        let adj = |x: usize, y: usize| (x / 4).abs_diff(y / 4) + (x % 4).abs_diff(y % 4) == 1;
        let ok = match ng { 2 => adj(gc[0], gc[1]), 1 => tail < 16 && adj(gc[0], tail), _ => false };
        if ok { 1.0 } else { dirty }
    }
    /// the multiset of the tiles 2^g and above of a board, packed (4 bits of count per exponent): equal to `chain_key`
    /// of a frame exactly when the board holds the chain of that frame
    #[inline] pub fn big_key(&self, b: u64) -> u64 { let mut k = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= self.g { k += 1 << (4 * (e - self.g)); } } k }
    pub fn chain_key(&self) -> u64 { let mut k = 0u64; for &e in &self.chain { k += 1 << (4 * (e - self.g)); } k }
    /// the same by the plain definition (used by the checks)
    pub fn norm_ref(&self, b: u64) -> Option<(usize, u64, usize)> {
        let (cb, cnt) = self.chain_board(b);
        if cnt != self.k { return None; }
        if let Some(&p) = self.map.get(&cb) { if !self.capped || self.under_caps(p, b) { return Some((p, b, 0)); } }
        for t in 1..8 { if let Some(&p) = self.map.get(&self.apply(t, cb)) { let b2 = self.apply(t, b); if !self.capped || self.under_caps(p, b2) { return Some((p, b2, t)); } } }
        None
    }
    /// the digits of a board of placement p and their half-sum
    #[inline] pub fn digits(&self, p: usize, b: u64) -> ([u8; 16], usize) {
        let (mut d, mut h) = ([0u8; 16], 0); for (j, &cell) in self.free[p].iter().enumerate() { let e = ((b >> (4 * cell)) & 15) as usize; d[j] = e as u8; h += hval(e); } (d, h)
    }
    /// rank of the digits inside their layer h
    #[inline] pub fn rank(&self, d: &[u8; 16], h: usize) -> usize {
        let (mut r, mut pos) = (h, 0usize);
        for j in (0..self.n).rev() { let e = d[j] as usize; pos += unsafe { *self.pre.get_unchecked((j * self.nr + r) * 16 + e) } as usize; r -= hval(e); }
        pos
    }
    /// the contents (as base-g numbers) of layer h, in rank order (u64: 9^11 contents do not fit 32 bits).
    /// The layer is cut on its two most significant digits and the parts are filled in parallel.
    pub fn layer(&self, h: usize) -> Vec<u64> {
        use rayon::prelude::*;
        let mut out = vec![0u64; self.lsize[h]]; let n = self.n; crate::net::advise_huge(out.as_mut_ptr(), out.len());
        fn rec(tb: &Tb, j: usize, r: usize, c: usize, out: &mut [u64], pos: &mut usize) {
            if j == 0 { if r == 0 { out[*pos] = c as u64; *pos += 1; } return; }
            for e in 0..tb.capj[j - 1] { if hval(e) <= r && tb.cnt[j - 1][r - hval(e)] > 0 { rec(tb, j - 1, r - hval(e), c + e * tb.pw[j - 1], out, pos); } }
        }
        if n < 2 { let mut pos = 0; rec(self, n, h, 0, &mut out, &mut pos); assert_eq!(pos, out.len()); return out; }
        // parts in rank order: digit n-1 ascending, then digit n-2 ascending
        let mut parts: Vec<(usize, usize, usize)> = Vec::new();
        for e1 in 0..self.capj[n - 1] { if hval(e1) > h { continue; } let r1 = h - hval(e1);
            for e2 in 0..self.capj[n - 2] { if hval(e2) > r1 { continue; } let r2 = r1 - hval(e2);
                if self.cnt[n - 2][r2] > 0 { parts.push((r2, e1 * self.pw[n - 1] + e2 * self.pw[n - 2], self.cnt[n - 2][r2])); } } }
        let mut rest: &mut [u64] = &mut out; let mut jobs: Vec<(usize, usize, &mut [u64])> = Vec::with_capacity(parts.len());
        for &(r2, c, len) in &parts { let (x, y) = rest.split_at_mut(len); rest = y; jobs.push((r2, c, x)); }
        assert!(rest.is_empty());
        jobs.into_par_iter().for_each(|(r2, c, sl)| { let mut pos = 0; rec(self, n - 2, r2, c, sl, &mut pos); assert_eq!(pos, sl.len()); });
        out
    }
    pub fn board(&self, p: usize, c: usize) -> u64 {
        let (mut b, mut x, gs) = (self.cbs[p], c, self.g as usize);
        for &cell in &self.free[p] { b |= ((x % gs) as u64) << (4 * cell); x /= gs; } b
    }
    /// The exact value of an afterstate a2 of placement p (in the orientation of the placement) read from a value
    /// file of this frame: the mean over the spawns of the values of the boards that follow.
    /// `flen` = length of the value file: a file written with `--vmax` holds only its first layers, and an afterstate
    /// whose spawns fall beyond them gives None (the caller then asks the network).
    pub fn after_value(&self, f: &File, flen: u64, p: usize, a2: u64) -> Option<f32> {
        let (mut dg, h) = self.digits(p, a2); let (mut s, mut ne) = (0f64, 0usize); let mut buf = [0u8; 4];
        if self.voff[h + 3] > flen { return None; }
        for j in 0..self.n { if dg[j] != 0 { continue; } ne += 1;
            for (tile, pr) in [(1u8, 0.9f64), (2u8, 0.1f64)] { dg[j] = tile; let hh = h + tile as usize;
                f.read_exact_at(&mut buf, self.voff[hh] + 4 * (p * self.lsize[hh] + self.rank(&dg, hh)) as u64).unwrap();
                s += pr * f32::from_le_bytes(buf) as f64; }
            dg[j] = 0; }
        Some(if ne == 0 { 0.0 } else { (s / ne as f64) as f32 })
    }
    /// The exact value of a board to move b of placement p (in the orientation of the placement) read from a value
    /// file of this frame. None when the layer of the board is not in the file (`--vmax`).
    pub fn state_value(&self, f: &File, flen: u64, p: usize, b: u64) -> Option<f32> {
        let (dg, h) = self.digits(p, b); let off = self.voff[h] + 4 * (p * self.lsize[h] + self.rank(&dg, h)) as u64;
        if off + 4 > flen || self.voff[h + 1] > flen { return None; }
        let mut buf = [0u8; 4]; f.read_exact_at(&mut buf, off).unwrap(); Some(f32::from_le_bytes(buf))
    }
    /// a board of placement p (in its orientation) that matches a ready pattern
    #[inline] pub fn is_ready(&self, p: usize, a2: u64) -> bool { self.ready[p].iter().any(|&(m, v)| a2 & m == v) }
    /// the bit of the board b of placement p in a low-mask file (`tb solve --low T FILE`: value below T)
    pub fn low_at(&self, f: &File, p: usize, b: u64) -> bool {
        let (d, h) = self.digits(p, b); let i = p * self.lsize[h] + self.rank(&d, h); let mut buf = [0u8; 1];
        f.read_exact_at(&mut buf, self.loff[h] + (i / 8) as u64).unwrap();
        (buf[0] >> (i & 7)) & 1 == 1
    }
    /// the stored move (2 bits) of the board b of placement p
    pub fn pol_at(&self, f: &File, p: usize, b: u64) -> usize {
        let (d, h) = self.digits(p, b); let i = p * self.lsize[h] + self.rank(&d, h); let mut buf = [0u8; 1];
        f.read_exact_at(&mut buf, self.poff[h] + (i / 4) as u64).unwrap();
        ((buf[0] >> (2 * (i & 3))) & 3) as usize
    }
}
