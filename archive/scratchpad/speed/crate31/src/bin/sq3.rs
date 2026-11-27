//! The sliding squeeze: an exact lower bound with three free moves (MATH.md, "The sliding squeeze").
//! The top row holds four different big tiles and never moves. The second row holds two more big tiles (walls A and B)
//! that may slide left and right inside that row. The other ten cells hold tiles below 2^G.
//! Allowed moves: every move that leaves the top row in place and keeps both walls in the second row.
//! Won when a 2^G tile is made, lost when no allowed move is left. Probability mode, no network.
//! The strict squeeze of src/sq.rs is the same game with the walls fixed in the first two cells of the second row.
//! sq3 G [games]
use g2048::board::*;
use rayon::prelude::*;
const TOP: u64 = 15 | 14 << 4 | 13 << 8 | 12 << 12;
const WA: u64 = 11; const WB: u64 = 10;
struct Tab(*mut f32);
unsafe impl Sync for Tab {}
impl Tab { #[inline(always)] fn get(&self, i: usize) -> f32 { unsafe { *self.0.add(i) } } #[inline(always)] fn set(&self, i: usize, v: f32) { unsafe { *self.0.add(i) = v } } }
struct F<'a> { g: u64, pw: [usize; 11], freep: Vec<[usize; 10]>, pidx: [[usize; 4]; 4], walls: Vec<u64>, tab: Tab, strict: bool, t: &'a Tables }
#[inline(always)] fn nib(b: u64, c: usize) -> u64 { (b >> (4 * c)) & 0xF }
impl<'a> F<'a> {
    fn new(g: u64, tab: *mut f32, strict: bool, t: &'a Tables) -> Self {
        let mut pw = [1usize; 11]; for k in 1..11 { pw[k] = pw[k - 1] * g as usize; }
        let mut freep = vec![]; let mut pidx = [[99usize; 4]; 4]; let mut walls = vec![];
        for a in 0..4 { for b in 0..4 { if a == b { continue; }
            if a == 0 && b == 1 { /* placement 0 is the strict one */ }
            pidx[a][b] = 0; } }
        let mut order = vec![(0usize, 1usize)]; for a in 0..4 { for b in 0..4 { if a != b && (a, b) != (0, 1) { order.push((a, b)); } } }
        for (p, &(a, b)) in order.iter().enumerate() {
            pidx[a][b] = p; walls.push(TOP | WA << (4 * (4 + a)) | WB << (4 * (4 + b)));
            let mut f = [0usize; 10]; let mut k = 0; for c in 4..16 { if c != 4 + a && c != 4 + b { f[k] = c; k += 1; } } freep.push(f);
        }
        F { g, pw, freep, pidx, walls, tab: Tab(tab), strict, t }
    }
    /// placement of an afterstate or state, if the top row is in place and both walls are in the second row
    #[inline(always)] fn place(&self, y: u64) -> Option<usize> {
        if y & 0xFFFF != TOP { return None; }
        let (mut a, mut b) = (9, 9); for c in 0..4 { let e = nib(y, 4 + c); if e == WA { a = c; } else if e == WB { b = c; } }
        if a == 9 || b == 9 { return None; }
        let p = self.pidx[a][b]; if self.strict && p != 0 { None } else { Some(p) }
    }
    #[inline(always)] fn index(&self, y: u64, p: usize) -> usize { let f = &self.freep[p]; let mut i = if self.strict { 0 } else { p * self.pw[10] }; for k in 0..10 { i += nib(y, f[k]) as usize * self.pw[k]; } i }
    #[inline(always)] fn after(&self, y: u64, p: usize) -> f32 {
        let f = &self.freep[p]; let i = self.index(y, p); let mut v = 0.0f64; let mut ne = 0;
        for k in 0..10 { if nib(y, f[k]) == 0 { ne += 1; v += 0.9 * self.tab.get(i + self.pw[k]) as f64 + 0.1 * self.tab.get(i + 2 * self.pw[k]) as f64; } }
        (v / ne as f64) as f32
    }
    /// (win probability, direction or 4, the afterstate makes the goal tile)
    #[inline(always)] fn best(&self, b: u64) -> (f32, usize, bool) {
        let mut bv = 0.0f32; let mut bd = 4; let mut bw = false;
        for d in 0..4 {
            let y = self.t.mv(b, d).0; if y == b { continue; }
            let Some(p) = self.place(y) else { continue };
            let win = self.freep[p].iter().any(|&c| nib(y, c) >= self.g);
            let v = if win { 1.0 } else { self.after(y, p) };
            if bd == 4 || v > bv { bv = v; bd = d; bw = win; }
        }
        (bv, bd, bw)
    }
    fn rec(&self, p: usize, k: usize, b: u64, r: i64) {
        let top = 1i64 << (self.g - 1); let f = &self.freep[p];
        if k == 9 {
            let e = if r == 0 { 0 } else if r >= 2 && r <= top && r & (r - 1) == 0 { r.trailing_zeros() as u64 } else { return };
            let b = b | (e << (4 * f[9]));
            self.tab.set(self.index(b, p), self.best(b).0);
            return;
        }
        if r > (10 - k) as i64 * top { return; }
        self.rec(p, k + 1, b, r);
        for e in 1..self.g { let v = 1i64 << e; if v > r { break; } self.rec(p, k + 1, b | (e << (4 * f[k])), r - v); }
    }
    fn solve(&self) {
        let gs = self.g as usize; let np = if self.strict { 1 } else { 12 };
        let pre: Vec<(usize, u64, i64)> = (0..np).flat_map(|p| (0..gs.pow(3)).map(move |c| (p, c))).map(|(p, c)| { let mut b = self.walls[p]; let mut s = 0i64; let mut x = c;
            for k in 0..3 { let e = x % gs; x /= gs; b |= (e as u64) << (4 * self.freep[p][k]); if e > 0 { s += 1 << e; } } (p, b, s) }).collect();
        let mut s = 10i64 << (self.g - 1);
        while s >= 0 { pre.par_iter().for_each(|&(p, b, ps)| if ps <= s { self.rec(p, 3, b, s - ps) }); s -= 2; }
    }
    fn spawn(&self, y: u64, rng: &mut Rng) -> u64 {
        let e: Vec<usize> = (4..16).filter(|&c| nib(y, c) == 0).collect();
        let c = e[rng.below(e.len() as u32) as usize]; let tile = if rng.below(10) == 0 { 2u64 } else { 1 };
        y | (tile << (4 * c))
    }
    fn start(&self) -> f64 { (0..10).map(|k| 0.9 * self.tab.get(self.pw[k]) as f64 + 0.1 * self.tab.get(2 * self.pw[k]) as f64).sum::<f64>() / 10.0 }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g: u64 = a[1].parse().unwrap(); let games: u64 = a.get(2).map_or(200_000, |s| s.parse().unwrap()); let t = Tables::new();
    let n = (g as usize).pow(10);
    let mut s1 = vec![0.0f32; n]; let strict = F::new(g, s1.as_mut_ptr(), true, &t);
    let t0 = std::time::Instant::now(); strict.solve();
    println!("G = {g}: strict squeeze, {n} states, {:.0} s, win probability from an empty region {:.5}", t0.elapsed().as_secs_f64(), strict.start());
    let mut s2 = vec![0.0f32; 12 * n]; let slide = F::new(g, s2.as_mut_ptr(), false, &t);
    let t0 = std::time::Instant::now(); slide.solve();
    println!("G = {g}: sliding squeeze, {} states, {:.0} s, win probability from an empty region {:.5}", 12 * n, t0.elapsed().as_secs_f64(), slide.start());
    // play the sliding policy; compare the two tables on the states it visits that are also strict states
    const NB: usize = 6;
    let res: Vec<(u64, [(f64, f64, u64); NB], u64, u64)> = (0..games).into_par_iter().map(|gi| {
        let mut rng = Rng(0x51D3 ^ (gi * 0x9E3779B97F4A7C15)); let mut b = slide.spawn(slide.walls[0], &mut rng);
        let mut acc = [(0.0f64, 0.0f64, 0u64); NB]; let mut moves = 0u64; let mut off = 0u64;
        let won = loop {
            let (v, d, win) = slide.best(b);
            let p = slide.place(b).unwrap(); moves += 1; if p != 0 { off += 1; }
            if p == 0 { let fs: u64 = slide.freep[0].iter().map(|&c| { let e = nib(b, c); if e == 0 { 0 } else { 1u64 << e } }).sum();
                let k = ((fs * 4) >> g).min(NB as u64 - 1) as usize; acc[k].0 += v as f64; acc[k].1 += strict.best(b).0 as f64; acc[k].2 += 1; }
            if d == 4 { break 0; } if win { break 1; }
            b = slide.spawn(slide.t.mv(b, d).0, &mut rng);
        };
        (won, acc, moves, off)
    }).collect();
    let w: u64 = res.iter().map(|r| r.0).sum(); let p = w as f64 / games as f64;
    println!("sliding policy played {games} times: win rate {:.5} (se {:.5}); walls away from the first two cells on {:.1}% of the moves", p, (p * (1.0 - p) / games as f64).sqrt(),
        res.iter().map(|r| r.3).sum::<u64>() as f64 / res.iter().map(|r| r.2).sum::<u64>() as f64 * 100.0);
    println!("states on the sliding player's path with the walls in the first two cells, by sum of the free tiles (in units of 2^G / 4):");
    for k in 0..NB { let (x, y, c) = res.iter().fold((0.0, 0.0, 0u64), |s, r| (s.0 + r.1[k].0, s.1 + r.1[k].1, s.2 + r.1[k].2)); if c > 0 {
        println!("   {}{}: sliding {:.4}, strict {:.4}  ({c} states)", k, if k == NB - 1 { "+" } else { "" }, x / c as f64, y / c as f64); } }
}
