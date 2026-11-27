//! inforelax: upper bounds of the optimum by information relaxation with penalties (Brown, Smith, Sun, Operations
//! Research 2010, Lemma 2.1, Proposition 2.2, Theorem 2.3) on the small exact stage game of minifree (R rows by 4
//! columns, K anonymous blocks that slide and never merge, tiles below 2^G, win when a tile 2^G is made).
//!   inforelax ROWS G K [--seqs N] [--seed S] [--tasks zero,exact,noise,round,pol,prune,band] [--start best|MASK]
//! The whole random sequence of a game is drawn first: for step t one number u_t picks the empty cell (the k-th empty
//! cell in reading order, k = floor(u_t x number of empty cells)) and one number picks 2 (90%) or 4 (10%). A player
//! who knows the sequence maximises [win] - sum_t ( W(s_t+1) - E[W(s') | s_t, a_t] ). The mean of that maximum over
//! sequences is an upper bound of the optimum for any W (W = 1 on the win, 0 on a dead board), exact when W = V*.
//! The inner maximum is found by a depth-first search with a memo on the board (the board fixes the step, because
//! the sum of the tiles after t spawns does not depend on the moves).
use rayon::prelude::*;
const BL: u8 = 15;

struct Model { g: usize, nc: usize, n: usize, masks: Vec<u32>, midx: Vec<u32>, pw: Vec<usize>, per: usize, ln: Vec<Vec<Vec<usize>>>, lay: Vec<Vec<u32>> }
fn hv(e: usize) -> usize { if e == 0 { 0 } else { 1usize << (e - 1) } }

impl Model {
    fn new(rows: usize, g: usize, k: usize) -> Model {
        let nc = rows * 4; let n = nc - k;
        let masks: Vec<u32> = (0u32..1 << nc).filter(|m| m.count_ones() as usize == k).collect();
        let mut midx = vec![u32::MAX; 1 << nc]; for (i, &m) in masks.iter().enumerate() { midx[m as usize] = i as u32; }
        let pw: Vec<usize> = (0..=n).map(|j| g.pow(j as u32)).collect(); let per = pw[n];
        let lines = |d: usize| -> Vec<Vec<usize>> { match d {
            0 => (0..rows).map(|r| (0..4).map(|c| 4 * r + c).collect()).collect(),
            1 => (0..rows).map(|r| (0..4).rev().map(|c| 4 * r + c).collect()).collect(),
            2 => (0..4).map(|c| (0..rows).map(|r| 4 * r + c).collect()).collect(),
            _ => (0..4).map(|c| (0..rows).rev().map(|r| 4 * r + c).collect()).collect() } };
        let ln: Vec<Vec<Vec<usize>>> = (0..4).map(lines).collect();
        let hmax = n * hv(g - 1); let mut lay: Vec<Vec<u32>> = vec![Vec::new(); hmax + 3];
        for x in 0..per { let (mut y, mut h) = (x, 0); for _ in 0..n { h += hv(y % g); y /= g; } lay[h].push(x as u32); }
        Model { g, nc, n, masks, midx, pw, per, ln, lay }
    }
    /// the move rule of minifree.rs
    #[inline]
    fn mv(&self, b: &[u8; 16], d: usize) -> [u8; 16] { let mut o = [0u8; 16];
        for l in &self.ln[d] { let mut out = [0u8; 4]; let mut no = 0; let mut merged = true;
            for &c in l { let e = b[c]; if e == 0 { continue; }
                if !merged && e != BL && out[no - 1] == e { out[no - 1] = e + 1; merged = true; } else { out[no] = e; no += 1; merged = false; } }
            for (i, &c) in l.iter().enumerate() { o[c] = if i < no { out[i] } else { 0 }; } }
        o }
    /// dense index of a board (layout index x per + code of the free cells), None when a tile 2^g exists (the win)
    #[inline]
    fn code(&self, b: &[u8; 16]) -> Option<usize> { let (mut m, mut x, mut j) = (0u32, 0usize, 0usize);
        for c in 0..self.nc { if b[c] == BL { m |= 1 << c; } else { if b[c] as usize >= self.g { return None; } x += b[c] as usize * self.pw[j]; j += 1; } }
        Some(self.midx[m as usize] as usize * self.per + x) }
    #[inline]
    fn board(&self, s: usize) -> [u8; 16] { let mut b = [0u8; 16]; let (m, mut y) = (self.masks[s / self.per], s % self.per);
        for c in 0..self.nc { if m >> c & 1 == 1 { b[c] = BL; } else { b[c] = (y % self.g) as u8; y /= self.g; } } b }
    /// E[ w(s') ] over the spawn that follows the afterstate x (uniform empty cell, 2 with 0.9, 4 with 0.1)
    #[inline]
    fn qexp(&self, x: &[u8; 16], w: &[f64]) -> f64 { let (mut s, mut ne) = (0f64, 0); let mut bb = *x;
        for c in 0..self.nc { if x[c] != 0 { continue; } ne += 1;
            bb[c] = 1; s += 0.9 * w[self.code(&bb).unwrap()]; bb[c] = 2; s += 0.1 * w[self.code(&bb).unwrap()]; bb[c] = 0; }
        s / ne as f64 }
    /// one backward pass over all states, layers of the half-sum from the top: f(board, table so far) -> value
    fn backward<F: Fn(&[u8; 16], &[f64]) -> f64 + Sync>(&self, f: F) -> Vec<f64> {
        let nm = self.masks.len(); let mut v = vec![0f64; nm * self.per];
        for h in (0..self.lay.len()).rev() { let l = &self.lay[h]; if l.is_empty() { continue; }
            let r: Vec<f64> = (0..nm * l.len()).into_par_iter().map(|i| f(&self.board((i / l.len()) * self.per + l[i % l.len()] as usize), &v)).collect();
            for (i, x) in r.into_iter().enumerate() { v[(i / l.len()) * self.per + l[i % l.len()] as usize] = x; } }
        v }
    /// the exact optimum: V*(s) = max over moves of (1 on a win, else E[V*(s')]), 0 on a dead board
    fn solve(&self) -> Vec<f64> { self.backward(|b, v| { let mut best = 0f64;
        for d in 0..4 { let x = self.mv(b, d); if x == *b { continue; } let q = if self.code(&x).is_none() { 1.0 } else { self.qexp(&x, v) }; if q > best { best = q; } }
        best }) }
    /// the move of the greedy policy on w: the largest E[w(s')], a winning move first; None on a dead board
    #[inline]
    fn greedy(&self, b: &[u8; 16], w: &[f64]) -> Option<[u8; 16]> { let mut best: Option<([u8; 16], f64)> = None;
        for d in 0..4 { let x = self.mv(b, d); if x == *b { continue; } let q = if self.code(&x).is_none() { 2.0 } else { self.qexp(&x, w) };
            if best.map_or(true, |p| q > p.1) { best = Some((x, q)); } }
        best.map(|p| p.0) }
    /// exact win probability of the greedy policy on w, from every state
    fn policy_value(&self, w: &[f64]) -> Vec<f64> { self.backward(|b, v| match self.greedy(b, w) { None => 0.0, Some(x) => if self.code(&x).is_none() { 1.0 } else { self.qexp(&x, v) } }) }
    /// mean of a table over the first spawn on the empty region of layout mi
    fn start_value(&self, mi: usize, v: &[f64]) -> f64 { (0..self.n).map(|j| 0.9 * v[mi * self.per + self.pw[j]] + 0.1 * v[mi * self.per + 2 * self.pw[j]]).sum::<f64>() / self.n as f64 }
    fn dead(&self, b: &[u8; 16]) -> bool { (0..4).all(|d| self.mv(b, d) == *b) }
    fn show(&self, mi: usize) -> String { let m = self.masks[mi]; (0..self.nc / 4).map(|r| (0..4).map(|c| if m >> (4 * r + c) & 1 == 1 { 'X' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("/") }
}

fn mix(mut z: u64) -> u64 { z = z.wrapping_add(0x9E3779B97F4A7C15); z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
fn unit(z: u64) -> f64 { (z >> 11) as f64 / (1u64 << 53) as f64 }
/// a standard normal number fixed by (state, seed)
fn normal(s: usize, seed: u64) -> f64 { let a = mix(s as u64 ^ seed.wrapping_mul(0xD6E8FEB86659FD93)); let b = mix(a);
    (-2.0 * (1.0 - unit(a)).ln()).sqrt() * (2.0 * std::f64::consts::PI * unit(b)).cos() }

/// the random sequence of one game: for step t the number that picks the empty cell and the tile (false 2, true 4)
struct Seq { u: Vec<f64>, four: Vec<bool>, pri: Vec<[u8; 16]> }
/// 0: the k-th empty cell in reading order, k = floor(u x empty cells). 1: a random order of all the cells per step,
/// the tile goes to the first empty cell of that order (the same cell after two different moves when it is empty in both)
static COUPLING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
impl Seq {
    fn new(len: usize, id: u64, seed: u64) -> Seq { let mut z = mix(seed ^ id.wrapping_mul(0xA24BAED4963EE407)); let (mut u, mut four) = (Vec::new(), Vec::new());
        for _ in 0..len { z = mix(z); u.push(unit(z)); z = mix(z); four.push(unit(z) < 0.1); }
        // a uniformly random order of the 16 cells per step (Fisher-Yates), from a separate stream
        let mut y = mix(z ^ 0x5851F42D4C957F2D); let pri = (0..len).map(|_| { let mut p = [0u8; 16]; for i in 0..16 { p[i] = i as u8; }
            for i in (1..16).rev() { y = mix(y); let j = (unit(y) * (i + 1) as f64) as usize; p.swap(i, j.min(i)); } p }).collect();
        Seq { u, four, pri } }
}

/// the spawn of step t on the afterstate x: the k-th empty cell in reading order, k = floor(u_t x empty cells)
#[inline]
fn spawn(m: &Model, x: &[u8; 16], sq: &Seq, t: usize) -> [u8; 16] {
    if COUPLING.load(std::sync::atomic::Ordering::Relaxed) == 1 { let c = sq.pri[t].iter().map(|&c| c as usize).find(|&c| c < m.nc && x[c] == 0).unwrap();
        let mut b = *x; b[c] = if sq.four[t] { 2 } else { 1 }; return b; }
    let ne = (0..m.nc).filter(|&c| x[c] == 0).count(); let k = ((sq.u[t] * ne as f64) as usize).min(ne - 1);
    let c = (0..m.nc).filter(|&c| x[c] == 0).nth(k).unwrap(); let mut b = *x; b[c] = if sq.four[t] { 2 } else { 1 }; b
}

/// the inner deterministic problem of one sequence
struct Inner<'a> { m: &'a Model, w: &'a [f64], ub: Option<&'a [f64]>, band: f64, stop1: bool, stamp: Vec<u32>, memo: Vec<f64>, gen: u32, nodes: u64, cut: u64, width: Vec<u64> }
impl<'a> Inner<'a> {
    fn new(m: &'a Model, w: &'a [f64]) -> Inner<'a> { let n = m.masks.len() * m.per;
        Inner { m, w, ub: None, band: f64::INFINITY, stop1: false, stamp: vec![0; n], memo: vec![0.0; n], gen: 0, nodes: 0, cut: 0, width: vec![0; m.lay.len() + 3] } }
    /// the largest penalised objective from the state s reached after the spawn of step t
    fn go(&mut self, s: usize, t: usize, sq: &Seq) -> f64 {
        if self.stamp[s] == self.gen { return self.memo[s]; }
        self.nodes += 1; self.width[t] += 1; let m = self.m; let b = m.board(s);
        // per move: (optimistic value, known part q - W(s'), next state or MAX on a win, q)
        let mut c = [(0f64, 0f64, usize::MAX, 0f64); 4]; let (mut n, mut qmax) = (0, f64::NEG_INFINITY);
        for d in 0..4 { let x = m.mv(&b, d); if x == b { continue; }
            if m.code(&x).is_none() { c[n] = (1.0, 1.0, usize::MAX, 1.0); } else {
                let q = m.qexp(&x, self.w); let s2 = m.code(&spawn(m, &x, sq, t + 1)).unwrap(); let k = q - self.w[s2];
                c[n] = (k + self.ub.map_or(f64::INFINITY, |u| u[s2]), k, s2, q); }
            if c[n].3 > qmax { qmax = c[n].3; } n += 1; }
        c[..n].sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap().then(y.3.partial_cmp(&x.3).unwrap()));
        let mut best = f64::NEG_INFINITY;
        for i in 0..n { let (o, k, s2, q) = c[i];
            if q < qmax - self.band { continue; }
            if o <= best { self.cut += 1; continue; }
            let v = if s2 == usize::MAX { 1.0 } else { k + self.go(s2, t + 1, sq) };
            if v > best { best = v; }
            if self.stop1 && best >= 1.0 { break; } }
        let r = if n == 0 { 0.0 } else { best };
        self.stamp[s] = self.gen; self.memo[s] = r; r
    }
    /// one sequence: the first spawn on the empty region of layout mi, then the search; (value, nodes). The first
    /// spawn is penalised like the others: minus W(s_0), plus the mean of W over the first spawn.
    fn run(&mut self, mi: usize, sq: &Seq) -> (f64, u64) {
        self.gen += 1; self.nodes = 0; let b0 = self.m.board(mi * self.m.per);
        let s0 = self.m.code(&spawn(self.m, &b0, sq, 0)).unwrap(); let v = self.go(s0, 0, sq); (v - self.w[s0] + self.m.start_value(mi, self.w), self.nodes) }
}

/// one game of the greedy policy on w along the sequence: (win, moves played)
fn play(m: &Model, w: &[f64], mi: usize, sq: &Seq) -> (bool, usize) {
    let mut b = spawn(m, &m.board(mi * m.per), sq, 0); let mut t = 0;
    loop { let Some(x) = m.greedy(&b, w) else { return (false, t) }; t += 1;
        if m.code(&x).is_none() { return (true, t); } b = spawn(m, &x, sq, t); }
}

/// upper estimate of the inner value that holds for every sequence: U(s) = max over moves of
/// ( 1 on a win, else E[W(s')] + max over the spawns s' of (U(s') - W(s')) ), 0 on a dead board
fn adversary(m: &Model, w: &[f64]) -> Vec<f64> { m.backward(|b, u| { let mut best = f64::NEG_INFINITY; let mut any = false;
    for d in 0..4 { let x = m.mv(b, d); if x == *b { continue; } any = true;
        let v = if m.code(&x).is_none() { 1.0 } else { let mut bb = x; let mut mx = f64::NEG_INFINITY;
            for c in 0..m.nc { if x[c] != 0 { continue; } for e in 1..=2u8 { bb[c] = e; let s = m.code(&bb).unwrap(); mx = mx.max(u[s] - w[s]); } bb[c] = 0; }
            m.qexp(&x, w) + mx };
        if v > best { best = v; } }
    if any { best } else { 0.0 } }) }

/// a TD(0) afterstate learner in the small model (the method of tdmini.rs): an n-tuple network (2 by 3 rectangles,
/// 2 by 2 squares and rows, one table each, no symmetry sharing), or one weight per board when `tab` is set
struct Td { tuples: Vec<Vec<usize>>, w: Vec<Vec<f32>>, tab: Vec<f32>, g: usize }
impl Td {
    fn new(m: &Model, tabular: bool) -> Td { let rows = m.nc / 4; let mut tuples: Vec<Vec<usize>> = Vec::new();
        if !tabular { for r in 0..rows - 1 { for c in 0..2 { tuples.push((0..6).map(|i| 4 * (r + i / 3) + c + i % 3).collect()); } }
            for r in 0..rows - 1 { for c in 0..3 { tuples.push(vec![4 * r + c, 4 * r + c + 1, 4 * r + 4 + c, 4 * r + 5 + c]); } }
            for r in 0..rows { tuples.push((0..4).map(|c| 4 * r + c).collect()); } }
        let w = tuples.iter().map(|t| vec![0f32; (m.g + 1).pow(t.len() as u32)]).collect();
        Td { tuples, w, tab: if tabular { vec![0f32; m.masks.len() * m.per] } else { Vec::new() }, g: m.g } }
    #[inline]
    fn idx(&self, t: &[usize], x: &[u8; 16]) -> usize { t.iter().fold(0, |a, &c| a * (self.g + 1) + if x[c] == BL { self.g } else { x[c] as usize }) }
    #[inline]
    fn val(&self, m: &Model, x: &[u8; 16]) -> f32 { if !self.tab.is_empty() { return self.tab[m.code(x).unwrap()]; }
        self.tuples.iter().zip(&self.w).map(|(t, w)| w[self.idx(t, x)]).sum() }
    fn upd(&mut self, m: &Model, x: &[u8; 16], d: f32) { if !self.tab.is_empty() { self.tab[m.code(x).unwrap()] += d; return; }
        let d = d / self.tuples.len() as f32; for i in 0..self.tuples.len() { let j = self.idx(&self.tuples[i], x); self.w[i][j] += d; } }
    /// greedy self-play from layout mi, target = the best next afterstate value (1 on a win, 0 on a dead board);
    /// returns the win rate of the last tenth of the games
    fn train(&mut self, m: &Model, mi: usize, games: usize, alpha: f32, g0: f32, seed: u64) -> f64 {
        let mut z = mix(seed); let mut wins = 0usize; let tail = games - games / 10;
        let mut rs = |x: &[u8; 16]| -> [u8; 16] { let ne = (0..m.nc).filter(|&c| x[c] == 0).count(); z = mix(z); let k = (unit(z) * ne as f64) as usize;
            let c = (0..m.nc).filter(|&c| x[c] == 0).nth(k.min(ne - 1)).unwrap(); z = mix(z); let mut b = *x; b[c] = if unit(z) < 0.1 { 2 } else { 1 }; b };
        for gi in 0..games { let rate = alpha / (1.0 + gi as f32 / g0); let mut b = rs(&m.board(mi * m.per)); let mut prev: Option<[u8; 16]> = None;
            loop { let mut best: Option<([u8; 16], f32, bool)> = None;
                for d in 0..4 { let x = m.mv(&b, d); if x == b { continue; } let win = m.code(&x).is_none(); let v = if win { 2.0 } else { self.val(m, &x) };
                    if best.map_or(true, |p| v > p.1) { best = Some((x, v, win)); } }
                let target = match best { None => 0.0, Some((_, v, win)) => if win { 1.0 } else { v.clamp(0.0, 1.0) } };
                if let Some(px) = prev { let d = target - self.val(m, &px); self.upd(m, &px, rate * d); }
                match best { None => break, Some((_, _, true)) => { if gi >= tail { wins += 1; } break; }, Some((x, _, _)) => { prev = Some(x); b = rs(&x); } } } }
        wins as f64 / (games - tail).max(1) as f64 }
    /// W of a state = the best afterstate value (1 for a winning move, 0 on a dead board), clamped to [0, 1]
    fn state_values(&self, m: &Model) -> Vec<f64> { (0..m.masks.len() * m.per).into_par_iter().map(|s| { let b = m.board(s); let mut best = 0f64;
        for d in 0..4 { let x = m.mv(&b, d); if x == b { continue; } let v = if m.code(&x).is_none() { 1.0 } else { (self.val(m, &x) as f64).clamp(0.0, 1.0) }; if v > best { best = v; } }
        best }).collect() }
}

/// real 2048 on 4 by 4 (no blocks, no goal): boards met at each step by the full search of one spawn sequence,
/// from the board reached after `warm` moves of a fixed-order player (down, left, right, up: the first legal move)
fn real44(a: &[String]) {
    let (depth, warm, nseq, cap): (usize, usize, usize, usize) = (opt(a, "--depth", 14), opt(a, "--warm", 150), opt(a, "--seqs", 5), opt(a, "--cap", 4_000_000));
    let ln: Vec<Vec<Vec<usize>>> = (0..4).map(|d| -> Vec<Vec<usize>> { match d {
        0 => (0..4).map(|r| (0..4).map(|c| 4 * r + c).collect()).collect(), 1 => (0..4).map(|r| (0..4).rev().map(|c| 4 * r + c).collect()).collect(),
        2 => (0..4).map(|c| (0..4).map(|r| 4 * r + c).collect()).collect(), _ => (0..4).map(|c| (0..4).rev().map(|r| 4 * r + c).collect()).collect() } }).collect();
    let m = Model { g: 16, nc: 16, n: 16, masks: vec![], midx: vec![], pw: vec![], per: 0, ln, lay: vec![] };
    let mut sums = vec![0f64; depth + 1]; let mut cnt = vec![0usize; depth + 1]; let mut done = 0; let mut id = 0u64;
    while done < nseq { id += 1; let sq = Seq::new(warm + depth + 2, id, opt(a, "--seed", 1)); let mut b = spawn(&m, &[0u8; 16], &sq, 0); let mut alive = true;
        for t in 1..=warm { let Some(x) = [3, 0, 1, 2].iter().map(|&d| m.mv(&b, d)).find(|x| *x != b) else { alive = false; break }; b = spawn(&m, &x, &sq, t); }
        if !alive { continue; } done += 1;
        let mut cur: std::collections::HashSet<[u8; 16]> = std::collections::HashSet::new(); cur.insert(b);
        let tiles = (0..16).filter(|&c| b[c] != 0).count(); let top = 1u32 << b.iter().max().unwrap();
        let mut line = format!("   sequence {}: start with {} tiles, largest {}:", id, tiles, top);
        for t in 0..=depth { sums[t] += cur.len() as f64; cnt[t] += 1; line += &format!(" {}", cur.len()); if t == depth || cur.len() > cap || cur.is_empty() { break; }
            let mut nx = std::collections::HashSet::new();
            for b in &cur { for d in 0..4 { let x = m.mv(b, d); if x != *b { nx.insert(spawn(&m, &x, &sq, warm + t + 1)); } } }
            cur = nx; }
        println!("{}", line); }
    println!("real 4x4 game, after {} warm-up moves: mean number of boards at step t of the full search (over the sequences that got there):", warm);
    println!("   {}", (0..=depth).filter(|&t| cnt[t] > 0).map(|t| format!("t{}:{:.0}", t, sums[t] / cnt[t] as f64)).collect::<Vec<_>>().join(" "));
}

struct Stat { mean: f64, se: f64, nodes: f64, maxn: u64, vals: Vec<f64>, secs: f64 }
/// the bound of W over `seqs` sequences (the same sequences for every W: common random numbers)
fn bound(m: &Model, w: &[f64], mi: usize, seqs: usize, seed: u64, ub: Option<&[f64]>, band: f64, stop1: bool) -> Stat {
    let t0 = std::time::Instant::now(); let len = m.lay.len() + 2; let nt = rayon::current_num_threads().min(seqs).max(1);
    // one searcher per thread, thread j takes the sequences i = j mod nt
    let parts: Vec<Vec<(usize, f64, u64)>> = std::thread::scope(|sc| { let hs: Vec<_> = (0..nt).map(|j| sc.spawn(move || {
        let mut inn = Inner::new(m, w); inn.ub = ub; inn.band = band; inn.stop1 = stop1;
        (j..seqs).step_by(nt).map(|i| { let (v, n) = inn.run(mi, &Seq::new(len, i as u64, seed)); (i, v, n) }).collect::<Vec<_>>() })).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect() });
    let (mut vals, mut tot, mut maxn) = (vec![0f64; seqs], 0u64, 0u64);
    for (i, v, n) in parts.into_iter().flatten() { vals[i] = v; tot += n; maxn = maxn.max(n); }
    let mean = vals.iter().sum::<f64>() / seqs as f64; let var = vals.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (seqs as f64 - 1.0).max(1.0);
    Stat { mean, se: (var / seqs as f64).sqrt(), nodes: tot as f64 / seqs as f64, maxn, vals, secs: t0.elapsed().as_secs_f64() }
}

fn opt<T: std::str::FromStr>(a: &[String], name: &str, def: T) -> T { a.iter().position(|x| x == name).map_or(def, |i| a[i + 1].parse().ok().expect(name)) }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if opt(&a, "--coupling", "rank".to_string()) == "cell" { COUPLING.store(1, std::sync::atomic::Ordering::Relaxed); println!("coupling: a random order of the cells per step, the first empty cell of the order gets the tile"); }
    if a[1] == "real44" { real44(&a); return; }
    let (rows, g, k): (usize, usize, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap()); assert!(g > 2 && rows <= 4);
    let seqs: usize = opt(&a, "--seqs", 2000); let seed: u64 = opt(&a, "--seed", 1); let tasks: String = opt(&a, "--tasks", "zero,exact,noise,round,pol".to_string());
    let has = |t: &str| tasks.split(',').any(|x| x == t);
    let t0 = std::time::Instant::now(); let m = Model::new(rows, g, k); let nm = m.masks.len(); let vs = m.solve();
    let mi = (0..nm).fold(0, |b, i| if m.start_value(i, &vs) > m.start_value(b, &vs) { i } else { b });
    let mi: usize = a.iter().position(|x| x == "--start").map_or(mi, |i| m.midx[a[i + 1].parse::<usize>().unwrap()] as usize);
    let optimum = m.start_value(mi, &vs);
    println!("inforelax {} rows, G = {}, K = {}: {} states solved in {:.1} s, start layout {}, optimum {:.6}", rows, g, k, nm * m.per, t0.elapsed().as_secs_f64(), m.show(mi), optimum);
    // games of the optimal policy along the same sequences: length of a game, and a check of the sampler
    let len = m.lay.len() + 2; let (mut wins, mut moves, mut mwin) = (0usize, 0usize, 0usize);
    for i in 0..seqs { let (w, t) = play(&m, &vs, mi, &Seq::new(len, i as u64, seed)); wins += w as usize; moves += t; if w { mwin += t; } }
    let p = wins as f64 / seqs as f64;
    println!("optimal policy on the {} sequences: wins {:.4} +- {:.4}, {:.1} moves per game, {:.1} moves per won game, at most {} steps", seqs, p, (p * (1.0 - p) / seqs as f64).sqrt(), moves as f64 / seqs as f64, mwin as f64 / wins.max(1) as f64, len);
    let deadm: Vec<bool> = (0..nm * m.per).into_par_iter().map(|s| m.dead(&m.board(s))).collect();
    let noisy = |sig: f64, sd: u64| -> Vec<f64> { (0..nm * m.per).into_par_iter().map(|s| if deadm[s] { 0.0 } else { vs[s] + sig * normal(s, sd) }).collect() };
    let row = |name: &str, w: &[f64], st: &Stat, lower: f64| {
        println!("W = {:<28} lower {:.5}  upper {:.5} +- {:.5}  (optimum {:.5}, gap up {:+.5}, gap down {:+.5})  sd/seq {:.4}  nodes/seq {:.0} (max {})  {:.1} s",
            name, lower, st.mean, st.se, optimum, st.mean - optimum, lower - optimum, st.se * (seqs as f64).sqrt(), st.nodes, st.maxn, st.secs); let _ = w; };
    let full = |name: &str, w: &[f64]| -> Stat { let lower = m.start_value(mi, &m.policy_value(w)); let st = bound(&m, w, mi, seqs, seed, None, f64::INFINITY, false); row(name, w, &st, lower); st };
    if has("width") { let w = vec![0f64; nm * m.per]; let mut inn = Inner::new(&m, &w); let ns = seqs.min(50);
        for i in 0..ns { inn.run(mi, &Seq::new(len, i as u64, seed)); }
        let wd: Vec<f64> = inn.width.iter().map(|&x| x as f64 / ns as f64).collect(); let top = (0..wd.len()).fold(0, |b, i| if wd[i] > wd[b] { i } else { b });
        println!("boards met at step t by the full search, mean of {} sequences (largest {:.0} at step {}):", ns, wd[top], top);
        println!("   {}", (0..wd.len()).filter(|&t| wd[t] > 0.0 && (t <= 12 || t % 5 == 0)).map(|t| format!("t{}:{:.0}", t, wd[t])).collect::<Vec<_>>().join(" ")); }
    let mut ws: Vec<(String, Vec<f64>)> = Vec::new();
    if has("zero") { let w = vec![0f64; nm * m.per]; full("0 (no penalty)", &w);
        let st = bound(&m, &w, mi, seqs, seed, None, f64::INFINITY, true); println!("    the same with a stop at the first winning line: upper {:.5}, nodes/seq {:.0} (max {})  {:.1} s", st.mean, st.nodes, st.maxn, st.secs); }
    if has("exact") { let st = full("V* exactly", &vs); let (lo, hi) = st.vals.iter().fold((f64::MAX, f64::MIN), |p, &v| (p.0.min(v), p.1.max(v)));
        println!("    check: smallest and largest inner value over the sequences {:.12} {:.12}", lo, hi);
        println!("    check: largest |inner value - optimum| over the sequences = {:.3e}", st.vals.iter().map(|v| (v - optimum).abs()).fold(0f64, f64::max)); }
    let sigs: Vec<f64> = opt(&a, "--sig", "0.01,0.03,0.1".to_string()).split(',').map(|x| x.parse().unwrap()).collect();
    let bands: Vec<f64> = opt(&a, "--bands", "0,0.01,0.03,0.1,0.3".to_string()).split(',').map(|x| x.parse().unwrap()).collect();
    if has("noise") || has("prune") || has("band") { for sig in &sigs { let w = noisy(*sig, 100 + (sig * 1000.0) as u64);
        if has("noise") { full(&format!("V* + noise {}", sig), &w); } if has("prune") || has("band") { ws.push((format!("V* + noise {}", sig), w)); } } }
    // one or two exact Bellman backups of the noisy W (what a 2-ply or 4-ply search on top of W would return)
    if has("backup") { for sig in &sigs { let mut w = noisy(*sig, 100 + (sig * 1000.0) as u64);
        for k in 1..=opt(&a, "--backups", 2usize) { w = (0..nm * m.per).into_par_iter().map(|s| { let b = m.board(s); let mut best = 0f64;
                for d in 0..4 { let x = m.mv(&b, d); if x == b { continue; } let q = if m.code(&x).is_none() { 1.0 } else { m.qexp(&x, &w) }; if q > best { best = q; } } best }).collect();
            let rms = ((0..w.len()).map(|s| (w[s] - vs[s]).powi(2)).sum::<f64>() / w.len() as f64).sqrt();
            println!("{} backups of V* + noise {}: rms of W - V* over all states {:.5}", k, sig, rms); full(&format!("{} backups of V*+noise {}", k, sig), &w); } } }
    // V* of the game with the goal one tile lower (the same board with a tile 2^(G-1) counts as won there: W = 1)
    if has("subgoal") { let m2 = Model::new(rows, g - 1, k); let v2 = m2.solve();
        let w: Vec<f64> = (0..nm * m.per).into_par_iter().map(|s| { let b = m.board(s); if deadm[s] { 0.0 } else { m2.code(&b).map_or(1.0, |c| v2[c]) } }).collect();
        let rms = ((0..w.len()).map(|s| (w[s] - vs[s]).powi(2)).sum::<f64>() / w.len() as f64).sqrt();
        println!("V* of the goal 2^{} used for the goal 2^{}: {:.5} at the start, rms of W - V* over all states {:.4}", g - 1, g, m.start_value(mi, &w), rms);
        full(&format!("V* of G = {}", g - 1), &w); }
    if has("round") { for st in opt(&a, "--rsteps", "0.05,0.2".to_string()).split(',').map(|x| x.parse::<f64>().unwrap()) { let w: Vec<f64> = vs.iter().map(|v| (v / st).round() * st).collect(); full(&format!("V* rounded to {}", st), &w); } }
    if has("scale") { for c in [0.5, 0.9] { let w: Vec<f64> = vs.iter().map(|v| v * c).collect(); full(&format!("{} x V*", c), &w); }
        let w: Vec<f64> = vs.iter().map(|v| v * v).collect(); full("V* squared", &w); }
    if has("pol") { for sig in opt(&a, "--psig", "0.1,0.3".to_string()).split(',').map(|x| x.parse::<f64>().unwrap()) { let w = m.policy_value(&noisy(sig, 200)); full(&format!("value of greedy(V*+noise {})", sig), &w); } }
    if has("td") { let tg = (opt(&a, "--tdgames", 2.0f64) * 1e6) as usize; let (al, g0): (f32, f32) = (opt(&a, "--alpha", 0.5), opt(&a, "--g0", 3e5));
        let kind: String = opt(&a, "--tdkind", "nt".to_string());
        for tabular in [false, true] { if (kind == "nt" && tabular) || (kind == "tab" && !tabular) { continue; } let t1 = std::time::Instant::now(); let mut td = Td::new(&m, tabular); let init: f32 = opt(&a, "--tdinit", 0.0); for x in td.tab.iter_mut() { *x = init; } let nt = td.tuples.len() as f32; for t in td.w.iter_mut() { for x in t.iter_mut() { *x = init / nt; } }
            let wr = td.train(&m, mi, tg, al, g0, 7); let w = td.state_values(&m);
            let rms = ((0..w.len()).map(|s| (w[s] - vs[s]).powi(2)).sum::<f64>() / w.len() as f64).sqrt();
            println!("TD(0) afterstates, {}: {} games in {:.0} s, win rate of the last tenth {:.4}, {} weights, rms of W - V* over all states {:.4}", if tabular { "one weight per board" } else { "n-tuple network" }, tg, t1.elapsed().as_secs_f64(), wr,
                if tabular { td.tab.len() } else { td.w.iter().map(|x| x.len()).sum() }, rms);
            full(if tabular { "TD tabular" } else { "TD n-tuple" }, &w); if has("tdpol") { full(if tabular { "value of the TD tabular player" } else { "value of the TD n-tuple player" }, &m.policy_value(&w)); } if has("band") { ws.push((if tabular { "TD tabular" } else { "TD n-tuple" }.to_string(), w)); } } }
    if has("prune") { if has("exact") { ws.insert(0, ("V* exactly".to_string(), vs.clone())); }
        for (name, w) in &ws { let u = adversary(&m, w); let gap = m.start_value(mi, &u) - m.start_value(mi, w);
            let st = bound(&m, w, mi, seqs, seed, Some(&u), f64::INFINITY, false);
            println!("prune, W = {:<16} upper {:.5} +- {:.5}  nodes/seq {:.0} (max {})  {:.1} s | the estimate U exceeds W by {:.4} at the start", name, st.mean, st.se, st.nodes, st.maxn, st.secs, gap); } }
    if has("band") { for (name, w) in &ws { for &band in &bands { let st = bound(&m, w, mi, seqs, seed, None, band, false);
        println!("band {:<5} W = {:<16} value {:.5} +- {:.5} (optimum {:.5})  nodes/seq {:.0} (max {})  {:.1} s", band, name, st.mean, st.se, optimum, st.nodes, st.maxn, st.secs); } } }
}
