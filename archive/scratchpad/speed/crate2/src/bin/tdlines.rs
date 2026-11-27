//! tdlines OUT GAMES SEED [--squares | --shapes lines,squares,L,T,S] [--big L5@3,P5@3] [--layout FILE] [--eval GAMES [--ahead K]] [--stages E,E,..] [--sums S,S,..] [--tight E:S1,S2,..] [--evalpool FILE] [--fit LABELS[,LABELS..]] [--lines TRACE] [--obj reach] [--beta B] [--ahead2 | --tiles N | --play K [--target search]] [--restart P] [--pool FILE] [--pstages W,W,W,W,W] [--freeze S] [--only S] [--raw] [--load FILE] [--report N]
//! Learn the line table of the rule player (rails --v 31 --ltab OUT) by temporal differences (networks agent, 2026-11-18).
//!
//! The value of a board after a move is a sum of table reads: the 4 rows and the 4 columns in ONE table of 65,536 numbers
//! (index = the four exponents of the line, low nibble first, as rails reads them), and with --squares the nine 2x2 squares
//! in a second table (index = top left, top right, bottom left, bottom right, low nibble first). A line and its reverse
//! share one entry, a square and its 8 images share one entry, so the value is the same on the 8 images of a board.
//! The value means: points still to come from this board with the play of the table itself (a dead board has none).
//!
//! Learning: games of greedy self-play (the move with the largest reward + value of the board after it), and after every
//! move the value of the board after the previous move is pulled toward reward + value of the board after this move
//! (afterstate TD(0), Szubert and Jaskowski 2014). The step of every entry is adapted by temporal coherence
//! (Jaskowski 2017): rate = |sum of its errors| / sum of |its errors|, times --beta (default 1), divided by the number of reads.
//! Threads share the tables without locks (lost updates are rare and harmless).
//! --ahead2: the training games are played two moves deep (the new tile averaged, tile 2 only) instead of one; the
//! learning rule is the same. Slower by the number of new tiles.
//! --stages E,E,..: one pair of tables per stage of the game, by the largest tile of the board that is valued
//! (--stages 11,12,13: under 2048, 2048, 4096, 8192 and above).
//!
//! --obj reach (with --stages): the value of a board is its chance of entering the next stage (making the next listed tile)
//! before the game dies: no points; the move that enters the next stage is worth 1, a dead board 0. Boards are compared by
//! stage + value, and OUT holds that (stage / 8 added to each of the 8 line entries of the stage's table).
//!
//! OUT: f32 little endian. Per stage: 65,536 numbers for the lines, then 65,536 for the squares with --squares.
//! rails compares boards by their table value alone (it adds no reward along its look-ahead), so OUT holds, unless --raw,
//! the value plus the points already earned on the board: every tile 2^e stands for (e - 1) 2^e points of past merges,
//! and half of that is added to its row entry and half to its column entry. Then the difference of two boards in OUT is
//! the difference of reward + value, which is what the learning used.
use g2048::board::*;
use rayon::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

struct Shared(*mut f32);
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}
impl Shared { #[inline(always)] fn at(&self, i: usize) -> &mut f32 { unsafe { &mut *self.0.add(i) } } }

const N: usize = 65536;
/// a shape: its placements on the board (cells in index order, cell = 4 * row + column), and for every table index the
/// smallest index among its images under the symmetries that map the shape to itself (those entries are one number)
struct Shape { name: String, places: Vec<[usize; 4]>, can: Vec<u32>, off: usize }
/// the base cells (row, column) of a shape, in index order (low nibble first)
fn base(name: &str) -> [(i32, i32); 4] { match name {
    "lines" => [(0, 0), (0, 1), (0, 2), (0, 3)],     // a row from column 0; the columns come out as rows of the transposed board
    "squares" => [(0, 0), (0, 1), (1, 0), (1, 1)],   // top left, top right, bottom left, bottom right
    "L" => [(0, 0), (1, 0), (2, 0), (2, 1)],         // three cells down and one beside the last
    "T" => [(0, 0), (0, 1), (0, 2), (1, 1)],         // three cells in a row and one under the middle
    "S" => [(0, 1), (0, 2), (1, 0), (1, 1)],         // two cells, and two cells one step lower and one to the left
    _ => panic!("--shapes: lines, squares, L, T, S") } }
/// every placement of the shape on the 4 by 4 board under the 8 symmetries and the shifts, one per set of cells (the first
/// found, symmetries in the order below, then rows, then columns), and the permutations of the index that the shape's own
/// symmetries give (a second placement on the same cells in another order)
fn shape(name: &str, off: usize) -> Shape { let b = base(name); let mut places: Vec<[usize; 4]> = Vec::new(); let mut perms: Vec<[usize; 4]> = Vec::new();
    for k in 0..8 { let im: Vec<(i32, i32)> = b.iter().map(|&(r, c)| { let (r, c) = if k & 4 != 0 { (c, r) } else { (r, c) }; (if k & 2 != 0 { -r } else { r }, if k & 1 != 0 { -c } else { c }) }).collect();
        let (r0, c0) = (im.iter().map(|x| x.0).min().unwrap(), im.iter().map(|x| x.1).min().unwrap()); let im: Vec<(i32, i32)> = im.iter().map(|x| (x.0 - r0, x.1 - c0)).collect();
        let (h, w) = (im.iter().map(|x| x.0).max().unwrap() + 1, im.iter().map(|x| x.1).max().unwrap() + 1);
        for dr in 0..=(4 - h) { for dc in 0..=(4 - w) { let cells: Vec<usize> = im.iter().map(|x| (4 * (x.0 + dr) + x.1 + dc) as usize).collect(); let p = [cells[0], cells[1], cells[2], cells[3]];
            let mut set = p; set.sort();
            match places.iter().find(|q| { let mut s = **q; s.sort(); s == set }) {
                None => places.push(p),
                Some(q) => { let pm = [0, 1, 2, 3].map(|i| q.iter().position(|&x| x == p[i]).unwrap()); if pm != [0, 1, 2, 3] && !perms.contains(&pm) { perms.push(pm); } } } } } }
    // close the permutations under composition (the square has 8)
    loop { let mut add: Vec<[usize; 4]> = Vec::new();
        for a in &perms { for c in &perms { let m = [0, 1, 2, 3].map(|i| a[c[i]]); if m != [0, 1, 2, 3] && !perms.contains(&m) && !add.contains(&m) { add.push(m); } } }
        if add.is_empty() { break; } perms.extend(add); }
    let can: Vec<u32> = (0..N).map(|i| { let e = [i & 15, (i >> 4) & 15, (i >> 8) & 15, (i >> 12) & 15]; let mut best = i;
        for pm in &perms { let mut j = 0; for k in 0..4 { j |= e[k] << (4 * pm[k]); } if j < best { best = j; } } best as u32 }).collect();
    Shape { name: name.to_string(), places, can, off } }

/// --big NAME@STAGE,..: a larger shape (5 cells: a table of 16^5 = 1,048,576 numbers, 4 MB) read only on the boards of one
/// stage, next to the 4-cell shapes. Its table stands after the tables of all the stages, in the order of --big.
/// L5: a line of four with a foot beside its last cell. P5: a 2x2 square with a cell under its left column. Y5: a line of
/// four with a cell beside its second cell. C5: three in a row with a cell under each end. N5: three in a row and two in the next
/// row, shifted by two. R6: the 2x3 rectangle (6 cells). Index = e(c0) | e(c1) << 4 | .. | e(c4) << 16; placements and ties as for the 4-cell shapes.
struct Big { name: String, k: usize, stage: usize, places: Vec<Vec<usize>>, can: Vec<u32>, off: usize }
fn big_base(name: &str) -> Vec<(i32, i32)> { match name {
    "L5" => vec![(0, 0), (1, 0), (2, 0), (3, 0), (3, 1)],
    "P5" => vec![(0, 0), (0, 1), (1, 0), (1, 1), (2, 0)],
    "Y5" => vec![(0, 0), (1, 0), (2, 0), (3, 0), (1, 1)],
    "C5" => vec![(0, 0), (0, 1), (0, 2), (1, 0), (1, 2)],            // ###/#.#
    "N5" => vec![(0, 0), (0, 1), (0, 2), (1, 2), (1, 3)],            // ###./..##
    "R6" => vec![(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)],    // ###/### (16^6 = 16,777,216 numbers, 64 MB)
    "A6" => vec![(0, 0), (0, 1), (0, 2), (0, 3), (1, 0), (1, 1)],    // ####/##.. the axe of the big network's kind (6 cells, 64 MB)
    _ => panic!("--big: L5, P5, Y5, C5, N5, R6, A6") } }
fn big_shape(name: &str, stage: usize, off: usize) -> Big { let b = big_base(name); let k = b.len(); let mut places: Vec<Vec<usize>> = Vec::new(); let mut perms: Vec<Vec<usize>> = Vec::new(); let id: Vec<usize> = (0..k).collect();
    for sy in 0..8 { let im: Vec<(i32, i32)> = b.iter().map(|&(r, c)| { let (r, c) = if sy & 4 != 0 { (c, r) } else { (r, c) }; (if sy & 2 != 0 { -r } else { r }, if sy & 1 != 0 { -c } else { c }) }).collect();
        let (r0, c0) = (im.iter().map(|x| x.0).min().unwrap(), im.iter().map(|x| x.1).min().unwrap()); let im: Vec<(i32, i32)> = im.iter().map(|x| (x.0 - r0, x.1 - c0)).collect();
        let (h, w) = (im.iter().map(|x| x.0).max().unwrap() + 1, im.iter().map(|x| x.1).max().unwrap() + 1);
        for dr in 0..=(4 - h) { for dc in 0..=(4 - w) { let p: Vec<usize> = im.iter().map(|x| (4 * (x.0 + dr) + x.1 + dc) as usize).collect(); let mut set = p.clone(); set.sort();
            match places.iter().find(|q| { let mut s = (*q).clone(); s.sort(); s == set }) {
                None => places.push(p),
                Some(q) => { let pm: Vec<usize> = (0..k).map(|i| q.iter().position(|&x| x == p[i]).unwrap()).collect(); if pm != id && !perms.contains(&pm) { perms.push(pm); } } } } } }
    loop { let mut add: Vec<Vec<usize>> = Vec::new();
        for a in &perms { for c in &perms { let m: Vec<usize> = (0..k).map(|i| a[c[i]]).collect(); if m != id && !perms.contains(&m) && !add.contains(&m) { add.push(m); } } }
        if add.is_empty() { break; } perms.extend(add); }
    let size = 1usize << (4 * k);
    let can: Vec<u32> = (0..size).map(|i| { let mut best = i; for pm in &perms { let mut j = 0; for q in 0..k { j |= ((i >> (4 * q)) & 15) << (4 * pm[q]); } if j < best { best = j; } } best as u32 }).collect();
    Big { name: name.to_string(), k, stage, places, can, off } }

fn tsum(b: Board) -> u64 { let mut s = 0u64; let mut x = b; for _ in 0..16 { s += (1u64 << (x & 15)) & !1; x >>= 4; } s }
struct Net { w: Shared, e: Shared, a: Shared, shapes: Vec<Shape>, big: Vec<Big>, stages: Vec<u32>, sums: Vec<u64>, beta: f32, per: usize, reach: bool, fixed: bool,
    /// --tight E:S1,S2,..,Sk (the tight rule): a board whose stage by tiles and sums is Sj and that has E or fewer empty cells reads
    /// the twin stage N + j - 1 (N = stages without the rule, j from 1 in the order written); every other board reads its stage as before
    tight: Option<(u32, Vec<usize>, usize)> }
impl Net {
    /// the stage of a board: the number of listed largest tiles it has reached (--stages), plus the number of listed tile sums
    /// it has reached (--sums: cuts inside the game after the last listed tile, as the big network's tables are cut)
    #[inline(always)] fn stage(&self, b: Board) -> usize { let st = if self.stages.is_empty() { 0 } else { let m = max_exp(b); self.stages.iter().filter(|&&s| m >= s).count()
        + if self.sums.is_empty() { 0 } else { let t = tsum(b); self.sums.iter().filter(|&&s| t >= s).count() } };
        if let Some((e, list, n)) = &self.tight { if count_empty(b) <= *e { if let Some(j) = list.iter().position(|&s| s == st) { return n + j; } } } st }
    /// the table entries read for the board `b`, as offsets into the weight array
    #[inline(always)] fn reads(&self, b: Board, o: &mut [usize; 512]) -> usize { let st = self.stage(b); let base = st * self.per; let mut n = 0;
        for bg in &self.big { if bg.stage != st { continue; } for p in &bg.places { let mut i = 0u64; for (q, &c) in p.iter().enumerate() { i |= ((b >> (4 * c)) & 15) << (4 * q); }
            o[n] = bg.off + bg.can[i as usize] as usize; n += 1; } }
        for sh in &self.shapes { for p in &sh.places {
            let i = ((b >> (4 * p[0])) & 15) | (((b >> (4 * p[1])) & 15) << 4) | (((b >> (4 * p[2])) & 15) << 8) | (((b >> (4 * p[3])) & 15) << 12);
            o[n] = base + sh.off + sh.can[i as usize] as usize; n += 1; } }
        n }
    #[inline(always)] fn v(&self, b: Board) -> f32 { let mut o = [0usize; 512]; let n = self.reads(b, &mut o); let mut s = 0f32; for &i in &o[..n] { s += *self.w.at(i); } s }
    /// what two boards are compared by: the value (points to come; the caller adds the reward), or with --obj reach the stage
    /// of the board plus its chance of reaching the next stage
    #[inline(always)] fn w_of(&self, b: Board) -> f32 { if self.reach { self.stage(b) as f32 + self.v(b) } else { self.v(b) } }
    #[inline(always)] fn update(&self, b: Board, delta: f32) { let mut o = [0usize; 512]; let n = self.reads(b, &mut o);
        for &i in &o[..n] { let (e, a) = (self.e.at(i), self.a.at(i)); let rate = if self.fixed || *a == 0.0 { 1.0 } else { e.abs() / *a };
            *self.w.at(i) += self.beta * rate * delta / n as f32; *e += delta; *a += delta.abs(); } }
    /// the move to play from `b`: (board after it, reward, reward + value), 1 move deep or 2 (the tile 2 on every open cell)
    fn choose(&self, t: &Tables, b: Board, deep: bool) -> Option<(Board, u32, f32)> { let mut best: Option<(Board, u32, f32, f32)> = None;
        for d in 0..4 { let (x, r) = t.mv(b, d); if x == b { continue; } let r = if self.reach { 0 } else { r }; let v1 = r as f32 + self.w_of(x);
            let key = if !deep { v1 } else { let (mut sum, mut ne) = (0f32, 0u32);
                for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } ne += 1; let y = x | 1u64 << (4 * i); let mut m = 0f32;   // a dead board: nothing more to come
                    for d2 in 0..4 { let (z, r2) = t.mv(y, d2); if z != y { let q = if self.reach { self.w_of(z) } else { r2 as f32 + self.v(z) }; if q > m { m = q; } } }
                    sum += m; }
                r as f32 + sum / ne.max(1) as f32 };
            if best.map_or(true, |e| key > e.3) { best = Some((x, r, v1, key)); } }
        best.map(|e| (e.0, e.1, e.2)) }
    /// --eval: the value of the board `x` after a move, looking `k` more new tiles ahead (the first new tile 2 or 4, the later
    /// ones the tile 2 only, as rails --no4 2): the points to come with the best move after every tile; a dead board has none
    fn look(&self, t: &Tables, x: Board, k: u32, first: bool, memo: &mut std::collections::HashMap<(Board, u32), f32>, fb: Option<&g2048::fasttd::Bands>) -> f32 {
        if k == 0 { return match fb { Some(f) => f.v(x), None => self.v(x) }; }
        if let Some(&v) = memo.get(&(x, k)) { return v; }
        let tiles: &[(u64, f32)] = if first { &[(1, 0.9), (2, 0.1)] } else { &[(1, 1.0)] }; let (mut sum, mut tot) = (0f32, 0f32);
        for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } for &(e, w) in tiles { let y = x | e << (4 * i); tot += w; let mut m = 0f32;
            for d in 0..4 { let (z, r) = t.mv(y, d); if z != y { let q = r as f32 + self.look(t, z, k - 1, false, memo, fb); if q > m { m = q; } } }
            sum += w * m; } }
        let v = if tot > 0.0 { sum / tot } else { 0.0 }; memo.insert((x, k), v); v }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    let flag = |k: &str| a.iter().any(|x| x == k);
    let (out, games, seed): (String, u64, u64) = (a[1].clone(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let deep = flag("--ahead2");
    // --tiles N: the training games are played N new tiles ahead (tile 2 only), the rule of --ahead2 carried deeper
    // (src/fasttd.rs of the speed agent; N = 1 is --ahead2). The learning rule is the same. Lines, or lines and squares, only.
    let tiles: usize = opt("--tiles").map_or(0, |x| x.parse().unwrap());
    let names: Vec<String> = opt("--shapes").map_or(if flag("--squares") { vec!["lines".to_string(), "squares".to_string()] } else { vec!["lines".to_string()] }, |x| x.split(',').map(|n| n.to_string()).collect());
    assert!(names[0] == "lines", "--shapes: the lines come first (the points earned on the board are folded into their table)");
    let shapes: Vec<Shape> = names.iter().enumerate().map(|(i, n)| shape(n, i * N)).collect(); let reach = opt("--obj").map_or(false, |x| x == "reach");
    assert!(!reach || a.iter().any(|x| x == "--stages"), "--obj reach needs --stages");
    let stages: Vec<u32> = opt("--stages").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());
    let sums: Vec<u64> = opt("--sums").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect()); let nbase = stages.len() + sums.len() + 1;
    let tight: Option<(u32, Vec<usize>, usize)> = opt("--tight").map(|x| { let (e, l) = x.split_once(':').expect("--tight E:S1,S2,.."); (e.parse().unwrap(), l.split(',').map(|v| v.parse().unwrap()).collect(), nbase) });
    let nst = nbase + tight.as_ref().map_or(0, |t| t.1.len());
    let per = N * shapes.len(); let reg = per * nst;
    let mut big: Vec<Big> = Vec::new(); let mut len = reg;
    if let Some(x) = opt("--big") { for it in x.split(',') { let (n, st) = it.split_once('@').expect("--big NAME@STAGE"); let bg = big_shape(n, st.parse().unwrap(), len); len += bg.can.len(); big.push(bg); } }
    let mut w = vec![0f32; len]; let mut e = vec![0f32; len]; let mut ab = vec![0f32; len];
    if let Some(f) = opt("--load") { let raw = std::fs::read(&f).unwrap(); assert!(raw.len() == 4 * len || raw.len() == 4 * reg, "--load: {} numbers expected (a file written with --raw), or {} (the 4-cell tables alone: the larger shapes then start at zero)", len, reg);
        for (i, c) in raw.chunks(4).enumerate() { w[i] = f32::from_le_bytes(c.try_into().unwrap()); } }
    let net = Net { w: Shared(w.as_mut_ptr()), e: Shared(e.as_mut_ptr()), a: Shared(ab.as_mut_ptr()), shapes, big, stages: stages.clone(), sums: sums.clone(), beta: opt("--beta").map_or(1.0, |x| x.parse().unwrap()), per, reach, fixed: flag("--fixed"), tight: tight.clone() };   // --fixed: a constant step beta / reads (no temporal coherence), for a fine-tuning from loaded tables
    // --layout FILE: the placements of every shape, for the reader (rails): one line per placement, the four cells in index order
    if let Some(f) = opt("--layout") { let mut o = String::from("# tdlines layout: per stage, one table of 65,536 f32 per shape, in this order. Index = e(c0) | e(c1) << 4 | e(c2) << 8 | e(c3) << 12, cell = 4 * row + column, e = exponent of the tile (0 = empty).\n");
        for sh in &net.shapes { o += &format!("shape {} placements {} table {}\n", sh.name, sh.places.len(), sh.off / N); for p in &sh.places { o += &format!("{} {} {} {}\n", p[0], p[1], p[2], p[3]); } }
        for bg in &net.big { o += &format!("bigshape {} cells {} stage {} placements {} offset {}\n", bg.name, bg.k, bg.stage, bg.places.len(), bg.off); for p in &bg.places { o += &p.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" "); o += "\n"; } }
        if let Some((e, list, n)) = &net.tight { o += &format!("tight {} {} {}\n", e, list.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","), n); }
        std::fs::write(&f, o).unwrap(); }
    assert!(tiles == 0 || names == ["lines"] || names == ["lines", "squares"], "--tiles: the fast engine knows lines and squares only");
    let view = g2048::fasttd::View { w: net.w.0 as *const f32, lcan: &net.shapes[0].can, scan: &net.shapes[net.shapes.len().min(2) - 1].can, squares: net.shapes.len() >= 2, stages: &stages, per, reach };
    let t = Tables::new(); let report: u64 = opt("--report").map_or(games / 10, |x| x.parse().unwrap()).max(1);
    let t0 = std::time::Instant::now(); let done = AtomicU64::new(0);
    let stat: Vec<AtomicU64> = (0..8).map(|_| AtomicU64::new(0)).collect();   // games, score, moves, reached 2048, 4096, 8192, 16384, 32768
    println!("tdlines | {} | {} games | seed {} | shapes {} ({} reads){}{} | beta {} | {} threads", out, games, seed, names.join(","), net.shapes.iter().map(|x| x.places.len()).sum::<usize>(),
        if stages.is_empty() { String::new() } else { format!(" | stages {:?}", stages) }, if deep { " | games played two moves deep" } else { "" }, net.beta, rayon::current_num_threads());
    // --restart P: a game starts with probability P from a board kept from an earlier game, taken at the moment that game first
    // made a 1024, 2048, 4096, 8192 or 16384 (a stage drawn evenly among those that have boards, 4,096 boards kept per stage).
    // Greedy play from an empty board rarely sees the late stages; this gives them their share of the learning.
    let restart: f64 = opt("--restart").map_or(0.0, |x| x.parse().unwrap());
    let pools: Vec<std::sync::Mutex<Vec<Board>>> = (0..5).map(|_| std::sync::Mutex::new(Vec::new())).collect();
    // --pool FILE: the boards for the restarts come from FILE (u64 little endian, zero words skipped: a trace of a stronger
    // player's games), up to 65,536 per stage (largest tile 1024 to 16384), and the trainer's own boards are not added.
    let fixed = if let Some(f) = opt("--pool") { let raw = std::fs::read(&f).unwrap(); let mut rng = Rng(seed ^ 0x5EED); let mut seen = [0u64; 5];
        for c in raw.chunks_exact(8) { let b = u64::from_le_bytes(c.try_into().unwrap()); if b == 0 { continue; } let m = max_exp(b); if !(10..15).contains(&m) { continue; }
            let k = (m - 10) as usize; seen[k] += 1; let mut p = pools[k].lock().unwrap();
            if p.len() < 65536 { p.push(b); } else { let i = rng.next() % seen[k]; if i < 65536 { p[i as usize] = b; } } }   // reservoir: an even sample of the file
        println!("tdlines | --pool {}: boards per stage (1024 to 16384) {:?}, kept {:?}", f, seen, pools.iter().map(|p| p.lock().unwrap().len()).collect::<Vec<_>>()); true } else { false };
    // --rounds R: the games are played in R equal rounds; after each round the file is written and, with --eval, read:
    // the curve of the reading against the number of learning games (train until a doubling no longer moves it)
    let rounds: u64 = opt("--rounds").map_or(1, |x| x.parse().unwrap());
    // --pstages W,W,W,W,W: the share of the restarts taken from boards whose largest tile is 1024, 2048, 4096, 8192, 16384
    // (default: even). --freeze S: the tables of the stages before stage S are not changed (only the later stages learn).
    // The number of learning steps each stage's tables receive is printed after every round.
    let pw: Vec<f64> = opt("--pstages").map_or(vec![1.0; 5], |x| x.split(',').map(|v| v.parse().unwrap()).collect()); assert!(pw.len() == 5, "--pstages: five weights");
    let only: Option<usize> = opt("--only").map(|x| x.parse().unwrap());   // --only S: the tables of stage S alone learn
    let freeze: usize = opt("--freeze").map_or(0, |x| x.parse().unwrap()); let ups: Vec<AtomicU64> = (0..nst).map(|_| AtomicU64::new(0)).collect();
    // --play K [--target search]: the learning games are played K new tiles ahead with the current tables, for any set of
    // shapes (the look-ahead of --eval, values added band by band: the first new tile 2 or 4, the later ones 2 only).
    // The learning target of the board after the previous move is, as before, the reward plus the value of the board
    // after the move that is played (--target td, the default), or with --target search the look-ahead's own number for
    // that move (reward + what the K tiles ahead say): the table then learns what the look-ahead finds, not what one move finds.
    let play: u32 = opt("--play").map_or(0, |x| x.parse().unwrap()); let tsearch = opt("--target").map_or(false, |x| x == "search");
    let playfast = !flag("--playplain");   // --playplain: the trainer's own look-ahead loop (runs/speed_apply_tdplay.py)
    assert!(net.big.is_empty() || (play == 0 && tiles == 0), "--big: the fast look-aheads do not know the larger shapes yet");
    assert!(net.tight.is_none() || (play == 0 && tiles == 0), "--tight: the fast look-aheads do not know the tight rule");
    assert!(sums.is_empty() || (play == 0 && tiles == 0), "--sums: the fast look-aheads do not know stages by tile sum yet");
    let fbt = if play > 0 { g2048::fasttd::Bands::new(net.w.0 as *const f32, net.per, &net.stages, &net.shapes.iter().map(|s| (s.off, &s.can[..], &s.places[..])).collect::<Vec<_>>()).map(|mut f| { f.sums = true; f.keep = opt("--playkeep").map_or(0, |x| x.parse().unwrap()); f.mirror = true; f }) } else { None };
    // --fit FILE[,FILE..]: no temporal differences: the tables are fitted by least squares to the labels of FILE (records of luck --label: the board
    // after a move (u64), its value by the big network's look-ahead (f32, points still to come, under 0 taken as 0), the reward of the move (u32, bit 31
    // on the first record of a board to move)). One round (--rounds) is one pass over the records in a new random order, with the trainer's update
    // rule (the step adapts per entry; --fixed and --beta as usual). --freeze and --only choose the stages that learn. Every --fithold-th board to
    // move (default 50) is held out: after each pass its error (root mean square, per stage) and how often the table picks the move the labels pick.
    // --fitadv L (default 0): the part of a record's error that is not shared by the other moves of its board counts 1 + L times: the fit then
    // ranks the moves of one board more closely than it fits the level of the board.
    // --fitlevel W (default 1): the weight of the part of the error shared by the moves of a board. 0: only the differences between the moves of
    // one board are fitted (a correction of the order of the moves on top of the loaded table, whose level is kept).
    let fitadv: f32 = opt("--fitadv").map_or(0.0, |x| x.parse().unwrap()); let fitlevel: f32 = opt("--fitlevel").map_or(1.0, |x| x.parse().unwrap());
    let fit: Option<(Vec<(Board, f32, bool)>, Vec<Vec<(Board, f32, f32)>>, Vec<u32>)> = opt("--fit").map(|fs| { let hold: usize = opt("--fithold").map_or(50, |x| x.parse().unwrap());
        let (mut tr, mut ho, mut gs): (Vec<(Board, f32, bool)>, Vec<Vec<(Board, f32, f32)>>, Vec<u32>) = (Vec::new(), Vec::new(), Vec::new()); let mut g = 0usize;
        for f in fs.split(',') { for c in std::fs::read(f).unwrap().chunks_exact(16) {
            let (b, y, r) = (u64::from_le_bytes(c[..8].try_into().unwrap()), f32::from_le_bytes(c[8..12].try_into().unwrap()).max(0.0), u32::from_le_bytes(c[12..].try_into().unwrap()));
            if r >> 31 == 1 { g += 1; if g % hold == 0 { ho.push(Vec::new()); } else { gs.push(tr.len() as u32); } }
            if g % hold == 0 { if let Some(h) = ho.last_mut() { h.push((b, y, (r & 0x7fff_ffff) as f32)); } } else { let st = net.stage(b); tr.push((b, y, st >= freeze && only.map_or(true, |o| o == st))); } } }
        gs.push(tr.len() as u32); println!("tdlines | --fit: {} records ({} in the stages that learn) of {} boards to move, {} boards held out", tr.len(), tr.iter().filter(|x| x.2).count(), g, ho.len()); (tr, ho, gs) });
    let fitread = |tag: &str| { if let Some((_, ho, _)) = &fit { let mut se = vec![(0f64, 0u64); nst]; let (mut agree, mut multi, mut regret) = (0u64, 0u64, 0f64);
        for h in ho { for &(b, y, _) in h { let st = net.stage(b); let d = (net.v(b) - y) as f64; se[st].0 += d * d; se[st].1 += 1; }
            if h.len() > 1 { multi += 1; let arg = |f: &dyn Fn(&(Board, f32, f32)) -> f32| (0..h.len()).fold(0, |m, i| if f(&h[i]) > f(&h[m]) { i } else { m });
                let (ts, tt) = (arg(&|x| x.2 + net.v(x.0)), arg(&|x| x.2 + x.1)); if ts == tt { agree += 1; } regret += (h[tt].2 + h[tt].1 - h[ts].2 - h[ts].1) as f64; } }
        let (ss, n) = se.iter().fold((0f64, 0u64), |a, x| (a.0 + x.0, a.1 + x.1));
        println!("tdlines | --fit {}: held out: error {:.0} (per stage {:?}) | the table picks the labels' move on {:.2}% of {} boards with a choice, mean loss by the labels {:.0} points", tag, (ss / n.max(1) as f64).sqrt(),
            se.iter().map(|x| if x.1 == 0 { 0 } else { (x.0 / x.1 as f64).sqrt() as u64 }).collect::<Vec<_>>(), 100.0 * agree as f64 / multi.max(1) as f64, multi, regret / multi.max(1) as f64); } };
    fitread("before");
    let mlines: Option<Vec<Vec<u64>>> = opt("--lines").map(|f| { let w: Vec<u64> = std::fs::read(&f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let v: Vec<Vec<u64>> = w.split(|&x| x == 0).filter(|g| g.len() >= 3 && g.len() % 2 == 1).map(|g| g.to_vec()).collect();
        println!("tdlines | --lines {}: {} recorded games, {} moves", f, v.len(), v.iter().map(|g| g.len() / 2).sum::<usize>()); v });
    for rd in 0..rounds { let (g0, g1) = (rd * games / rounds, (rd + 1) * games / rounds);
    if let Some((tr, _, gs)) = &fit { let mut idx: Vec<u32> = (0..gs.len() as u32 - 1).collect(); let mut rng = Rng(seed ^ (rd + 1).wrapping_mul(0xD1B54A32D192ED03));
        for i in (1..idx.len()).rev() { let j = (rng.next() % (i as u64 + 1)) as usize; idx.swap(i, j); }
        idx.par_chunks(256).for_each(|c| for &i in c { let g = &tr[gs[i as usize] as usize..gs[i as usize + 1] as usize]; if g.is_empty() { continue; }
            let mut d = [0f32; 4]; for (k, x) in g.iter().enumerate() { d[k] = x.1 - net.v(x.0); } let m = d[..g.len()].iter().sum::<f32>() / g.len() as f32;
            for (k, x) in g.iter().enumerate() { if x.2 { net.update(x.0, fitlevel * m + (1.0 + fitadv) * (d[k] - m)); ups[net.stage(x.0)].fetch_add(1, Relaxed); } } });
        fitread(&format!("pass {}", rd + 1)); }
    (g0..g1).into_par_iter().for_each(|g| {
        // --lines FILE: every second learning game is a recorded game of a master (the file of luck --trace --tracex: the board to move
        // and the board after the master's move, b0 x0 b1 x1 .. bT xT b_last, a zero word after each game). The tables learn along it
        // by the same rule as in their own games: the value of the board after a move goes to the points of the master's next move plus
        // the value of the board after that one; after the last recorded move the target is 0 on a dead board, and the table's own
        // best move where the record stops on a live board (the master stopped at the 32768). The other games are the tables' own.
        if let Some(ls) = &mlines { if g % 2 == 1 { let l = &ls[((g / 2) % ls.len() as u64) as usize]; let n = l.len() / 2;
            for k in 0..n { let x = l[2 * k + 1]; let sp = net.stage(x); if !(sp >= freeze && only.map_or(true, |o| o == sp)) { continue; }
                let target = if k + 1 < n { let (bn, xn) = (l[2 * k + 2], l[2 * k + 3]); let r = (0..4).find_map(|d| { let (z, r) = t.mv(bn, d); if z == xn && z != bn { Some(r) } else { None } }).unwrap_or(0); r as f32 + net.v(xn) }
                    else { net.choose(&t, l[2 * n], false).map_or(0.0, |e| e.2) };
                net.update(x, target - net.v(x)); ups[sp].fetch_add(1, Relaxed); }
            return; } }
        let mut rng = Rng(seed ^ (g + 1).wrapping_mul(0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng); let mut fresh = true;
        if restart > 0.0 && (rng.next() >> 11) as f64 / (1u64 << 53) as f64 <= restart {
            let have: Vec<usize> = (0..5).filter(|&k| pw[k] > 0.0 && !pools[k].lock().unwrap().is_empty()).collect();
            if !have.is_empty() { let tot: f64 = have.iter().map(|&k| pw[k]).sum(); let mut u = (rng.next() >> 11) as f64 / (1u64 << 53) as f64 * tot; let mut pick = have[have.len() - 1];
                for &k in &have { if u < pw[k] { pick = k; break; } u -= pw[k]; }
                let p = pools[pick].lock().unwrap(); b = p[rng.below(p.len() as u32) as usize]; fresh = false; } }
        let (mut prev, mut score, mut moves): (Option<Board>, u64, u64) = (None, 0, 0); let mut top = max_exp(b); let mut memo = g2048::fasttd::Memo::new();
        let mut lmemo: std::collections::HashMap<(Board, u32), f32> = std::collections::HashMap::new();
        loop { match (if play > 0 { lmemo.clear(); let mut best: Option<(Board, u32, f32)> = match fbt.as_ref() { Some(f) if playfast => f.play(&t, b, play, &mut memo), _ => None };
                if !(playfast && fbt.is_some()) { if let Some(f) = fbt.as_ref() { f.new_move(); }   // the weights changed at the last move: the band sums are read again
                for d in 0..4 { let (x, r) = t.mv(b, d); if x == b { continue; } let q = r as f32 + net.look(&t, x, play, true, &mut lmemo, fbt.as_ref()); if best.map_or(true, |e| q > e.2) { best = Some((x, r, q)); } } }
                best.map(|(x, r, q)| (x, r, if tsearch { q } else { r as f32 + net.v(x) }))
            } else if tiles > 0 { view.choose(&t, b, tiles, &mut memo) } else { net.choose(&t, b, deep) }) {
            None => { if let Some(p) = prev { let sp = net.stage(p); if sp >= freeze && only.map_or(true, |o| o == sp) { net.update(p, -net.v(p)); if let Some(f) = fbt.as_ref() { f.learned(p); } ups[sp].fetch_add(1, Relaxed); } } break; }
            Some((x, r, v)) => { if let Some(p) = prev {
                    // --obj reach: inside a stage the value follows the next value; the move that enters the next stage is worth 1
                    let target = if !net.reach { v } else if net.stage(x) > net.stage(p) { 1.0 } else { net.v(x) };
                    let sp = net.stage(p); if sp >= freeze && only.map_or(true, |o| o == sp) { net.update(p, target - net.v(p)); if let Some(f) = fbt.as_ref() { f.learned(p); } ups[sp].fetch_add(1, Relaxed); } }
                prev = Some(x); score += t.mv(b, (0..4).find(|&d| t.mv(b, d).0 == x).unwrap()).1 as u64; let _ = r; moves += 1; b = spawn(x, &mut rng);
                if restart > 0.0 && !fixed { let m = max_exp(b); if m > top { top = m; if (10..15).contains(&m) { let mut p = pools[(m - 10) as usize].lock().unwrap();
                    if p.len() < 4096 { p.push(b); } else { let i = rng.below(4096) as usize; p[i] = b; } } } } } } }
        if fresh {   // the report counts the games from an empty board
            let m = max_exp(b); stat[0].fetch_add(1, Relaxed); stat[1].fetch_add(score, Relaxed); stat[2].fetch_add(moves, Relaxed);
            for (k, ex) in [11u32, 12, 13, 14, 15].iter().enumerate() { if m >= *ex { stat[3 + k].fetch_add(1, Relaxed); } } }
        let k = done.fetch_add(1, Relaxed) + 1;
        if k % report == 0 { let s: Vec<u64> = stat.iter().map(|x| x.swap(0, Relaxed)).collect(); let n = s[0].max(1) as f64;
            println!("tdlines | {:>8} games | {:>6.0} s | last {}: mean score {:.0}, moves {:.0}, 2048 {:.1}%, 4096 {:.1}%, 8192 {:.1}%, 16384 {:.2}%, 32768 {:.2}%", k, t0.elapsed().as_secs_f64(), s[0],
                s[1] as f64 / n, s[2] as f64 / n, 100.0 * s[3] as f64 / n, 100.0 * s[4] as f64 / n, 100.0 * s[5] as f64 / n, 100.0 * s[6] as f64 / n, 100.0 * s[7] as f64 / n); } });
    // the file: every entry and its images hold the shared value; the points already earned on the board are folded into the lines
    let raw = flag("--raw"); let earned = |ex: usize| if ex == 0 { 0.0 } else { (ex as f32 - 1.0) * (1u64 << ex) as f32 };
    let mut bytes: Vec<u8> = Vec::with_capacity(4 * len);
    for st in 0..nst { let base = st * per;
        for (k, sh) in net.shapes.iter().enumerate() { for i in 0..N {
            let fold = if raw || k > 0 { 0.0 } else if reach { st as f32 / 8.0 } else { 0.5 * (0..4).map(|k| earned((i >> (4 * k)) & 15)).sum::<f32>() };
            bytes.extend_from_slice(&(w[base + sh.off + sh.can[i] as usize] + fold).to_le_bytes()); } } }
    for bg in &net.big { for i in 0..bg.can.len() { bytes.extend_from_slice(&w[bg.off + bg.can[i] as usize].to_le_bytes()); } }
    std::fs::write(&out, &bytes).unwrap();
    if rounds > 1 { std::fs::write(format!("{}.r{}", out, rd + 1), &bytes).unwrap(); }
    println!("tdlines | learning steps per stage so far: {:?}", ups.iter().map(|x| x.load(Relaxed)).collect::<Vec<_>>());   // every round keeps its own file
    println!("tdlines | after {} games: written {} ({} numbers{}) | {:.0} s", g1, out, bytes.len() / 4, if raw { ", raw values" } else { ", values with the points earned on the board" }, t0.elapsed().as_secs_f64());
    // --eval GAMES [--ahead K]: games from an empty board played with the table and a look-ahead of K new tiles (default 2),
    // no learning: the shares that reach each tile. A quick reading inside the trainer, for shapes the reader does not know yet.
    if let Some(eg) = opt("--eval") { let eg: u64 = eg.parse().unwrap();
        // the band reader of src/fasttd.rs (runs/speed_apply_tdbands.py); --evalplain keeps Net::v
        // --evalsums: the value added band by band (much faster; the same table entries in another order of the
        // additions, so equal to Net::v up to the rounding of f32 and not bit for bit: the games can differ)
        let fb = if flag("--evalplain") || net.tight.is_some() || (!net.big.is_empty() && !flag("--evalsums")) { None } else { g2048::fasttd::Bands::new(net.w.0 as *const f32, net.per, &net.stages, &net.shapes.iter().map(|s| (s.off, &s.can[..], &s.places[..])).collect::<Vec<_>>()).map(|mut f| { f.sums = flag("--evalsums"); if !net.sums.is_empty() { f.set_sums(&net.sums); } for bg in &net.big { assert!(f.add_big(bg.stage, bg.off, &bg.can, &bg.places), "--big: a placement of {} does not lie in two rows or two columns", bg.name); } f }).filter(|f| f.sums || f.reads() > 17) }; /* lines and squares alone: Net::v is as fast as the exact band reader */ let k: u32 = opt("--ahead").map_or(2, |x| x.parse().unwrap()); let t1 = std::time::Instant::now();
        // --evalpool FILE [--evalmin E] [--evalmax E]: the games of the reading start from boards of FILE (u64) whose largest tile is
        // between 2^evalmin and 2^evalmax (default 14 and 14), spread evenly over the file: the reading of a late stage
        let epool: Vec<Board> = opt("--evalpool").map_or(Vec::new(), |f| { let (lo, hi): (u32, u32) = (opt("--evalmin").map_or(14, |x| x.parse().unwrap()), opt("--evalmax").map_or(14, |x| x.parse().unwrap()));
            std::fs::read(&f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0 && (lo..=hi).contains(&max_exp(b))).collect() });
        let r: Vec<(u32, u64, u64)> = (0..eg).into_par_iter().map(|g| { let mut rng = Rng((seed + 77) ^ (g + 1).wrapping_mul(0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng); let (mut score, mut moves) = (0u64, 0u64);
            if !epool.is_empty() { b = epool[(g as usize * (epool.len() / eg.max(1) as usize).max(1)) % epool.len()]; }
            let mut memo = std::collections::HashMap::new();
            loop { memo.clear(); let mut best: Option<(Board, u32, f32)> = None;
                for d in 0..4 { let (x, r) = t.mv(b, d); if x == b { continue; } let q = r as f32 + net.look(&t, x, k, true, &mut memo, fb.as_ref()); if best.map_or(true, |e| q > e.2) { best = Some((x, r, q)); } }
                match best { None => break, Some((x, r, _)) => { score += r as u64; moves += 1; b = spawn(x, &mut rng); } } }
            (max_exp(b), tsum(b), moves) }).collect();
        let n = r.len().max(1) as f64; let share = |e: u32| 100.0 * r.iter().filter(|x| x.0 >= e).count() as f64 / n;
        let mut ts: Vec<u64> = r.iter().map(|x| x.1).collect(); ts.sort(); let q = |f: f64| ts[((ts.len() - 1) as f64 * f) as usize];
        println!("tdlines | --eval {} games{}, {} tiles ahead: 2048 {:.2}%, 4096 {:.2}%, 8192 {:.2}%, 16384 {:.2}%, 32768 {:.2}% | tile sum of the last board: tenth {}, median {}, ninetieth {}, mean {:.0} | moves {:.0} | {:.0} s", eg, if epool.is_empty() { String::new() } else { format!(" from {} boards of the pool", epool.len()) }, k, share(11), share(12), share(13), share(14), share(15),
            q(0.1), q(0.5), q(0.9), ts.iter().sum::<u64>() as f64 / n, r.iter().map(|x| x.2).sum::<u64>() as f64 / n, t1.elapsed().as_secs_f64()); }
    }
}
