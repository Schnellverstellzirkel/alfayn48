//! tdmini: TD(0) afterstate learning with an n-tuple network on the miniature "stage game" of minifree (`minifree 3 7 4`).
//! Board 3 rows by 4 columns, 4 anonymous blocks that slide and never merge, tiles 2..64, win = a move makes a 128.
//! A board is a u64 with 3 bits per cell (cell (r, c) at bits 3 * (4 r + c)): 0 empty, 1..6 tiles, 7 block.
//!   tdmini selftest
//!   tdmini train --start row|best|random|mix --games N [--alpha A --g0 G | --tc BETA] [--init V] [--eps E] [--seed S]
//!          [--evals 1,3,10,30] [--evalgames N] [--big] [--ply2 N]
//! See the `main` function for the meaning of the options.
use std::time::Instant;

const BLK: u64 = 7;

struct Tab { left: Vec<u16>, right: Vec<u16>, up: Vec<u64>, down: Vec<u64>, rev: Vec<u16>, msk: Vec<u16>, sc: [Vec<u16>; 4] }
const WIN16: u16 = 1 << 15;
const WIN64: u64 = 1 << 40;

/// slide a line toward index 0, one merge per tile, blocks never merge; true when a 128 is made
fn slide(line: &[u8]) -> (Vec<u8>, bool, u16) {
    let mut out = vec![0u8; line.len()]; let (mut no, mut merged, mut win, mut sc) = (0, true, false, 0u16);
    for &e in line { if e == 0 { continue; }
        if !merged && e != 7 && out[no - 1] == e { out[no - 1] = e + 1; merged = true; sc += 2 << e; if e == 6 { win = true; } }
        else { out[no] = e; no += 1; merged = false; } }
    (out, win, sc)
}

impl Tab {
    fn new() -> Tab {
        let mut t = Tab { left: vec![0; 4096], right: vec![0; 4096], up: vec![0; 512], down: vec![0; 512], rev: vec![0; 4096], msk: vec![0; 4096], sc: [vec![0; 4096], vec![0; 4096], vec![0; 512], vec![0; 512]] };
        for x in 0..4096usize {
            let l: Vec<u8> = (0..4).map(|c| (x >> (3 * c) & 7) as u8).collect();
            let (o, w, sc) = slide(&l); t.sc[0][x] = sc; t.left[x] = (0..4).map(|c| (o[c] as u16 & 7) << (3 * c)).sum::<u16>() | if w { WIN16 } else { 0 };
            let r: Vec<u8> = l.iter().rev().cloned().collect();
            let (o, w, sc) = slide(&r); t.sc[1][x] = sc; t.right[x] = (0..4).map(|c| (o[3 - c] as u16 & 7) << (3 * c)).sum::<u16>() | if w { WIN16 } else { 0 };
            t.rev[x] = (0..4).map(|c| (l[3 - c] as u16) << (3 * c)).sum();
            t.msk[x] = (0..4).map(|c| ((l[c] == 7) as u16) << c).sum();
        }
        for x in 0..512usize {
            let l: Vec<u8> = (0..3).map(|r| (x >> (3 * r) & 7) as u8).collect();
            let (o, w, sc) = slide(&l); t.sc[2][x] = sc; t.up[x] = (0..3).map(|r| (o[r] as u64 & 7) << (12 * r)).sum::<u64>() | if w { WIN64 } else { 0 };
            let d: Vec<u8> = l.iter().rev().cloned().collect();
            let (o, w, sc) = slide(&d); t.sc[3][x] = sc; t.down[x] = (0..3).map(|r| (o[2 - r] as u64 & 7) << (12 * r)).sum::<u64>() | if w { WIN64 } else { 0 };
        }
        t
    }
    /// move d (0 left, 1 right, 2 up, 3 down): the new board and whether a 128 was made
    #[inline]
    fn mv(&self, b: u64, d: usize) -> (u64, bool) {
        if d < 2 { let t = if d == 0 { &self.left } else { &self.right };
            let (a, bb, c) = (t[(b & 0xFFF) as usize], t[(b >> 12 & 0xFFF) as usize], t[(b >> 24 & 0xFFF) as usize]);
            ((a & 0xFFF) as u64 | ((bb & 0xFFF) as u64) << 12 | ((c & 0xFFF) as u64) << 24, (a | bb | c) & WIN16 != 0)
        } else { let t = if d == 2 { &self.up } else { &self.down }; let mut o = 0u64;
            for c in 0..4 { let s = b >> (3 * c); o |= t[((s & 7) | (s >> 12 & 7) << 3 | (s >> 24 & 7) << 6) as usize] << (3 * c); }
            (o & 0xF_FFFF_FFFF, o >> 40 != 0)
        }
    }
    /// score of move d: the sum of the values of the tiles made by its merges (128 for the merge that wins)
    #[inline]
    fn rew(&self, b: u64, d: usize) -> f32 {
        let t = &self.sc[d];
        (if d < 2 { t[(b & 0xFFF) as usize] + t[(b >> 12 & 0xFFF) as usize] + t[(b >> 24 & 0xFFF) as usize] }
        else { (0..4).map(|c| { let s = b >> (3 * c); t[((s & 7) | (s >> 12 & 7) << 3 | (s >> 24 & 7) << 6) as usize] }).sum() }) as f32
    }
    #[inline]
    fn mask(&self, b: u64) -> usize { (self.msk[(b & 0xFFF) as usize] | self.msk[(b >> 12 & 0xFFF) as usize] << 4 | self.msk[(b >> 24 & 0xFFF) as usize] << 8) as usize }
}

fn cell(b: u64, i: usize) -> u64 { b >> (3 * i) & 7 }
fn from_mask(m: usize) -> u64 { (0..12).map(|i| if m >> i & 1 == 1 { BLK << (3 * i) } else { 0 }).sum() }
fn show(m: usize) -> String { (0..3).map(|r| (0..4).map(|c| if m >> (4 * r + c) & 1 == 1 { 'X' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("/") }

struct Rng(u64);
impl Rng {
    #[inline]
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0.wrapping_mul(0x2545F4914F6CDD1D) }
    #[inline]
    fn below(&mut self, n: u64) -> u64 { ((self.next() >> 32) * n) >> 32 }
    #[inline]
    fn unit(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
}

/// put a 2 (90%) or a 4 (10%) on a uniformly random empty cell
#[inline]
fn spawn(b: u64, rng: &mut Rng) -> u64 {
    let mut e = [0usize; 12]; let mut n = 0;
    for i in 0..12 { if cell(b, i) == 0 { e[n] = i; n += 1; } }
    let i = e[rng.below(n as u64) as usize];
    b | (if rng.below(10) == 0 { 2 } else { 1 }) << (3 * i)
}

const TS: usize = 1 << 18; // entries of one table: 8 symbols on 6 cells
const MAXL: usize = 32;

/// a 6-cell pattern: for each row (after the symmetry), the bits taken (shift, mask) and where they go in the index
#[derive(Clone, Copy)]
struct Pat { s: [u32; 3], m: [u64; 3], o: [u32; 3] }

/// n-tuple network: the value of an afterstate is the sum of one weight per pattern and per symmetry of the board
struct Net { pats: Vec<Pat>, nl: usize, w: Vec<f32>, e: Vec<f32>, a: Vec<f32>, tc: bool }

impl Net {
    fn new(big: bool, init: f32, tc: bool) -> Net {
        let mut pats = vec![
            Pat { s: [0, 0, 0], m: [0x1FF, 0x1FF, 0], o: [0, 9, 0] },  // 2 by 3 rectangle (4 placements by symmetry)
            Pat { s: [0, 0, 0], m: [63, 63, 63], o: [0, 6, 12] },     // 3 by 2 rectangle on the side columns
            Pat { s: [3, 3, 3], m: [63, 63, 63], o: [0, 6, 12] } ];   // 3 by 2 rectangle on the middle columns
        if big { pats.extend([
            Pat { s: [0, 0, 0], m: [0xFFF, 63, 0], o: [0, 12, 0] },   // outer row + 2 cells under its end
            Pat { s: [0, 0, 0], m: [63, 0xFFF, 0], o: [0, 6, 0] },    // middle row + 2 cells above its end
            Pat { s: [0, 3, 0], m: [0xFFF, 63, 0], o: [0, 12, 0] },   // outer row + 2 cells under its middle
            Pat { s: [3, 0, 0], m: [63, 0xFFF, 0], o: [0, 6, 0] } ]); } // middle row + 2 cells above its middle
        let nl = 4 * pats.len(); let n = pats.len() * TS;
        Net { nl, w: vec![init / nl as f32; n], e: if tc { vec![0.0; n] } else { Vec::new() }, a: if tc { vec![0.0; n] } else { Vec::new() }, tc, pats }
    }
    /// the weight indices of a board: every pattern on the 4 symmetric images of the board
    #[inline]
    fn idx(&self, t: &Tab, b: u64, out: &mut [u32; MAXL]) {
        let r = [b & 0xFFF, b >> 12 & 0xFFF, b >> 24 & 0xFFF];
        let v = [t.rev[r[0] as usize] as u64, t.rev[r[1] as usize] as u64, t.rev[r[2] as usize] as u64];
        let rs = [[r[0], r[1], r[2]], [r[2], r[1], r[0]], [v[0], v[1], v[2]], [v[2], v[1], v[0]]];
        let mut i = 0;
        for (p, pt) in self.pats.iter().enumerate() { for x in &rs {
            let j = (x[0] >> pt.s[0] & pt.m[0]) << pt.o[0] | (x[1] >> pt.s[1] & pt.m[1]) << pt.o[1] | (x[2] >> pt.s[2] & pt.m[2]) << pt.o[2];
            out[i] = (p * TS) as u32 + j as u32; i += 1; } }
    }
    #[inline]
    fn sum(&self, ix: &[u32; MAXL]) -> f32 { let mut v = 0f32; for &i in &ix[..self.nl] { v += unsafe { *self.w.get_unchecked(i as usize) }; } v }
    #[inline]
    fn value(&self, t: &Tab, b: u64) -> f32 { let mut ix = [0u32; MAXL]; self.idx(t, b, &mut ix); self.sum(&ix) }
    /// move the value at `ix` toward its target by `rate * delta` (plain), or with one adaptive rate per weight (TC)
    #[inline]
    fn update(&mut self, ix: &[u32; MAXL], delta: f32, rate: f32) {
        let d = rate * delta / self.nl as f32;
        if !self.tc { for &i in &ix[..self.nl] { self.w[i as usize] += d; } return; }
        for &i in &ix[..self.nl] { let i = i as usize; let (e, a) = (self.e[i], self.a[i]);
            self.w[i] += if a == 0.0 { d } else { d * e.abs() / a }; self.e[i] = e + delta; self.a[i] = a + delta.abs(); }
    }
}

/// the training objective. Win: the value is the probability of making the 128 (1 on the win, 0 on a dead board).
/// Score: the value is the expected score to come, every merge pays the value of the tile it makes, the winning
/// merge pays 128 plus `bonus`, and the game still ends on the win or on a dead board.
#[derive(Clone, Copy)]
struct Obj { score: bool, bonus: f32 }

/// what the player compares to choose move d of board b (afterstate a, win flag w)
#[inline]
fn mval(t: &Tab, net: &Net, o: Obj, b: u64, d: usize, a: u64, w: bool) -> f32 {
    if !o.score { if w { 2.0 } else { net.value(t, a) } } else { t.rew(b, d) + if w { o.bonus } else { net.value(t, a) } }
}

/// one training game from the block layout `start`: off-policy TD(0) on afterstates, the target is the value of the
/// greedy afterstate after the spawn (1 for a winning move, 0 for a dead board). With probability `eps` the move
/// played is a random legal move that displaces a block (when one exists). Returns true on a win.
fn train_game(t: &Tab, net: &mut Net, o: Obj, start: u64, rng: &mut Rng, rate: f32, eps: f64, full: bool) -> bool {
    let mut b = spawn(start, rng);
    let mut prev = [0u32; MAXL]; let mut has_prev = false;
    loop {
        let mut c = [(0u64, false, 0f32); 4]; let (mut n, mut best) = (0, 0);
        for d in 0..4 { let (a, w) = t.mv(b, d); if a == b { continue; }
            c[n] = (a, w, mval(t, net, o, b, d, a, w)); if c[n].2 > c[best].2 { best = n; } n += 1; }
        let target = if n == 0 { 0.0 } else if o.score { c[best].2.max(0.0) } else { c[best].2.clamp(0.0, 1.0) };
        if has_prev { let d = target - net.sum(&prev); net.update(&prev, d, rate); }
        if n == 0 { return false; }
        if c[best].1 { return true; }
        let mut pick = best;
        if eps > 0.0 && rng.unit() < eps { let m0 = t.mask(b); let mut k = [0usize; 4]; let mut nk = 0;
            for i in 0..n { if !c[i].1 && t.mask(c[i].0) != m0 { k[nk] = i; nk += 1; } }
            if nk > 0 { pick = k[rng.below(nk as u64) as usize]; } }
        net.idx(t, c[pick].0, &mut prev);
        if full { // full-width target: the expectation over every spawn of the best next value, applied at once
            let a = c[pick].0; let (mut s, mut ne) = (0f32, 0);
            for i in 0..12 { if cell(a, i) != 0 { continue; } ne += 1; s += 0.9 * best1(t, net, o, a | 1 << (3 * i)) + 0.1 * best1(t, net, o, a | 2 << (3 * i)); }
            let d = s / ne as f32 - net.sum(&prev); net.update(&prev, d, rate);
        } else { has_prev = true; }
        b = spawn(c[pick].0, rng);
    }
}

/// the best 1-ply value of a board that just received a tile: 1 for a winning move, 0 for a dead board
#[inline]
fn best1(t: &Tab, net: &Net, o: Obj, b: u64) -> f32 {
    let mut best = 0f32;
    for d in 0..4 { let (a, w) = t.mv(b, d); if a == b { continue; }
        if o.score { best = best.max(mval(t, net, o, b, d, a, w)); } else { if w { return 1.0; } best = best.max(net.value(t, a).min(1.0)); } }
    best
}

/// one greedy game without learning; counts the block layout of every board met. ply2: the value of a move is the
/// expectation over the spawns of the best next afterstate value. Returns flags: 1 = win, 2 = the blocks were in an
/// edge row of four on some board of the game, 4 = they were in an edge row of four on the last board of the game,
/// 8 and 16 = the same two tests for "at least three blocks in one edge row".
fn eval_game(t: &Tab, net: &Net, o: Obj, start: u64, rng: &mut Rng, cnt: &mut [u64], ply2: bool) -> u8 {
    let mut b = spawn(start, rng); let mut ever = 0u8;
    loop {
        let m = t.mask(b); cnt[m] += 1; let row = (m == ROW || m == ROW << 8) as u8;
        let three = ((m & 15).count_ones() >= 3 || (m >> 8).count_ones() >= 3) as u8; ever |= row << 1 | three << 3; let fl = ever | row << 2 | three << 4;
        let (mut bv, mut ba, mut bw, mut any) = (0f32, 0u64, false, false);
        for d in 0..4 { let (a, w) = t.mv(b, d); if a == b { continue; }
            let v = if w || !ply2 { mval(t, net, o, b, d, a, w) } else { let (mut s, mut ne) = (0f32, 0);
                for i in 0..12 { if cell(a, i) != 0 { continue; } ne += 1;
                    s += 0.9 * best1(t, net, o, a | 1 << (3 * i)) + 0.1 * best1(t, net, o, a | 2 << (3 * i)); }
                s / ne as f32 + if o.score { t.rew(b, d) } else { 0.0 } };
            if !any || v > bv { bv = v; ba = a; bw = w; any = true; } }
        if !any { return fl; }
        if bw { return fl | 1; }
        b = spawn(ba, rng);
    }
}

const ROW: usize = 0b1111;          // XXXX/..../....
const BEST: usize = 0b1_0001_0011;  // XX../X.../X...

/// greedy games from a start set (0: the row of four, 1: the best layout, 2: a uniformly random layout)
fn evaluate(t: &Tab, net: &Net, o: Obj, lay: &[usize], set: usize, games: usize, ply2: bool) -> (f64, Vec<u64>, [usize; 32]) {
    let mut rng = Rng(0xA5A5_0000_1234_5677 + 7919 * set as u64); let mut cnt = vec![0u64; 4096]; let mut fl = [0usize; 32];
    for _ in 0..games { let m = match set { 0 => ROW, 1 => BEST, _ => lay[rng.below(lay.len() as u64) as usize] };
        fl[eval_game(t, net, o, from_mask(m), &mut rng, &mut cnt, ply2) as usize] += 1; }
    ((0..32).filter(|i| i & 1 == 1).map(|i| fl[i]).sum::<usize>() as f64 / games as f64, cnt, fl)
}

/// how many games reach an edge row of four (or at least three blocks in one edge row), how many end there, and
/// the score of each group
fn rowback(name: &str, fl: &[usize; 32]) {
    let g: usize = fl.iter().sum(); let sel = |f: &dyn Fn(usize) -> bool| -> (usize, usize) { (0..32).filter(|&i| f(i)).fold((0, 0), |a, i| (a.0 + fl[i], a.1 + if i & 1 == 1 { fl[i] } else { 0 })) };
    let pc = |x: (usize, usize)| if x.0 == 0 { "-".to_string() } else { format!("{:.4}", x.1 as f64 / x.0 as f64) };
    for (what, e, l) in [("an edge row of four", 2usize, 4usize), ("three or four blocks in one edge row", 8, 16)] {
        let (ev, en, no) = (sel(&|i| i & e != 0), sel(&|i| i & l != 0), sel(&|i| i & e == 0));
        println!("from {}, {}: {:.2}% of the games reach it (they win {}), {:.2}% end in it (they win {}), the games that never reach it win {}",
            name, what, 100.0 * ev.0 as f64 / g as f64, pc(ev), 100.0 * en.0 as f64 / g as f64, pc(en), pc(no)); }
}

/// the smallest of the 4 symmetric images of a block layout (the name of its symmetry class)
fn canon(m: usize) -> usize {
    let h = |m: usize| (0..12).map(|i| (m >> i & 1) << (4 * (i / 4) + 3 - i % 4)).sum::<usize>();
    let v = |m: usize| (0..12).map(|i| (m >> i & 1) << (4 * (2 - i / 4) + i % 4)).sum::<usize>();
    m.min(h(m)).min(v(m)).min(h(v(m)))
}

/// share of the boards by block layout: the 5 most used layouts as met, then the 5 most used classes under symmetry
fn usage(name: &str, cnt: &[u64], games: usize) {
    let tot: u64 = cnt.iter().sum(); let mut cls = vec![0u64; 4096]; for (m, &n) in cnt.iter().enumerate() { cls[canon(m)] += n; }
    for (what, k) in [("layouts", cnt), ("classes", &cls[..])] {
        let mut c: Vec<(u64, usize)> = k.iter().cloned().zip(0..).filter(|x| x.0 > 0).collect(); c.sort_by(|x, y| y.0.cmp(&x.0));
        let s: Vec<String> = c.iter().take(5).map(|(n, m)| format!("{:.1}% {}", 100.0 * *n as f64 / tot as f64, show(*m))).collect();
        println!("{} used from {}: {}  ({} met, {:.1} boards per game)", what, name, s.join(", "), c.len(), tot as f64 / games as f64); }
}

/// the move rule of minifree.rs on a cell array, used to check the tables
fn ref_mv(b: &[u8; 12], d: usize) -> ([u8; 12], bool) {
    let lines: Vec<Vec<usize>> = match d {
        0 => (0..3).map(|r| (0..4).map(|c| 4 * r + c).collect()).collect(),
        1 => (0..3).map(|r| (0..4).rev().map(|c| 4 * r + c).collect()).collect(),
        2 => (0..4).map(|c| (0..3).map(|r| 4 * r + c).collect()).collect(),
        _ => (0..4).map(|c| (0..3).rev().map(|r| 4 * r + c).collect()).collect() };
    let mut o = [0u8; 12]; let mut win = false;
    for l in &lines { let mut out = [0u8; 4]; let mut no = 0; let mut merged = true;
        for &c in l { let e = b[c]; if e == 0 { continue; }
            if !merged && e != 7 && out[no - 1] == e { out[no - 1] = e + 1; merged = true; if e == 6 { win = true; } } else { out[no] = e; no += 1; merged = false; } }
        for (i, &c) in l.iter().enumerate() { o[c] = if i < no { out[i] } else { 0 }; } }
    (o, win)
}

fn selftest(t: &Tab) {
    let mut rng = Rng(0x1234_5678_9ABC_DEF1); let mut n = 0u64;
    for _ in 0..2_000_000 {
        let mut c = [0u8; 12]; for x in c.iter_mut() { *x = rng.below(8) as u8; }
        let b: u64 = (0..12).map(|i| (c[i] as u64) << (3 * i)).sum();
        for d in 0..4 { let (o, w) = ref_mv(&c, d); let (o2, w2) = t.mv(b, d); assert_eq!(w, w2, "win flag {:?} {}", c, d);
            if !w { let ob: u64 = (0..12).map(|i| (o[i] as u64) << (3 * i)).sum(); assert_eq!(ob, o2, "board {:?} {}", c, d); n += 1; } }
        assert_eq!(t.mask(b), (0..12).map(|i| ((c[i] == 7) as usize) << i).sum::<usize>());
    }
    println!("selftest: {} moves agree with the reference move rule", n);
}

fn opt<T: std::str::FromStr>(a: &[String], name: &str, def: T) -> T { a.iter().position(|x| x == name).map_or(def, |i| a[i + 1].parse().ok().expect(name)) }

/// train: --start row|best|random|mix (the block layout of the training games; mix = half random, half the row)
///   --games M (millions)   --evals a,b,c (score after that many million games)   --evalgames N (per start set)
///   --alpha A --g0 G: rate A / (1 + games / G) on the value (default 0.5, 300000)   --tc BETA: temporal coherence
///   --init V: value of every afterstate before learning (default 0)   --eps E: exploration on block-displacing moves
///   --big: 7 patterns instead of 3   --ply2 N: at the end, N games per start set with 2-ply play   --seed S
///   --save FILE: write the weights at the end   --load FILE: start from saved weights (--games 0: only score them)
///   --start mix75: 75% random layouts, 25% the row   --scale X: loaded weights multiplied by X
///   --fill V [--fillfrom U]: loaded entries never updated (still at U, default 0) set to the value V
///   --score [--bonus B]: train on the expected score (the win pays 128 + B) in place of the win probability
///   --full: full-width targets (expectation over every spawn of the best next value)
///   --evals2 a,b,c --evalgames2 N: extra score points with fewer games
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = Tab::new();
    if a.get(1).map(|s| s.as_str()) == Some("selftest") { selftest(&t); return; }
    let start: String = opt(&a, "--start", "row".to_string()); let total = (opt(&a, "--games", 1.0f64) * 1e6) as usize;
    let evals: Vec<usize> = opt(&a, "--evals", "1,3,10,30".to_string()).split(',').map(|x| (x.parse::<f64>().unwrap() * 1e6) as usize).filter(|&x| x <= total).collect();
    let eg: usize = opt(&a, "--evalgames", 100_000); let (alpha, g0): (f32, f32) = (opt(&a, "--alpha", 0.5), opt(&a, "--g0", 3e5));
    let beta: f32 = opt(&a, "--tc", 0.0); let tc = beta > 0.0; let init: f32 = opt(&a, "--init", 0.0); let eps: f64 = opt(&a, "--eps", 0.0);
    let big = a.iter().any(|x| x == "--big"); let ply2: usize = opt(&a, "--ply2", 0);
    let obj = Obj { score: a.iter().any(|x| x == "--score"), bonus: opt(&a, "--bonus", 0.0) };
    if obj.score { println!("score objective: a merge pays the tile it makes, the win pays 128 + {}, players are still scored by their win rate", obj.bonus); }
    let lay: Vec<usize> = (0..4096usize).filter(|m| m.count_ones() == 4).collect();
    let mut net = Net::new(big, init, tc); let mut rng = Rng(opt(&a, "--seed", 0x9E37_79B9_7F4A_7C15u64));
    println!("tdmini train: start {} | {} games | {} | init {} | eps {} | {} patterns, {} weights", start, total,
        if tc { format!("TC beta {}", beta) } else { format!("rate {} / (1 + games / {})", alpha, g0) }, init, eps, net.pats.len(), net.w.len());
    let load: String = opt(&a, "--load", String::new()); let save: String = opt(&a, "--save", String::new());
    if !load.is_empty() { let by = std::fs::read(&load).expect("--load"); assert_eq!(by.len(), 4 * net.w.len(), "the file is not a network of this size");
        for (w, c) in net.w.iter_mut().zip(by.chunks_exact(4)) { *w = f32::from_le_bytes([c[0], c[1], c[2], c[3]]); } println!("loaded {}", load); }
    let scale: f32 = opt(&a, "--scale", 1.0); if scale != 1.0 { for w in net.w.iter_mut() { *w *= scale; } println!("weights multiplied by {}", scale); }
    // --fill V --fillfrom U: the entries that still hold their first value U / lookups (never updated) get V / lookups
    let (fill, from): (f32, f32) = (opt(&a, "--fill", -1.0), opt(&a, "--fillfrom", 0.0));
    if fill >= 0.0 { let (old, new) = (from / net.nl as f32, fill / net.nl as f32); let mut k = 0usize;
        for w in net.w.iter_mut() { if *w == old { *w = new; k += 1; } }
        println!("{} of {} entries never updated ({:.1}%), set to value {}", k, net.w.len(), 100.0 * k as f64 / net.w.len() as f64, fill); }
    let full = a.iter().any(|x| x == "--full");
    let evals2: Vec<usize> = opt(&a, "--evals2", String::new()).split(',').filter(|x| !x.is_empty()).map(|x| (x.parse::<f64>().unwrap() * 1e6) as usize).collect();
    let eg2: usize = opt(&a, "--evalgames2", 20_000);
    // score from the three start sets; at the end also the layouts used, the returns to the row and the 2-ply score
    let report = |net: &Net, g: usize, wins: f64, speed: f64, train_s: f64, fin: bool, eg: usize| {
        let r: Vec<(f64, Vec<u64>, [usize; 32])> = (0..3).map(|s| evaluate(&t, net, obj, &lay, s, eg, false)).collect();
        println!("games {:>9}  S1 row {:.4}  S2 best {:.4}  S3 random {:.4}  | training wins {:.4}  {:.0} games/s  {:.0} s of training", g, r[0].0, r[1].0, r[2].0, wins, speed, train_s);
        if !fin { return; }
        for (i, name) in ["S1 row", "S2 best", "S3 random"].iter().enumerate() { usage(name, &r[i].1, eg); }
        rowback("S2 best", &r[1].2); rowback("S3 random", &r[2].2);
        if ply2 > 0 { let q: Vec<f64> = (0..3).map(|s| evaluate(&t, net, obj, &lay, s, ply2, true).0).collect();
            println!("2-ply play, {} games per set:  S1 row {:.4}  S2 best {:.4}  S3 random {:.4}", ply2, q[0], q[1], q[2]); } };
    if total == 0 || !load.is_empty() { report(&net, 0, 0.0, 0.0, 0.0, total == 0, eg); }
    let (mut wins, mut last, mut train_s) = (0usize, 0usize, 0f64); let mut t0 = Instant::now();
    for g in 0..total {
        let m = match start.as_str() { "row" => ROW, "best" => BEST, "random" => lay[rng.below(495) as usize],
            "mix" => if g & 1 == 0 { ROW } else { lay[rng.below(495) as usize] },
            "mix75" => if g & 3 == 0 { ROW } else { lay[rng.below(495) as usize] }, _ => panic!("--start row|best|random|mix|mix75") };
        let rate = if tc { beta } else { alpha / (1.0 + g as f32 / g0) };
        wins += train_game(&t, &mut net, obj, from_mask(m), &mut rng, rate, eps, full) as usize;
        let main = evals.contains(&(g + 1)) || g + 1 == total;
        if main || evals2.contains(&(g + 1)) {
            let dt = t0.elapsed().as_secs_f64(); train_s += dt;
            report(&net, g + 1, wins as f64 / (g + 1 - last) as f64, (g + 1 - last) as f64 / dt, train_s, g + 1 == total, if main { eg } else { eg2 });
            wins = 0; last = g + 1; t0 = Instant::now();
        }
    }
    if !save.is_empty() { let by: Vec<u8> = net.w.iter().flat_map(|w| w.to_le_bytes()).collect(); std::fs::write(&save, by).expect("--save"); println!("saved {}", save); }
}
