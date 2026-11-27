//! endsolve: the exact best probability of making the 32768 tile from late boards.
//!
//! Every state reachable from the start boards under all legal moves and all spawns is enumerated layer by layer in
//! tile sum (a spawn adds 2 or 4), reduced by the 8 symmetries of the square, in sorted arrays of u64. A branch stops
//! at success (a move makes a tile of exponent 15) or at death (no legal move). The backward pass gives each state
//! max over legal moves of the mean over the empty cells of 0.9 x value(after a 2) + 0.1 x value(after a 4).
//!
//!   endsolve board HEX [CAP] [ND] [SMAX] [BEYOND]          one start board
//!   endsolve check TRACE                                   the solver against an independent slow recursion
//!   endsolve x1 TRACE SEED S1,S2,.. NGAMES [CAP] [ND] [SMAX]   size and time of single solves, first board at tile sum >= S
//!                                                          (with SMAX: lower and upper bound; NOHI=1 skips the upper one)
//!   endsolve x2 TRACE SEED NGAMES S [CAP] [ND] [SMAX]       one joint solve of NGAMES games from S, verdict and played moves
//!                                                          (written, never run: see the journal before trusting it)
//!
//! CAP is the largest number of u64 words of states held before a solve gives up (default 1000 million = 8 GB).
//! ND = 4 (default): all moves, 8 symmetries. ND = 3: the board is turned so that its heaviest edge is row 0 and the
//! move DOWN (away from it) is forbidden; the value is then a lower bound of the exact value.
//! SMAX: states above this tile sum are not enumerated and count BEYOND (0 = lower bound, 1 = upper bound with ND = 4).
//! Measured 2026-11-13: without SMAX the solve does not end at 32768 (a player can refuse the last merges), and with
//! all moves a layer grows about 3.9 times per 2 of tile sum past 32786, so the complete solve is out of reach.

use g2048::board::{transpose, Rng, Tables};
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Instant;

#[inline(always)]
fn fh(x: u64) -> u64 {
    let x = ((x & 0x00FF_00FF_00FF_00FF) << 8) | ((x >> 8) & 0x00FF_00FF_00FF_00FF);
    ((x & 0x0F0F_0F0F_0F0F_0F0F) << 4) | ((x >> 4) & 0x0F0F_0F0F_0F0F_0F0F)
}
#[inline(always)]
fn fv(x: u64) -> u64 {
    let x = x.rotate_left(32);
    ((x & 0x0000_FFFF_0000_FFFF) << 16) | ((x >> 16) & 0x0000_FFFF_0000_FFFF)
}
/// The smallest of the 8 images of the board under the symmetries of the square.
#[inline(always)]
fn canon(b: u64) -> u64 {
    let t = transpose(b);
    let b1 = fh(b);
    let t1 = fh(t);
    let m = b.min(t).min(b1).min(t1);
    m.min(fv(b)).min(fv(t)).min(fv(b1)).min(fv(t1))
}
/// nd = 4: all moves, 8 symmetries. nd = 3: the move DOWN is forbidden (a lower bound), only the left-right mirror is left.
#[inline(always)]
fn cn(b: u64, nd: usize) -> u64 {
    if nd == 4 { canon(b) } else { b.min(fh(b)) }
}
/// The transform that brings the heaviest edge of the board to row 0, so that the forbidden move DOWN is the one away from it.
fn orient(b: u64) -> usize {
    let c = |i: usize| -> u64 { let e = (b >> (4 * i)) & 15; if e > 0 { 1u64 << e } else { 0 } };
    let (e0, e3, c0, c3) = (c(0) + c(1) + c(2) + c(3), c(12) + c(13) + c(14) + c(15), c(0) + c(4) + c(8) + c(12), c(3) + c(7) + c(11) + c(15));
    let m = e0.max(e3).max(c0).max(c3);
    if e0 == m { 0 } else if e3 == m { 1 } else if c0 == m { 2 } else { 3 }
}
fn tf(b: u64, k: usize) -> u64 {
    match k { 0 => b, 1 => fv(b), 2 => transpose(b), _ => transpose(fh(b)) }
}
/// DMAP[k][d] = the direction d of the original board seen on the transformed board.
const DMAP: [[usize; 4]; 4] = [[0, 1, 2, 3], [0, 1, 3, 2], [2, 3, 0, 1], [3, 2, 0, 1]];
#[inline(always)]
fn has15(x: u64) -> bool {
    (x & (x >> 1) & (x >> 2) & (x >> 3) & 0x1111_1111_1111_1111) != 0
}
fn tsum(b: u64) -> u32 {
    (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e > 0 { 1u32 << e } else { 0 } }).sum()
}
/// Bit 4i set for each empty cell i.
#[inline(always)]
fn empties(b: u64) -> u64 {
    let mut x = b;
    x |= (x >> 2) & 0x3333_3333_3333_3333;
    x |= x >> 1;
    !x & 0x1111_1111_1111_1111
}
fn rows(b: u64) -> String {
    (0..4).map(|r| (0..4).map(|c| format!("{:2}", (b >> (4 * (4 * r + c))) & 15)).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n")
}
const DN: [&str; 4] = ["left", "right", "up", "down"];

const SAMP: usize = 16;
struct Layer {
    keys: Vec<u64>,
    samp: Vec<u64>,
    vals: Vec<f64>,
}
impl Layer {
    #[inline(always)]
    fn get(&self, k: u64) -> f64 {
        let j = self.samp.partition_point(|&x| x <= k);
        if j > 0 {
            let lo = (j - 1) * SAMP;
            let hi = (lo + SAMP).min(self.keys.len());
            for i in lo..hi {
                if self.keys[i] == k {
                    return self.vals[i];
                }
            }
        }
        panic!("state {:016x} is missing from its layer", k)
    }
}

/// Value of each move (NaN = illegal) of a board whose children sit in the layers l2 (tile sum + 2) and l4 (+ 4).
/// A missing layer is one above the tile sum cutoff: its states count `beyond` (0 = lower bound, 1 = upper bound).
fn qvals(t: &Tables, b: u64, l2: Option<&Layer>, l4: Option<&Layer>, nd: usize, beyond: f64) -> [f64; 4] {
    let mut q = [f64::NAN; 4];
    for d in 0..nd {
        let (nb, _) = t.mv(b, d);
        if nb == b {
            continue;
        }
        if has15(nb) {
            q[d] = 1.0;
            continue;
        }
        if prune() && (!wallok(nb) || !arr_ok(nb)) {
            q[d] = 0.0;
            continue;
        }
        let mut e = empties(nb);
        let n = e.count_ones() as f64;
        let mut s = 0.0;
        while e != 0 {
            let sh = e.trailing_zeros();
            e &= e - 1;
            let (c2, c4) = (nb | (1u64 << sh), nb | (2u64 << sh));
            s += 0.9 * if cap_ok(c2) { l2.map_or(beyond, |l| l.get(cn(c2, nd))) } else { 0.0 } + 0.1 * if cap_ok(c4) { l4.map_or(beyond, |l| l.get(cn(c4, nd))) } else { 0.0 };
        }
        q[d] = s / n;
    }
    q
}
// LEAFS / LEAFV (tech A 2026-11-26): states at tile sum LEAFS or more are not expanded; their value is read from LEAFV (comma-separated
// files of u64 canonical board + f64 value, e.g. data's solve A cuts), `beyond` when absent, 0 when no move is legal.
static LEAF: std::sync::OnceLock<(u32, Vec<u64>, Vec<f32>)> = std::sync::OnceLock::new();
fn leaf() -> &'static (u32, Vec<u64>, Vec<f32>) {
    LEAF.get_or_init(|| {
        let s: u32 = std::env::var("LEAFS").ok().map_or(u32::MAX, |v| v.parse().unwrap());
        let mut kv: Vec<(u64, f32)> = Vec::new();
        if let Ok(fs) = std::env::var("LEAFV") { for f in fs.split(',') { let raw = std::fs::read(f).unwrap(); for r in raw.chunks_exact(16) { kv.push((u64::from_le_bytes(r[0..8].try_into().unwrap()), f64::from_le_bytes(r[8..16].try_into().unwrap()) as f32)); } } }
        kv.par_sort_unstable_by_key(|x| x.0); kv.dedup_by_key(|x| x.0);
        if s != u32::MAX { eprintln!("leaf values: {} boards, leaves at tile sum {} and up", kv.len(), s); }
        (s, kv.iter().map(|x| x.0).collect(), kv.iter().map(|x| x.1).collect())
    })
}
static LHIT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static LMISS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn leafv(b: u64, beyond: f64) -> f64 { use std::sync::atomic::Ordering::Relaxed; let l = leaf(); match l.1.binary_search(&canon(b)) { Ok(i) => { LHIT.fetch_add(1, Relaxed); l.2[i] as f64 }, Err(_) => { LMISS.fetch_add(1, Relaxed); if std::env::var_os("LEAFDUMP").is_some() { MISSV.lock().unwrap().push(canon(b)); } beyond } } }
// PRUNE=1 (tech A 2026-11-26): a move whose afterstate does not hold 16384 8192 4096 in order on an edge from a corner counts 0 and is
// not expanded (a lower bound; it removes the boards that break the wall). LEAFDUMP=FILE appends the leaves without a value (canonical).
static PRUNE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
fn prune() -> bool { *PRUNE.get_or_init(|| std::env::var("PRUNE").map_or(false, |v| v == "1" || v == "2")) }
// PRUNE=2 also keeps the game inside a frame (uni8q's): an afterstate whose arrangement of tiles of 2^FRAMEG (default 8) and more is not
// one of FRAMEARR's (u64 arrangements, any turn), or a board whose content (tiles under 2^FRAMEG) has a half-sum over FRAMEHCAP
// (default 160), counts 0. With leaves from the same frame's solve this is the frame's own game over the last moves.
static FRAME: std::sync::OnceLock<Option<(u64, u64, Vec<u64>)>> = std::sync::OnceLock::new();
fn frame() -> &'static Option<(u64, u64, Vec<u64>)> {
    FRAME.get_or_init(|| {
        if std::env::var("PRUNE").map_or(true, |v| v != "2") { return None; }
        let g: u64 = std::env::var("FRAMEG").ok().map_or(8, |v| v.parse().unwrap());
        let h: u64 = std::env::var("FRAMEHCAP").ok().map_or(160, |v| v.parse().unwrap());
        let mut v: Vec<u64> = std::fs::read(std::env::var("FRAMEARR").expect("PRUNE=2 needs FRAMEARR")).unwrap().chunks_exact(8).map(|c| canon(u64::from_le_bytes(c.try_into().unwrap()))).collect();
        v.sort_unstable(); v.dedup(); eprintln!("frame: {} arrangements of tiles of 2^{g} and more, content half-sum cap {h}", v.len());
        Some((g, h, v))
    })
}
#[inline(always)]
fn arr_ok(nb: u64) -> bool { match frame() { None => true, Some((g, _, v)) => { let mut a = 0u64; for i in 0..16 { let e = (nb >> (4 * i)) & 15; if e >= *g { a |= e << (4 * i); } } v.binary_search(&canon(a)).is_ok() } } }
#[inline(always)]
fn cap_ok(b: u64) -> bool { match frame() { None => true, Some((g, h, _)) => { let mut s = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e > 0 && e < *g { s += 1 << e; } } s / 2 <= *h } } }
const WL: [[usize; 3]; 8] = [[0, 1, 2], [3, 2, 1], [12, 13, 14], [15, 14, 13], [0, 4, 8], [12, 8, 4], [3, 7, 11], [15, 11, 7]];
#[inline(always)]
fn wallok(b: u64) -> bool { let c = |i: usize| (b >> (4 * i)) & 15; WL.iter().any(|l| c(l[0]) == 14 && c(l[1]) == 13 && c(l[2]) == 12) }
static MISSV: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());
fn vmax(q: &[f64; 4]) -> f64 {
    q.iter().fold(0.0f64, |a, &x| if x > a { x } else { a })
}

struct Pend {
    v: Vec<u64>,
    sorted: usize,
}
fn add(p: &mut BTreeMap<u32, Pend>, sum: u32, mut x: Vec<u64>) {
    let e = p.entry(sum).or_insert(Pend { v: Vec::new(), sorted: 0 });
    e.v.append(&mut x);
    if e.v.len() > 2 * e.sorted + (1 << 22) {
        e.v.par_sort_unstable();
        e.v.dedup();
        e.sorted = e.v.len();
    }
}

struct Out {
    q: HashMap<u64, [f64; 4]>,
    n_states: u64,
    n_dead: u64,
    big_layer: u64,
    big_sum: u32,
    max_sum: u32,
    n_layers: usize,
    t_fwd: f64,
    t_bwd: f64,
}

/// Complete solve from the start boards. Returns the move values of the query boards (each must be reachable).
/// None if more than `cap` words of states would be held.
/// States above the tile sum `smax` are not enumerated and count `beyond`.
fn solve(t: &Tables, starts: &[u64], queries: &[u64], cap: u64, verbose: bool, nd: usize, smax: u32, beyond: f64) -> Option<Out> {
    let t0 = Instant::now();
    let mut pending: BTreeMap<u32, Pend> = BTreeMap::new();
    for &s in starts {
        assert!(!has15(s));
        add(&mut pending, tsum(s), vec![cn(s, nd)]);
    }
    let mut layers: BTreeMap<u32, Layer> = BTreeMap::new();
    let (mut n_states, mut big_layer, mut big_sum, mut max_sum) = (0u64, 0u64, 0u32, 0u32);
    const CH: usize = 1 << 14;
    const SUPER: usize = 128 * CH;
    while let Some((&sum, _)) = pending.iter().next() {
        let mut cur = pending.remove(&sum).unwrap().v;
        cur.par_sort_unstable();
        cur.dedup();
        cur.shrink_to_fit();
        n_states += cur.len() as u64;
        if cur.len() as u64 > big_layer {
            big_layer = cur.len() as u64;
            big_sum = sum;
        }
        max_sum = sum;
        for sc in cur.chunks(SUPER).filter(|_| sum < leaf().0) {
            let (a, b): (Vec<u64>, Vec<u64>) = sc
                .par_chunks(CH)
                .map(|ch| {
                    let mut a = Vec::new();
                    let mut b = Vec::new();
                    for &s in ch {
                        for d in 0..nd {
                            let (nb, _) = t.mv(s, d);
                            if nb == s || has15(nb) || (prune() && (!wallok(nb) || !arr_ok(nb))) {
                                continue;
                            }
                            let mut e = empties(nb);
                            while e != 0 {
                                let sh = e.trailing_zeros();
                                e &= e - 1;
                                let (c2, c4) = (nb | (1u64 << sh), nb | (2u64 << sh));
                                if cap_ok(c2) { a.push(cn(c2, nd)); }
                                if cap_ok(c4) { b.push(cn(c4, nd)); }
                            }
                        }
                    }
                    a.sort_unstable();
                    a.dedup();
                    b.sort_unstable();
                    b.dedup();
                    (a, b)
                })
                .reduce(|| (Vec::new(), Vec::new()), |mut x, mut y| { x.0.append(&mut y.0); x.1.append(&mut y.1); x });
            if !a.is_empty() && sum + 2 <= smax {
                add(&mut pending, sum + 2, a);
            }
            if !b.is_empty() && sum + 4 <= smax {
                add(&mut pending, sum + 4, b);
            }
            let held = n_states + pending.values().map(|p| p.v.len() as u64).sum::<u64>();
            if held > cap {
                if verbose {
                    eprintln!("gave up at tile sum {}: {} words of states held, cap {}", sum, held, cap);
                }
                return None;
            }
        }
        if verbose {
            eprintln!("fwd sum {} states {} total {} t {:.1}s", sum, cur.len(), n_states, t0.elapsed().as_secs_f64());
        }
        layers.insert(sum, Layer { keys: cur, samp: Vec::new(), vals: Vec::new() });
    }
    let t_fwd = t0.elapsed().as_secs_f64();
    let t1 = Instant::now();
    let mut qb: BTreeMap<u32, Vec<u64>> = BTreeMap::new();
    for &b in queries {
        qb.entry(tsum(b)).or_default().push(b);
    }
    let mut out: HashMap<u64, [f64; 4]> = HashMap::new();
    let sums: Vec<u32> = layers.keys().copied().collect();
    let n_layers = sums.len();
    let mut n_dead = 0u64;
    for &sum in sums.iter().rev() {
        let mut cur = layers.remove(&sum).unwrap();
        {
            let (l2, l4) = (layers.get(&(sum + 2)), layers.get(&(sum + 4)));
            let lf = sum >= leaf().0;
            cur.vals = cur.keys.par_iter().with_min_len(1024).map(|&s| {
                if lf { return if (0..4).all(|d| t.mv(s, d).0 == s) { -1.0 } else { leafv(s, beyond) }; }
                let q = qvals(t, s, l2, l4, nd, beyond);
                if q.iter().all(|x| x.is_nan()) { -1.0 } else { vmax(&q) }
            }).collect();
            if let Some(v) = qb.get(&sum) {
                for &b in v {
                    // a query board that is not reachable (possible when a move is forbidden) gets no entry
                    if cur.keys.binary_search(&cn(b, nd)).is_ok() {
                        out.insert(b, qvals(t, b, l2, l4, nd, beyond));
                    }
                }
            }
        }
        for v in cur.vals.iter_mut() {
            if *v < 0.0 {
                *v = 0.0;
                n_dead += 1;
            }
        }
        cur.samp = cur.keys.iter().step_by(SAMP).copied().collect();
        layers.insert(sum, cur);
        layers.remove(&(sum + 4));
        if verbose {
            eprintln!("bwd sum {} t {:.1}s", sum, t1.elapsed().as_secs_f64());
        }
    }
    Some(Out { q: out, n_states, n_dead, big_layer, big_sum, max_sum, n_layers, t_fwd, t_bwd: t1.elapsed().as_secs_f64() })
}

// ---- an independent slow recursion, for the check: plain arrays, its own slide, no symmetry, no layers
const LINES: [[[usize; 4]; 4]; 4] = [
    [[0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 15]],
    [[3, 2, 1, 0], [7, 6, 5, 4], [11, 10, 9, 8], [15, 14, 13, 12]],
    [[0, 4, 8, 12], [1, 5, 9, 13], [2, 6, 10, 14], [3, 7, 11, 15]],
    [[12, 8, 4, 0], [13, 9, 5, 1], [14, 10, 6, 2], [15, 11, 7, 3]],
];
fn slow_cells(b: u64) -> [u8; 16] {
    let mut c = [0u8; 16];
    for i in 0..16 {
        c[i] = ((b >> (4 * i)) & 15) as u8;
    }
    c
}
fn slow_pack(c: &[u8; 16]) -> u64 {
    (0..16).map(|i| (c[i] as u64) << (4 * i)).sum()
}
fn slow_move(c: &[u8; 16], d: usize) -> [u8; 16] {
    let mut n = *c;
    for ln in LINES[d].iter() {
        let tl: Vec<u8> = ln.iter().map(|&i| c[i]).filter(|&x| x != 0).collect();
        let mut o = Vec::new();
        let mut i = 0;
        while i < tl.len() {
            if i + 1 < tl.len() && tl[i] == tl[i + 1] {
                o.push(tl[i] + 1);
                i += 2;
            } else {
                o.push(tl[i]);
                i += 1;
            }
        }
        o.resize(4, 0);
        for k in 0..4 {
            n[ln[k]] = o[k];
        }
    }
    n
}
fn slow_val(b: u64, memo: &mut HashMap<u64, f64>, cap: usize, nd: usize, smax: u32, beyond: f64) -> f64 {
    if tsum(b) > smax {
        return beyond;
    }
    if let Some(&v) = memo.get(&b) {
        return v;
    }
    if memo.len() > cap {
        return 0.0;
    }
    let c = slow_cells(b);
    let mut best = 0.0f64;
    for d in 0..nd {
        let mut n = slow_move(&c, d);
        if n == c {
            continue;
        }
        let q = if n.iter().any(|&x| x >= 15) {
            1.0
        } else {
            let (mut s, mut k) = (0.0, 0);
            for i in 0..16 {
                if n[i] == 0 {
                    n[i] = 1;
                    s += 0.9 * slow_val(slow_pack(&n), memo, cap, nd, smax, beyond);
                    n[i] = 2;
                    s += 0.1 * slow_val(slow_pack(&n), memo, cap, nd, smax, beyond);
                    n[i] = 0;
                    k += 1;
                }
            }
            s / k as f64
        };
        if q > best {
            best = q;
        }
    }
    memo.insert(b, best);
    best
}

fn read_games(path: &str) -> Vec<Vec<u64>> {
    let raw = std::fs::read(path).expect("trace");
    let mut g = Vec::new();
    let mut cur = Vec::new();
    for w in raw.chunks_exact(8) {
        let x = u64::from_le_bytes(w.try_into().unwrap());
        if x == 0 {
            g.push(std::mem::take(&mut cur));
        } else {
            cur.push(x);
        }
    }
    if !cur.is_empty() {
        g.push(cur);
    }
    g
}
fn is_win(t: &Tables, last: u64) -> bool {
    (0..4).any(|d| { let (nb, _) = t.mv(last, d); nb != last && has15(nb) })
}
fn legal(t: &Tables, b: u64) -> bool {
    (0..4).any(|d| t.mv(b, d).0 != b)
}
fn shuffled(n: usize, seed: u64) -> Vec<usize> {
    let mut r = Rng(seed);
    let mut o: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = r.below(i as u32 + 1) as usize;
        o.swap(i, j);
    }
    o
}
fn mean_se(x: &[f64]) -> (f64, f64) {
    let n = x.len() as f64;
    if x.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    let m = x.iter().sum::<f64>() / n;
    let v = x.iter().map(|a| (a - m) * (a - m)).sum::<f64>() / (n - 1.0).max(1.0);
    (m, (v / n).sqrt())
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = Tables::new();
    let capof = |i: usize| -> u64 { a.get(i).map(|s| s.parse::<f64>().unwrap() as u64).unwrap_or(1_000_000_000) };
    match a.get(1).map(|s| s.as_str()) {
        Some("board") => {
            let b = u64::from_str_radix(a[2].trim_start_matches("0x"), 16).unwrap();
            println!("start board {:016x}, tile sum {}\n{}", b, tsum(b), rows(b));
            let nd: usize = a.get(4).map(|x| x.parse().unwrap()).unwrap_or(4);
            let b = if nd == 4 { b } else { tf(b, orient(b)) };
            let smax: u32 = a.get(5).map(|x| x.parse().unwrap()).unwrap_or(u32::MAX);
            let beyond: f64 = a.get(6).map(|x| x.parse().unwrap()).unwrap_or(0.0);
            match solve(&t, &[b], &[b], capof(3), true, nd, smax, beyond) {
                None => println!("gave up: over the cap of {} words", capof(3)),
                Some(o) => {
                    let q = o.q[&b];
                    println!("exact value {:.12}   moves left {:.6} right {:.6} up {:.6} down {:.6}", vmax(&q), q[0], q[1], q[2], q[3]);
                    println!("reachable states {} (up to symmetry), {} of them dead, {} layers, largest layer {} at tile sum {}, largest tile sum {}", o.n_states, o.n_dead, o.n_layers, o.big_layer, o.big_sum, o.max_sum);
                    println!("time: forward {:.2} s, backward {:.2} s", o.t_fwd, o.t_bwd);
                }
            }
        }
        Some("line") => {
            // endsolve line HEX,HEX,... CAP BEYOND: one all-moves solve from the first board; the move values of every listed board
            // (the boards of one game, in order). With LEAFS/LEAFV the leaves are the listed values.
            let bs: Vec<u64> = a[2].split(',').map(|x| u64::from_str_radix(x, 16).unwrap()).collect();
            let beyond: f64 = a.get(4).map(|x| x.parse().unwrap()).unwrap_or(0.0);
            match solve(&t, &bs[..1], &bs, capof(3), false, 4, u32::MAX, beyond) {
                None => println!("gave up: over the cap of {} words", capof(3)),
                Some(o) => {
                    for &b in &bs { match o.q.get(&b) { Some(q) => println!("line {:016x} {} {:.6} {:.6} {:.6} {:.6}", b, tsum(b), q[0], q[1], q[2], q[3]), None => println!("line {:016x} {} missing", b, tsum(b)) } }
                    println!("reachable states {}, {} layers, largest layer {} at tile sum {}; time forward {:.1} s, backward {:.1} s", o.n_states, o.n_layers, o.big_layer, o.big_sum, o.t_fwd, o.t_bwd);
                    println!("leaves with a value {}, without (counted {beyond}) {}", LHIT.load(std::sync::atomic::Ordering::Relaxed), LMISS.load(std::sync::atomic::Ordering::Relaxed));
                }
            }
        }
        Some("lines") => {
            // endsolve lines FILE CAP BEYOND (tech A 2026-11-26): the line mode for every line of FILE ("ID HEX,HEX,..."), one solve each
            use std::sync::atomic::Ordering::Relaxed;
            let beyond: f64 = a.get(4).map(|x| x.parse().unwrap()).unwrap_or(0.0);
            for l in std::fs::read_to_string(&a[2]).unwrap().lines() {
                let Some((id, hx)) = l.split_once(' ') else { continue };
                let bs: Vec<u64> = hx.trim().split(',').map(|x| u64::from_str_radix(x, 16).unwrap()).collect();
                let (h0, m0) = (LHIT.load(Relaxed), LMISS.load(Relaxed));
                match solve(&t, &bs[..1], &bs, capof(3), false, 4, u32::MAX, beyond) {
                    None => println!("{id} gave up: over the cap of {} words", capof(3)),
                    Some(o) => {
                        for (i, &b) in bs.iter().enumerate() { match o.q.get(&b) { Some(q) => println!("{id} {i} {:016x} {} {:.6} {:.6} {:.6} {:.6}", b, tsum(b), q[0], q[1], q[2], q[3]), None => println!("{id} {i} {:016x} {} missing", b, tsum(b)) } }
                        println!("{id} states {} layers {} fwd {:.1} bwd {:.1} leafhit {} leafmiss {}", o.n_states, o.n_layers, o.t_fwd, o.t_bwd, LHIT.load(Relaxed) - h0, LMISS.load(Relaxed) - m0);
                        if let Ok(f) = std::env::var("LEAFDUMP") { let mut v = std::mem::take(&mut *MISSV.lock().unwrap()); v.sort_unstable(); v.dedup();
                            use std::io::Write; let mut w = std::fs::OpenOptions::new().create(true).append(true).open(&f).unwrap();
                            w.write_all(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); }
                    }
                }
            }
        }
        Some("check") => {
            // symmetry helpers against the definition
            let mut r = Rng(7);
            for _ in 0..2000 {
                let b = r.next();
                let c = slow_cells(b);
                let mut im = Vec::new();
                for tr in 0..2 {
                    for h in 0..2 {
                        for v in 0..2 {
                            let mut n = [0u8; 16];
                            for rr in 0..4 {
                                for cc in 0..4 {
                                    let (mut r2, mut c2) = if tr == 1 { (cc, rr) } else { (rr, cc) };
                                    if h == 1 { c2 = 3 - c2; }
                                    if v == 1 { r2 = 3 - r2; }
                                    n[4 * r2 + c2] = c[4 * rr + cc];
                                }
                            }
                            im.push(slow_pack(&n));
                        }
                    }
                }
                assert_eq!(canon(b), *im.iter().min().unwrap(), "canon");
                for &x in &im {
                    assert_eq!(canon(x), canon(b));
                }
                for d in 0..4 {
                    // the table move against the slow move (no tile 15 in the row, as in the solver)
                    let b2 = b & 0x7777_7777_7777_7777;
                    assert_eq!(t.mv(b2, d).0, slow_pack(&slow_move(&slow_cells(b2), d)), "move");
                    for k in 0..4 {
                        assert_eq!(tf(t.mv(b2, d).0, k), t.mv(tf(b2, k), DMAP[k][d]).0, "direction map");
                    }
                }
            }
            println!("symmetry and move helpers agree with the slow definitions on 2000 random boards");
            let games = read_games(&a[2]);
            let mut cases: Vec<u64> = vec![
                // hand-made: a full board one merge from the end, a dead board, a board that needs two merges
                0x1212_2121_1212_21EE, 0x1212_2121_1212_2121, 0x0000_0000_0012_1DDE, 0x1234_5678_9ABC_DD21,
            ];
            for s in [32764u32, 32760, 32756, 32752, 32748, 32744, 32740] {
                for g in games.iter().filter(|g| !g.is_empty()).take(400).step_by(29) {
                    if let Some(&b) = g.iter().find(|&&b| tsum(b) >= s) {
                        cases.push(b);
                    }
                }
            }
            // the last three boards of some lost games: close to a death
            for g in games.iter().filter(|g| g.len() > 3 && !is_win(&t, *g.last().unwrap())).take(60) {
                cases.extend_from_slice(&g[g.len() - 3..]);
            }
            for (nd, smax, beyond) in [(4usize, 32776, 1.0), (3, 32784, 1.0), (4, 32776, 0.0), (3, 32784, 0.0), (4, u32::MAX, 0.0), (3, u32::MAX, 0.0)] {
            let (mut n, mut skipped, mut worst, mut nstates) = (0, 0, 0.0f64, 0u64);
            let mut vals = Vec::new();
            for &b in &cases {
                let b = if nd == 4 { b } else { tf(b, orient(b)) };
                let mut memo = HashMap::new();
                let cap = 150_000;
                if tsum(b) > smax { continue; }
                let sv = slow_val(b, &mut memo, cap, nd, smax, beyond);
                if memo.len() > cap {
                    skipped += 1;
                    continue;
                }
                let o = solve(&t, &[b], &[b], 1 << 30, false, nd, smax, beyond).unwrap();
                let v = vmax(&o.q[&b]);
                let cs: HashSet<u64> = memo.keys().map(|&k| cn(k, nd)).collect();
                assert_eq!(cs.len() as u64, o.n_states, "state count of {:016x}", b);
                let d = (v - sv).abs();
                if d > worst {
                    worst = d;
                }
                assert!(d < 1e-12, "board {:016x}: layered {} slow {}", b, v, sv);
                n += 1;
                nstates += o.n_states;
                vals.push(v);
            }
            let (m, _) = mean_se(&vals);
            println!("check with {} directions, tile sum cutoff {}, beyond = {}: {} boards solved both ways ({} skipped as too large for the slow recursion), {} states in all, same state counts, largest value difference {:.3e}, mean value {:.4}, values strictly between 0 and 1: {}", nd, smax, beyond, n, skipped, nstates, worst, m, vals.iter().filter(|&&v| v > 0.0 && v < 1.0).count());
            }
        }
        Some("x1") => {
            let games = read_games(&a[2]);
            let seed: u64 = a[3].parse().unwrap();
            let ss: Vec<u32> = a[4].split(',').map(|x| x.parse().unwrap()).collect();
            let ng: usize = a[5].parse().unwrap();
            let cap = capof(6);
            let nd: usize = a.get(7).map(|x| x.parse().unwrap()).unwrap_or(4);
            let smax: u32 = a.get(8).map(|x| x.parse().unwrap()).unwrap_or(u32::MAX);
            println!("directions allowed: {}, tile sum cutoff {} (states above it count 0 for the lower bound, 1 for the upper bound)", nd, smax);
            let (mut w, mut d) = (Vec::new(), Vec::new());
            for gi in shuffled(games.len(), seed) {
                let g = &games[gi];
                if g.is_empty() { continue; }
                let last = *g.last().unwrap();
                if is_win(&t, last) {
                    if w.len() < 10 { w.push(gi); }
                } else if tsum(last) >= 32736 && d.len() < 10 {
                    d.push(gi);
                }
            }
            let mut sel = Vec::new();
            for i in 0..10 {
                sel.push((w[i], true));
                sel.push((d[i], false));
            }
            println!("x1: seed {}, games (10 wins, 10 deaths with a last board at tile sum >= 32736), alternating win and death: {:?}", seed, sel.iter().map(|x| x.0).collect::<Vec<_>>());
            for &s in &ss {
                let (mut st, mut tm, mut vs, mut over, mut absent) = (Vec::new(), Vec::new(), Vec::new(), 0, 0);
                let mut gap: Vec<f64> = Vec::new();
                for &(gi, win) in sel.iter().take(ng) {
                    let Some(&b) = games[gi].iter().find(|&&b| tsum(b) >= s) else { absent += 1; continue; };
                    let b = if nd == 4 { b } else { tf(b, orient(b)) };
                    let t0 = Instant::now();
                    let hi = if smax == u32::MAX || std::env::var("NOHI").is_ok() { f64::NAN } else { solve(&t, &[b], &[b], cap, false, nd, smax, 1.0).map(|o| vmax(&o.q[&b])).unwrap_or(f64::NAN) };
                    match solve(&t, &[b], &[b], cap, false, nd, smax, 0.0) {
                        None => {
                            over += 1;
                            println!("  S {} game {} {} board {:016x} sum {}: over the cap of {} words after {:.1} s", s, gi, if win { "win  " } else { "death" }, b, tsum(b), cap, t0.elapsed().as_secs_f64());
                        }
                        Some(o) => {
                            let v = vmax(&o.q[&b]);
                            println!("  S {} game {} {} board {:016x} sum {}: value {:.6} (upper bound {:.6}) states {} largest layer {} (sum {}) layers {} max sum {} time {:.2} s (fwd {:.2}, bwd {:.2})", s, gi, if win { "win  " } else { "death" }, b, tsum(b), v, hi, o.n_states, o.big_layer, o.big_sum, o.n_layers, o.max_sum, o.t_fwd + o.t_bwd, o.t_fwd, o.t_bwd);
                            gap.push(hi - v);
                            st.push(o.n_states as f64);
                            tm.push(o.t_fwd + o.t_bwd);
                            vs.push(v);
                        }
                    }
                }
                if !st.is_empty() {
                    let mut s2 = st.clone();
                    s2.sort_by(|a, b| a.partial_cmp(b).unwrap());
                    let mx = |x: &Vec<f64>| x.iter().cloned().fold(0.0, f64::max);
                    println!("S {}: solved {} (over the cap {}, game ended before S {}), states mean {:.0} median {:.0} max {:.0}, time mean {:.2} s max {:.2} s, mean value {:.4}, upper bound - lower bound: mean {:.5} max {:.5}", s, st.len(), over, absent, mean_se(&st).0, s2[s2.len() / 2], mx(&st), mean_se(&tm).0, mx(&tm), mean_se(&vs).0, mean_se(&gap).0, mx(&gap));
                } else {
                    println!("S {}: none solved (over the cap {}, game ended before S {})", s, over, absent);
                }
            }
        }
        Some("x2") => {
            let games = read_games(&a[2]);
            let seed: u64 = a[3].parse().unwrap();
            let ng: usize = a[4].parse().unwrap();
            let s: u32 = a[5].parse().unwrap();
            let cap = capof(6);
            let nd: usize = a.get(7).map(|x| x.parse().unwrap()).unwrap_or(4);
            println!("directions allowed: {}{}", nd, if nd == 4 { "" } else { " (the move away from the heaviest edge of the start board is forbidden: every value below is a LOWER BOUND of the exact value)" });
            let (mut sel, mut excl, mut excl_win, mut seen) = (Vec::new(), 0, 0, 0);
            for gi in shuffled(games.len(), seed) {
                let g = &games[gi];
                if g.is_empty() { continue; }
                seen += 1;
                match g.iter().position(|&b| tsum(b) >= s) {
                    Some(i) => sel.push((gi, i)),
                    None => {
                        excl += 1;
                        if is_win(&t, *g.last().unwrap()) { excl_win += 1; }
                    }
                }
                if sel.len() == ng { break; }
            }
            let nwin_all = games.iter().filter(|g| !g.is_empty() && is_win(&t, *g.last().unwrap())).count();
            let nall = games.iter().filter(|g| !g.is_empty()).count();
            println!("trace: {} games, {} wins ({:.2}%)", nall, nwin_all, 100.0 * nwin_all as f64 / nall as f64);
            println!("x2: seed {}, S {}: {} games drawn, {} ended before S and are excluded ({} of them wins), {} games kept", seed, s, seen, excl, excl_win, sel.len());
            let ori = |gi: usize, i: usize| -> usize { if nd == 4 { 0 } else { orient(games[gi][i]) } };
            let starts: Vec<u64> = sel.iter().map(|&(gi, i)| tf(games[gi][i], ori(gi, i))).collect();
            let mut queries: Vec<u64> = Vec::new();
            for &(gi, i) in &sel {
                let k = ori(gi, i);
                queries.extend(games[gi][i..].iter().map(|&b| tf(b, k)));
            }
            queries.sort_unstable();
            queries.dedup();
            let smax: u32 = a.get(8).map(|x| x.parse().unwrap()).unwrap_or(u32::MAX);
            println!("tile sum cutoff {}: states above it are not enumerated; they count 0 in the lower bound (used everywhere below) and 1 in the upper bound", smax);
            if smax != u32::MAX {
                if let Some(oh) = solve(&t, &starts, &starts, cap, false, nd, smax, 1.0) {
                    let up: Vec<f64> = starts.iter().map(|b| vmax(&oh.q[b])).collect();
                    let (m, se) = mean_se(&up);
                    println!("UPPER bound (states above the cutoff count 1): mean value of the start boards {:.4} +- {:.4}", m, se);
                    println!("UPPER {}", up.iter().map(|x| format!("{:.6}", x)).collect::<Vec<_>>().join(" "));
                }
            }
            let Some(o) = solve(&t, &starts, &queries, cap, true, nd, smax, 0.0) else {
                println!("gave up: over the cap of {} words", cap);
                return;
            };
            println!("joint solve: {} states (up to symmetry), {} dead, {} layers, largest layer {} at tile sum {}, largest tile sum {}, forward {:.1} s, backward {:.1} s", o.n_states, o.n_dead, o.n_layers, o.big_layer, o.big_sum, o.max_sum, o.t_fwd, o.t_bwd);
            // per game
            struct G { gi: usize, win: bool, v0: f64, s0: u32, loss: f64, first: Option<(u32, u64, usize, usize, f64, f64, f64)>, last_sum: u32, vlast: f64, nmoves: usize, cut: bool, maxloss: f64, left: Option<(u32, f64)>, qf: [f64; 4] }
            let mut gs: Vec<G> = Vec::new();
            let mut loss_by_sum: BTreeMap<u32, (f64, u64)> = BTreeMap::new();
            let (mut unmatched, mut ambiguous) = (0, 0);
            for &(gi, i0) in &sel {
                let g = &games[gi];
                let win = is_win(&t, *g.last().unwrap());
                let k = ori(gi, i0);
                let v0 = vmax(&o.q[&tf(g[i0], k)]);
                let mut r = G { gi, win, v0, s0: tsum(g[i0]), loss: 0.0, first: None, last_sum: tsum(*g.last().unwrap()), vlast: o.q.get(&tf(*g.last().unwrap(), k)).map(vmax).unwrap_or(f64::NAN), nmoves: g.len() - i0, cut: false, maxloss: 0.0, left: None, qf: [f64::NAN; 4] };
                let mut vprev = v0;
                for j in i0..g.len() {
                    let b = g[j];
                    // the move values in the frame of the recorded board
                    let Some(qt) = o.q.get(&tf(b, k)) else { r.left = Some((tsum(g[j - 1]), vprev)); break; };
                    let mut q = [f64::NAN; 4];
                    for d in 0..4 { q[d] = qt[DMAP[k][d]]; }
                    let v = vmax(&q);
                    vprev = v;
                    // the directions that fit what happened next
                    let mut fit: Vec<usize> = Vec::new();
                    for d in 0..4 {
                        let (nb, _) = t.mv(b, d);
                        if nb == b { continue; }
                        if j + 1 < g.len() {
                            if has15(nb) { continue; }
                            let nx = g[j + 1];
                            let mut e = empties(nb);
                            while e != 0 {
                                let sh = e.trailing_zeros();
                                e &= e - 1;
                                if nb | (1u64 << sh) == nx || nb | (2u64 << sh) == nx { fit.push(d); break; }
                            }
                        } else if win {
                            if has15(nb) { fit.push(d); }
                        } else {
                            let e = empties(nb);
                            if !has15(nb) && e.count_ones() == 1 {
                                let sh = e.trailing_zeros();
                                if !legal(&t, nb | (1u64 << sh)) || !legal(&t, nb | (2u64 << sh)) { fit.push(d); }
                            }
                        }
                    }
                    if fit.is_empty() {
                        if j + 1 < g.len() { unmatched += 1; } else { r.cut = true; }
                        continue;
                    }
                    if fit.len() > 1 { ambiguous += 1; }
                    // if several directions fit, take the best of them (the smaller loss)
                    let nn = |x: f64| if x.is_nan() { -1.0 } else { x };
                    let pd = *fit.iter().max_by(|&&x, &&y| nn(q[x]).partial_cmp(&nn(q[y])).unwrap()).unwrap();
                    if q[pd].is_nan() {
                        // the played move is the forbidden one: the game leaves the solved set here
                        r.left = Some((tsum(b), v));
                        break;
                    }
                    let Some(bd) = (0..4).filter(|&d| !q[d].is_nan()).max_by(|&x, &y| q[x].partial_cmp(&q[y]).unwrap()) else { continue; };
                    let l = v - q[pd];
                    r.loss += l;
                    if l > r.maxloss { r.maxloss = l; }
                    let e = loss_by_sum.entry(tsum(b)).or_insert((0.0, 0));
                    e.0 += l;
                    e.1 += 1;
                    if l > 0.05 && r.first.is_none() {
                        r.first = Some((tsum(b), b, pd, bd, q[pd], q[bd], v));
                        r.qf = q;
                    }
                }
                gs.push(r);
            }
            let n = gs.len() as f64;
            let v0: Vec<f64> = gs.iter().map(|g| g.v0).collect();
            let wn = gs.iter().filter(|g| g.win).count() as f64;
            let p = wn / n;
            let (mv, sev) = mean_se(&v0);
            let diff: Vec<f64> = gs.iter().map(|g| g.v0 - if g.win { 1.0 } else { 0.0 }).collect();
            let (md, sed) = mean_se(&diff);
            let loss: Vec<f64> = gs.iter().map(|g| g.loss).collect();
            let (ml, sel_) = mean_se(&loss);
            println!("\n=== X2, S = {}, {} games", s, gs.len());
            println!("played moves that fit no direction: {}, steps where several directions fit: {}, games whose last board fits neither a win nor a death in one move: {}", unmatched, ambiguous, gs.iter().filter(|g| g.cut).count());
            println!("mean exact value of the start boards: {:.4} +- {:.4}", mv, sev);
            println!("share our player won from these boards: {:.4} +- {:.4} ({} of {})", p, (p * (1.0 - p) / n).sqrt(), wn, n);
            println!("difference (exact - played), paired over games: {:.4} +- {:.4}", md, sed);
            println!("mean value lost by the played moves from S on (sum over the game of best - played): {:.4} +- {:.4}", ml, sel_);
            for (lo, hi) in [(-1.0, 0.5), (0.5, 0.8), (0.8, 0.95), (0.95, 2.0)] {
                let x: Vec<&G> = gs.iter().filter(|g| g.v0 >= lo && g.v0 < hi).collect();
                let w = x.iter().filter(|g| g.win).count();
                println!("  exact value in [{}, {}): {} games ({:.1}%), mean exact {:.4}, won by our player {} ({:.1}%)", lo.max(0.0), hi.min(1.0), x.len(), 100.0 * x.len() as f64 / n, mean_se(&x.iter().map(|g| g.v0).collect::<Vec<_>>()).0, w, 100.0 * w as f64 / x.len().max(1) as f64);
            }
            println!("  exact value exactly 1: {} games, exactly 0: {}", gs.iter().filter(|g| g.v0 == 1.0).count(), gs.iter().filter(|g| g.v0 == 0.0).count());
            let lost: Vec<&G> = gs.iter().filter(|g| !g.win).collect();
            let won: Vec<&G> = gs.iter().filter(|g| g.win).collect();
            let (a1, b1) = mean_se(&lost.iter().map(|g| g.v0).collect::<Vec<_>>());
            let (a2, b2) = mean_se(&won.iter().map(|g| g.v0).collect::<Vec<_>>());
            println!("games then lost: {}, mean exact value of their start board {:.4} +- {:.4}, mean value lost by their played moves {:.4}", lost.len(), a1, b1, mean_se(&lost.iter().map(|g| g.loss).collect::<Vec<_>>()).0);
            println!("games then won: {}, mean exact value of their start board {:.4} +- {:.4}, mean value lost by their played moves {:.4}", won.len(), a2, b2, mean_se(&won.iter().map(|g| g.loss).collect::<Vec<_>>()).0);
            println!("games with a played move that lost more than 0.05: {} of {} (lost games {}, won games {})", gs.iter().filter(|g| g.first.is_some()).count(), gs.len(), lost.iter().filter(|g| g.first.is_some()).count(), won.iter().filter(|g| g.first.is_some()).count());
            println!("value lost by the played moves, by tile sum of the board (sum of losses / number of boards played there):");
            let mut acc: BTreeMap<u32, (f64, u64)> = BTreeMap::new();
            for (k, v) in &loss_by_sum {
                let e = acc.entry(k / 16 * 16).or_insert((0.0, 0));
                e.0 += v.0;
                e.1 += v.1;
            }
            for (k, v) in &acc {
                println!("  {:5} to {:5}: {:.4} per game over {} boards", k, k + 14, v.0 / n, v.1);
            }
            let lf: Vec<&G> = gs.iter().filter(|g| g.left.is_some()).collect();
            println!("games where the player played the forbidden move (the game leaves the solved set, later moves are not followed): {} ({} of them then lost); mean value of the board where it happened {:.4}", lf.len(), lf.iter().filter(|g| !g.win).count(), mean_se(&lf.iter().map(|g| g.left.unwrap().1).collect::<Vec<_>>()).0);
            println!("\n=== X3: games lost although the exact value of the start board was above 0.8");
            let hi: Vec<&G> = lost.iter().copied().filter(|g| g.v0 > 0.8).collect();
            println!("{} games (of {} lost, {} kept)", hi.len(), lost.len(), gs.len());
            for g in &hi {
                match g.first {
                    Some((fs, _, pd, bd, qp, qb, _)) => println!("  game {:5} start sum {} value {:.4} | moves {} | total lost by moves {:.4}, largest single loss {:.4} | first loss > 0.05 at tile sum {}: played {} {:.4}, best {} {:.4} | last board sum {} value {:.4}", g.gi, g.s0, g.v0, g.nmoves, g.loss, g.maxloss, fs, DN[pd], qp, DN[bd], qb, g.last_sum, g.vlast),
                    None => println!("  game {:5} start sum {} value {:.4} | moves {} | total lost by moves {:.4}, largest single loss {:.4} | no move lost more than 0.05 | last board sum {} value {:.4} | left the solved set: {:?}", g.gi, g.s0, g.v0, g.nmoves, g.loss, g.maxloss, g.last_sum, g.vlast, g.left),
                }
            }
            let hl: Vec<f64> = hi.iter().map(|g| g.loss).collect();
            let (m3, s3) = mean_se(&hl);
            println!("mean total value lost by the played moves in these games: {:.4} +- {:.4}; mean start value {:.4}; games with a move that lost more than 0.05: {}", m3, s3, mean_se(&hi.iter().map(|g| g.v0).collect::<Vec<_>>()).0, hi.iter().filter(|g| g.first.is_some()).count());
            let mut fsum: Vec<u32> = hi.iter().filter_map(|g| g.first.map(|f| f.0)).collect();
            fsum.sort();
            println!("tile sums of the first move that lost more than 0.05: {:?}", fsum);
            println!("examples (first move that lost more than 0.05):");
            let mut ex: Vec<&&G> = hi.iter().filter(|g| g.first.is_some()).collect();
            ex.sort_by(|x, y| (y.first.unwrap().5 - y.first.unwrap().4).partial_cmp(&(x.first.unwrap().5 - x.first.unwrap().4)).unwrap());
            for g in ex.iter().take(3) {
                let (fs, b, pd, bd, qp, qb, _) = g.first.unwrap();
                let q = g.qf;
                println!("game {} at tile sum {} (board {:016x}): played {} = {:.4}, best {} = {:.4}; all moves: left {:.4} right {:.4} up {:.4} down {:.4}\n{}", g.gi, fs, b, DN[pd], qp, DN[bd], qb, q[0], q[1], q[2], q[3], rows(b));
            }
            println!("\nper game: game outcome start_sum exact_value total_loss max_loss first_big_loss_sum last_sum last_value");
            for g in &gs {
                println!("G {} {} {} {:.6} {:.6} {:.6} {} {} {:.6}", g.gi, if g.win { "win" } else { "death" }, g.s0, g.v0, g.loss, g.maxloss, g.first.map(|f| f.0 as i64).unwrap_or(-1), g.last_sum, g.vlast);
            }
        }
        _ => eprintln!("usage: endsolve board HEX [CAP] | check TRACE | x1 TRACE SEED S1,S2,.. NGAMES [CAP] | x2 TRACE SEED NGAMES S [CAP]"),
    }
}
