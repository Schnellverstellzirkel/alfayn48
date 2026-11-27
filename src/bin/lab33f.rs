// lab33f (Lean agent 2026-11-27, coordinator 14:22): a copy of lab33 (the exact 3x3 laboratory) with the 4 rate from G2048_P4 and
// a frame mode: whole-game frames (snake on a fixed path, chain of any shape, 2x2 block with two short branches) restricted from an empty board against the optimum.
// lab33: exact laboratory for 2048 on the 3x3 board.
// Board = 9 cells, 4 bits per cell (exponent, 0 = empty, 15 = anonymous block).
// States are layered by tile sum (layer = sum / 2, blocks count 0).
// States are stored up to the 8 symmetries of the board (canonical form = smallest image).
// Usage: lab33 count | e1 | e2 [min block exponent = 4] [max blocks = 6] | e3 | e45 | e6 | f [target exponent = 9]
//   count: number of states by stopping tile.   e1: optimal P(reach T).
//   e2: stage-wise player against the optimum.  e3: cost of freezing the large tiles.
//   e45: size of what good play reaches, and what optimal play does with the large tiles.
//   e6: optimal for 256 then optimal for 512.
use rayon::prelude::*;
use std::time::Instant;
use std::sync::OnceLock;
static P4C: OnceLock<f64> = OnceLock::new();
fn prob4() -> f64 { *P4C.get_or_init(|| std::env::var("G2048_P4").ok().and_then(|x| x.parse().ok()).unwrap_or(0.1)) }

const fn row_left(r: usize) -> u16 {
    let mut t = [0u16; 3];
    let mut n = 0;
    let mut i = 0;
    while i < 3 {
        let c = ((r >> (4 * i)) & 15) as u16;
        if c != 0 { t[n] = c; n += 1; }
        i += 1;
    }
    let mut o = [0u16; 3];
    let mut k = 0;
    let mut i = 0;
    while i < n {
        if i + 1 < n && t[i] == t[i + 1] && t[i] != 15 { o[k] = t[i] + 1; i += 2; } else { o[k] = t[i]; i += 1; }
        k += 1;
    }
    o[0] | (o[1] << 4) | (o[2] << 8)
}
const fn rev(r: usize) -> usize { ((r & 15) << 8) | (r & 0xF0) | ((r >> 8) & 15) }
const fn build(right: bool) -> [u16; 4096] {
    let mut t = [0u16; 4096];
    let mut r = 0;
    while r < 4096 {
        t[r] = if right { rev(row_left(rev(r)) as usize) as u16 } else { row_left(r) };
        r += 1;
    }
    t
}
static LT: [u16; 4096] = build(false);
static RT: [u16; 4096] = build(true);

#[inline]
fn rows(b: u64, t: &[u16; 4096]) -> u64 {
    t[(b & 0xFFF) as usize] as u64
        | (t[((b >> 12) & 0xFFF) as usize] as u64) << 12
        | (t[((b >> 24) & 0xFFF) as usize] as u64) << 24
}
#[inline]
fn tr(b: u64) -> u64 {
    const D: u64 = 0xF_000F_000F;
    const A: u64 = 0xF0_00F0;
    const C: u64 = 0xF00;
    (b & D) | ((b & A) << 8) | ((b >> 8) & A) | ((b & C) << 16) | ((b >> 16) & C)
}
/// Moves: 0 left, 1 right, 2 up, 3 down.
#[inline]
fn mv(b: u64, m: u8) -> u64 {
    match m {
        0 => rows(b, &LT),
        1 => rows(b, &RT),
        2 => tr(rows(tr(b), &LT)),
        _ => tr(rows(tr(b), &RT)),
    }
}
#[inline]
fn cell(b: u64, i: usize) -> u8 { ((b >> (4 * i)) & 15) as u8 }
fn tsum(b: u64) -> usize {
    let mut s = 0;
    for i in 0..9 { let e = cell(b, i); if e != 0 && e != 15 { s += 1usize << e; } }
    s
}
fn maxe(b: u64) -> u8 {
    let mut m = 0;
    for i in 0..9 { let e = cell(b, i); if e != 15 && e > m { m = e; } }
    m
}
#[inline]
fn has_nib(b: u64, t: u8) -> bool {
    let x = b ^ (0x1_1111_1111u64 * t as u64);
    (x.wrapping_sub(0x1_1111_1111) & !x & 0x8_8888_8888) != 0
}

#[inline]
fn fh(b: u64) -> u64 { ((b & 0x0F00_F00F) << 8) | (b & 0xF00F_00F0) | ((b >> 8) & 0x0F00_F00F) }
#[inline]
fn fv(b: u64) -> u64 { ((b & 0xFFF) << 24) | (b & 0xFF_F000) | (b >> 24) }
/// Canonical form: the smallest of the 8 symmetric images.
#[inline]
fn canon(b: u64) -> u64 {
    let t = tr(b);
    let (b1, t1) = (fh(b), fh(t));
    b.min(b1).min(fv(b)).min(fv(b1)).min(t).min(t1).min(fv(t)).min(fv(t1))
}

const NL: usize = 1026;

/// All states reachable from the seeds. A move that creates the tile `target` ends the game (not stored).
fn enumerate(seeds: Vec<u64>, target: u8) -> Vec<Vec<u64>> {
    let mut bk: Vec<Vec<u64>> = vec![Vec::new(); NL + 3];
    for s in seeds { bk[tsum(s) / 2].push(canon(s)); }
    for l in 0..NL {
        let mut cur = std::mem::take(&mut bk[l]);
        cur.par_sort_unstable();
        cur.dedup();
        cur.shrink_to_fit();
        let parts: Vec<(Vec<u64>, Vec<u64>)> = cur
            .par_chunks(4096)
            .map(|ch| {
                let (mut a2, mut a4) = (Vec::new(), Vec::new());
                for &b in ch {
                    for m in 0..4 {
                        let a = mv(b, m);
                        if a == b || has_nib(a, target) { continue; }
                        for i in 0..9 {
                            if cell(a, i) == 0 { a2.push(canon(a | 1 << (4 * i))); a4.push(canon(a | 2 << (4 * i))); }
                        }
                    }
                }
                a2.sort_unstable(); a2.dedup();
                a4.sort_unstable(); a4.dedup();
                (a2, a4)
            })
            .collect();
        for (a2, a4) in parts { bk[l + 1].extend(a2); bk[l + 2].extend(a4); }
        bk[l] = cur;
    }
    bk
}

/// Start states with their probabilities: two tiles on two distinct cells, each a 2 (0.9) or a 4 (0.1).
fn starts() -> Vec<(u64, f64)> {
    let mut v = Vec::new();
    for i in 0..9 { for j in i + 1..9 { for (e1, p1) in [(1u64, 1.0 - prob4()), (2, prob4())] { for (e2, p2) in [(1u64, 1.0 - prob4()), (2, prob4())] {
        v.push((e1 << (4 * i) | e2 << (4 * j), p1 * p2 / 36.0));
    } } } }
    v
}
fn count(ly: &[Vec<u64>]) -> usize { ly.iter().map(|l| l.len()).sum() }

#[inline]
fn find(l: &[u64], b: u64) -> usize { l.binary_search(&b).expect("successor not in table") }
/// Value of an afterstate: mean over empty cells of 0.9 v(with a 2) + 0.1 v(with a 4).
#[inline]
fn aval(a: u64, l2: &[u64], v2: &[f64], l4: &[u64], v4: &[f64]) -> f64 {
    let (mut s, mut n) = (0.0, 0);
    for i in 0..9 {
        if cell(a, i) == 0 {
            n += 1;
            s += (1.0 - prob4()) * v2[find(l2, canon(a | 1 << (4 * i)))] + prob4() * v4[find(l4, canon(a | 2 << (4 * i)))];
        }
    }
    s / n as f64
}
struct Sol { v: Vec<Vec<f64>>, pi: Vec<Vec<u8>> }
/// Backward induction. Win = a move creates the tile `target`. `allow(state, afterstate)` filters moves.
/// With `fixed`, the move of each state is imposed (policy evaluation). pi = 4 means no move (dead or won).
fn solve<F: Fn(u64, u64) -> bool + Sync>(ly: &[Vec<u64>], target: u8, allow: F, fixed: Option<&[Vec<u8>]>) -> Sol {
    let mut v: Vec<Vec<f64>> = vec![Vec::new(); ly.len()];
    let mut pi: Vec<Vec<u8>> = vec![Vec::new(); ly.len()];
    for l in (0..NL).rev() {
        let (l2, l4, v2, v4) = (&ly[l + 1], &ly[l + 2], &v[l + 1], &v[l + 2]);
        let res: Vec<(f64, u8)> = ly[l].par_iter().enumerate().with_min_len(256).map(|(i, &b)| {
            if maxe(b) >= target { return (1.0, 4); }
            let mut best = (0.0f64, 4u8);
            for m in 0..4u8 {
                if let Some(fx) = fixed { if fx[l][i] != m { continue; } }
                let a = mv(b, m);
                if a == b || !allow(b, a) { continue; }
                let x = if has_nib(a, target) { 1.0 } else { aval(a, l2, v2, l4, v4) };
                if best.1 == 4 || x > best.0 { best = (x, m); }
            }
            best
        }).collect();
        v[l] = res.iter().map(|x| x.0).collect();
        pi[l] = res.iter().map(|x| x.1).collect();
    }
    Sol { v, pi }
}
/// Start states in canonical form with summed probabilities.
fn cstarts() -> Vec<(u64, f64)> {
    let mut m = std::collections::BTreeMap::new();
    for (b, p) in starts() { *m.entry(canon(b)).or_insert(0.0) += p; }
    m.into_iter().collect()
}
fn start_val(ly: &[Vec<u64>], v: &[Vec<f64>]) -> f64 {
    cstarts().iter().map(|&(b, p)| { let l = tsum(b) / 2; p * v[l][find(&ly[l], b)] }).sum()
}
fn seeds0() -> Vec<u64> { starts().into_iter().map(|x| x.0).collect() }

fn fwd<K: Fn(usize, usize, f64) -> bool>(ly: &[Vec<u64>], pi: &[Vec<u8>], target: u8, keep: K) -> (Vec<Vec<f64>>, f64, f64) {
    let mut p: Vec<Vec<f64>> = ly.iter().map(|l| vec![0.0; l.len()]).collect();
    for (b, pr) in cstarts() { let l = tsum(b) / 2; p[l][find(&ly[l], b)] += pr; }
    let (mut win, mut drop) = (0.0, 0.0);
    for l in 0..NL {
        let (lo, hi) = p.split_at_mut(l + 1);
        let (h2, h4) = hi.split_at_mut(1);
        let (cur, p2, p4) = (&mut lo[l], &mut h2[0], &mut h4[0]);
        for i in 0..cur.len() {
            let q = cur[i];
            if q == 0.0 { continue; }
            if !keep(l, i, q) { drop += q; continue; }
            let m = pi[l][i];
            if m == 4 { continue; }
            let a = mv(ly[l][i], m);
            if has_nib(a, target) { win += q; continue; }
            let n = (0..9).filter(|&j| cell(a, j) == 0).count() as f64;
            for j in 0..9 {
                if cell(a, j) == 0 {
                    p2[find(&ly[l + 1], canon(a | 1 << (4 * j)))] += (1.0 - prob4()) * q / n;
                    p4[find(&ly[l + 2], canon(a | 2 << (4 * j)))] += prob4() * q / n;
                }
            }
        }
    }
    (p, win, drop)
}
/// Probability of death by band of tile sum (band = sum / 64).
fn death_bands(ly: &[Vec<u64>], pi: &[Vec<u8>], p: &[Vec<f64>], target: u8) -> Vec<f64> {
    let mut d = vec![0.0; 9];
    for l in 0..NL { for i in 0..ly[l].len() {
        if pi[l][i] == 4 && p[l][i] > 0.0 && maxe(ly[l][i]) < target { d[(l / 32).min(8)] += p[l][i]; }
    } }
    d
}

// ---- frames (Lean 2026-11-27) ----
const NB: [&[usize]; 9] = [&[1, 3], &[0, 2, 4], &[1, 5], &[0, 4, 6], &[1, 3, 5, 7], &[2, 4, 8], &[3, 7], &[4, 6, 8], &[5, 7]];
fn syms(b: u64) -> [u64; 8] { let t = tr(b); let (b1, t1) = (fh(b), fh(t)); [b, b1, fv(b), fv(b1), t, t1, fv(t), fv(t1)] }
/// snake: the chain tiles (2^G and more) fill a prefix of the path 0 1 2 5 4 3 6 7 8, non-increasing along it.
fn snake_ok(b: u64, g: u8) -> bool {
    const P: [usize; 9] = [0, 1, 2, 5, 4, 3, 6, 7, 8];
    syms(b).iter().any(|&x| { let mut prev = 16u8; let mut ended = false;
        for &c in &P { let e = cell(x, c); let ch = e >= g;
            if ch { if ended || e > prev { return false; } prev = e; } else { ended = true; } }
        true })
}
/// block: the largest chain tiles in the 2x2 corner block {0 1 3 4} (max at 0, 1 and 3 under 0, 4 under 1 or 3); chain tiles
/// outside the block only once the block is all chain, none larger than the block's smallest, each under a parent:
/// 2 under 1, 6 under 3, 5 under 2 or 4, 7 under 6 or 4, 8 under 5 or 7.
fn block_ok(b: u64, g: u8) -> bool {
    const PAR: [&[usize]; 9] = [&[], &[0], &[1], &[0], &[1, 3], &[2, 4], &[3], &[6, 4], &[5, 7]];
    const BLK: [usize; 4] = [0, 1, 3, 4];
    syms(b).iter().any(|&x| {
        let ch = |c: usize| cell(x, c) >= g; let n = (0..9).filter(|&c| ch(c)).count(); if n == 0 { return true; }
        let mx = (0..9).map(|c| cell(x, c)).max().unwrap(); if !ch(0) || cell(x, 0) != mx { return false; }
        let nb = BLK.iter().filter(|&&c| ch(c)).count(); let out = n - nb;
        if out > 0 { if nb < 4 { return false; } let mn = BLK.iter().map(|&c| cell(x, c)).min().unwrap();
            if (0..9).any(|c| !BLK.contains(&c) && ch(c) && cell(x, c) > mn) { return false; } }
        (1..9).all(|c| !ch(c) || PAR[c].iter().any(|&p| ch(p) && cell(x, p) >= cell(x, c))) })
}
/// chain: one line of any shape. The chain tiles form a path from a corner that holds the largest, each step to a neighbour of no
/// larger value (a single chain with a single feed end, the shape left free).
fn chain_ok(b: u64, g: u8) -> bool {
    let cm: u16 = (0..9).filter(|&c| cell(b, c) >= g).fold(0, |m, c| m | 1 << c); if cm == 0 { return true; }
    let mx = (0..9).map(|c| cell(b, c)).max().unwrap();
    fn dfs(b: u64, c: usize, left: u16) -> bool { if left == 0 { return true; }
        NB[c].iter().any(|&d| left >> d & 1 == 1 && cell(b, d) <= cell(b, c) && dfs(b, d, left & !(1 << d))) }
    [0usize, 2, 6, 8].iter().any(|&c| cm >> c & 1 == 1 && cell(b, c) == mx && dfs(b, c, cm & !(1 << c)))
}
/// feed cells: empty cells next to a chain end (a chain tile with no smaller chain tile beside it).
fn feed(a: u64, g: u8) -> u16 {
    let mut m = 0u16;
    for c in 0..9 { let e = cell(a, c); if e < g { continue; }
        if NB[c].iter().any(|&d| { let f = cell(a, d); f >= g && f < e }) { continue; }
        for &d in NB[c] { if cell(a, d) == 0 { m |= 1 << d; } } }
    m
}
fn frames(t0: Instant, target: u8, gs: &[u8]) {
    let ly = enumerate(seeds0(), target);
    println!("frames: P4 {}, target 2^{target}, {} canonical states, largest layer {} [{:.1}s]", prob4(), count(&ly), ly.iter().map(|l| l.len()).max().unwrap(), t0.elapsed().as_secs_f64());
    let mut arms: Vec<(String, u8, u8)> = vec![("optimum".into(), 0, 0)];
    for &g in gs { arms.push((format!("snake G{g}"), 1, g)); arms.push((format!("chain G{g}"), 3, g)); arms.push((format!("block G{g}"), 2, g)); }
    for (name, kind, g) in arms {
        let ok = |a: u64| match kind { 1 => snake_ok(a, g), 2 => block_ok(a, g), 3 => chain_ok(a, g), _ => true };
        let s = solve(&ly, target, |_, a| ok(a), None); let v0 = start_val(&ly, &s.v);
        let (p, win, _) = fwd(&ly, &s.pi, target, |_, _, _| true);
        // deaths by band of tile sum (64): no legal move, or legal moves that all leave the frame
        let (mut dl, mut df) = (vec![0.0f64; 17], vec![0.0f64; 17]);
        // 4s: per visited afterstate, the drop V(2 on cell) - V(4 on cell), feed cells and elsewhere (fg = the frame's G, or 5)
        let gf = if g == 0 { 5 } else { g }; let (mut wf, mut we, mut df4, mut de4) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for l in 0..NL { for i in 0..ly[l].len() { let q = p[l][i]; if q == 0.0 { continue; } let b = ly[l][i];
            let m = s.pi[l][i];
            if m == 4 { if maxe(b) < target { let legal = (0..4u8).any(|d| mv(b, d) != b); let band = (tsum(b) / 64).min(16);
                if legal { df[band] += q; } else { dl[band] += q; } } continue; }
            let a = mv(b, m); if has_nib(a, target) { continue; }
            let fm = feed(a, gf); let n = (0..9).filter(|&j| cell(a, j) == 0).count() as f64;
            for j in 0..9 { if cell(a, j) != 0 { continue; }
                let d = s.v[l + 1][find(&ly[l + 1], canon(a | 1 << (4 * j)))] - s.v[l + 2][find(&ly[l + 2], canon(a | 2 << (4 * j)))];
                if fm >> j & 1 == 1 { wf += q / n; df4 += q / n * d; } else { we += q / n; de4 += q / n * d; } } } }
        let tot_d: f64 = dl.iter().sum::<f64>() + df.iter().sum::<f64>();
        println!("{name}: value {v0:.5} (forward win {win:.5}), lost {tot_d:.5}: no legal move {:.5}, every legal move leaves the frame {:.5} [{:.1}s]",
            dl.iter().sum::<f64>(), df.iter().sum::<f64>(), t0.elapsed().as_secs_f64());
        println!("  losses by tile sum band of 64 (no move + frame): {}", (0..17).filter(|&k| dl[k] + df[k] > 5e-5).map(|k| format!("{}-{}: {:.4}+{:.4}", 64 * k, 64 * k + 63, dl[k], df[k])).collect::<Vec<_>>().join(", "));
        println!("  spawn cells (G{gf} chain): feed share {:.4}; drop 2->4 per spawn: feed {:.4}, elsewhere {:.4}; points lost to 4s at first order: feed {:.3}, elsewhere {:.3}",
            wf / (wf + we), df4 / wf.max(1e-12), de4 / we.max(1e-12), 100.0 * prob4() * df4, 100.0 * prob4() * de4);
    }
}
fn main() {
    let args: Vec<String> = std::env::args().collect(); let t0 = Instant::now();
    let target: u8 = args.get(1).map(|s| s.parse().unwrap()).unwrap_or(9);
    let gs: Vec<u8> = args.get(2).map(|s| s.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![4, 5]);
    frames(t0, target, &gs);
}
