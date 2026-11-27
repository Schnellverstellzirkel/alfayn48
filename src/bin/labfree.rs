// labfree (Lean agent, 2026-11-27): copy of lab33 (exact 3x3 laboratory) with e7, what freedom of the large tiles is worth in the
// squeeze (coordinator's lab probe after THEORY 11.32). lab33 itself is unchanged.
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
    for i in 0..9 { for j in i + 1..9 { for (e1, p1) in [(1u64, 0.9), (2, 0.1)] { for (e2, p2) in [(1u64, 0.9), (2, 0.1)] {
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
            s += 0.9 * v2[find(l2, canon(a | 1 << (4 * i)))] + 0.1 * v4[find(l4, canon(a | 2 << (4 * i)))];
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

fn e1(t0: Instant) {
    let ly = enumerate(seeds0(), 11);
    println!("E1 full game (never stopped): {} canonical states [{:.1}s]", count(&ly), t0.elapsed().as_secs_f64());
    for t in [10u8, 9, 8, 7] {
        let s = solve(&ly, t, |_, _| true, None);
        println!("E1 T={:5}  optimal P(reach T) = {:.9}  [{:.1}s]", 1u32 << t, start_val(&ly, &s.v), t0.elapsed().as_secs_f64());
    }
}

/// Tiles of a board as (exponent, cell), largest first.
fn top(b: u64) -> [(u8, u8); 9] {
    let mut t = [(0u8, 0u8); 9];
    for i in 0..9 { t[i] = (cell(b, i), i as u8); }
    t.sort_unstable_by(|x, y| y.0.cmp(&x.0));
    t
}
/// Largest n <= nmax with e1 > e2 > ... > en > e(n+1) and en >= emin.
fn nstar(t: &[(u8, u8); 9], emin: u8, nmax: usize) -> usize {
    let mut n = 0;
    while n < nmax && n < 9 {
        let next = if n + 1 < 9 { t[n + 1].0 } else { 0 };
        if t[n].0 >= emin && t[n].0 > next { n += 1; } else { break; }
    }
    n
}
/// Stage of level k for a real board: (nstar, target exponent, board with the k largest tiles masked).
/// k = 0: no block, target = the tile above the largest one (at least emin).
fn stage(b: u64, k: usize, emin: u8, nmax: usize) -> Option<(usize, u8, u64)> {
    let t = top(b);
    let ns = nstar(&t, emin, nmax);
    if k == 0 { return Some((ns, emin.max(t[0].0 + 1), b)); }
    if k > ns { return None; }
    let mut mb = b;
    for j in 0..k { mb |= 15u64 << (4 * t[j].1); }
    Some((ns, t[k - 1].0, mb))
}
fn first_bit(c: u8) -> u8 { if c == 0 { 4 } else { c.trailing_zeros() as u8 } }

/// Stage-wise players on the real game stopped at 512. Returns (pol0, pol1):
/// pol0 = best move of the finest stage table (ties: first of L,R,U,D);
/// pol1 = same, ties broken by the coarser stage tables (one block fewer each time, down to no block).
fn stage_policy(ly: &[Vec<u64>], emin: u8, nmax: usize, t0: Instant) -> (Vec<Vec<u8>>, Vec<Vec<u8>>, Vec<Vec<u8>>) {
    let mut cand: Vec<Vec<u8>> = ly.iter().map(|l| l.par_iter().map(|&b| {
        let mut c = 0u8;
        for m in 0..4 { if mv(b, m) != b { c |= 1 << m; } }
        c
    }).collect()).collect();
    let mut pol0: Vec<Vec<u8>> = ly.iter().map(|l| vec![4u8; l.len()]).collect();
    for k in (0..=nmax.min(6)).rev() {
        for t in emin..=9 {
            if k >= 1 && t as usize + k > 9 { continue; }
            let pick = |b: u64| match stage(b, k, emin, nmax) { Some((n, tt, mb)) if tt == t => Some((n, mb)), _ => None };
            let seeds: Vec<u64> = ly.par_iter().flat_map_iter(|l| l.iter().filter_map(|&b| pick(b).map(|x| x.1))).collect();
            if seeds.is_empty() { continue; }
            let nseed = seeds.len();
            let sly = enumerate(seeds, t);
            let sv = solve(&sly, t, |_, _| true, None).v;
            for l in 0..NL {
                let res: Vec<(u8, u8)> = ly[l].par_iter().enumerate().with_min_len(256).map(|(i, &b)| {
                    let (c0, p0) = (cand[l][i], pol0[l][i]);
                    let (ns, mb) = match pick(b) { Some(x) => x, None => return (c0, p0) };
                    let sl = tsum(mb) / 2;
                    let (mut x, mut best) = ([-1.0f64; 4], -1.0f64);
                    for m in 0..4u8 {
                        if c0 >> m & 1 == 0 { continue; }
                        let a = mv(mb, m);
                        let xm = if has_nib(a, t) { 1.0 } else { aval(a, &sly[sl + 1], &sv[sl + 1], &sly[sl + 2], &sv[sl + 2]) };
                        x[m as usize] = xm;
                        if xm > best { best = xm; }
                    }
                    let mut c = 0u8;
                    for m in 0..4 { if x[m] >= 0.0 && x[m] >= best - 1e-12 { c |= 1 << m; } }
                    (c, if ns == k { first_bit(c) } else { p0 })
                }).collect();
                cand[l] = res.iter().map(|x| x.0).collect();
                pol0[l] = res.iter().map(|x| x.1).collect();
            }
            println!("  stage table: {k} blocks, target {:4}: {:9} seeds, {:9} states  [{:.1}s]", 1u32 << t, nseed, count(&sly), t0.elapsed().as_secs_f64());
        }
    }
    let pol1 = cand.iter().map(|l| l.iter().map(|&c| first_bit(c)).collect()).collect();
    (pol0, pol1, cand)
}

/// Forward propagation of the state distribution under a policy (pi = 4: the game ends there).
/// A state that fails `keep` absorbs its mass (it stays in p for that state: probability of first arrival).
/// Returns (visit probability per state, P(win), absorbed mass).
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
                    p2[find(&ly[l + 1], canon(a | 1 << (4 * j)))] += 0.9 * q / n;
                    p4[find(&ly[l + 2], canon(a | 2 << (4 * j)))] += 0.1 * q / n;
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

fn e2(t0: Instant, emin: u8, nmax: usize) {
    let ly = enumerate(seeds0(), 9);
    println!("E2 real game stopped at 512: {} canonical states; blocks need tile >= {}, at most {} blocks", count(&ly), 1u32 << emin, nmax);
    let (pol0, pol1, _) = stage_policy(&ly, emin, nmax, t0);
    for t in [9u8, 8] {
        let opt = solve(&ly, t, |_, _| true, None);
        let players: [(&str, &[Vec<u8>]); 3] = [("optimal", &opt.pi), ("stage-wise", &pol0), ("stage-wise, ties by coarser stages", &pol1)];
        println!("E2 T={}: death probability by band of tile sum (band k = sums 64k to 64k+63)", 1u32 << t);
        for (name, pi) in players {
            let val = start_val(&ly, &solve(&ly, t, |_, _| true, Some(pi)).v);
            let (p, win, _) = fwd(&ly, pi, t, |_, _, _| true);
            let d = death_bands(&ly, pi, &p, t);
            println!("E2 T={} {name}: P(reach T) = {:.6}   (forward check: win {:.6} + death {:.6})", 1u32 << t, val, win, d.iter().sum::<f64>());
            println!("   deaths: {}", d.iter().map(|x| format!("{x:.6}")).collect::<Vec<_>>().join(" "));
        }
        println!("  [{:.1}s]", t0.elapsed().as_secs_f64());
    }
}

const CORN: [usize; 4] = [0, 2, 6, 8];
const NBR: [[usize; 2]; 4] = [[1, 3], [1, 5], [3, 7], [5, 7]];
/// A tile of the largest value is on a corner.
fn on_corner(b: u64) -> bool { let m = maxe(b); CORN.iter().any(|&c| cell(b, c) == m) }
/// Second largest tile value (equal to the largest if the largest is there twice).
fn second(b: u64) -> u8 { top(b)[1].0 }
/// Some corner holds the largest tile and a cell next to that corner holds the second largest.
fn two_on_edge(b: u64) -> bool {
    let (m, s) = (maxe(b), second(b));
    (0..4).any(|k| cell(b, CORN[k]) == m && NBR[k].iter().any(|&j| cell(b, j) == s))
}
/// Freezing condition on a board: 0 = not active, 1 = holds, 2 = broken.
/// level 1: largest tile (when >= 64) on a corner. level 2: also second largest (when >= 32) next to it.
fn frozen(b: u64, level: u8) -> u8 {
    if maxe(b) < 6 { return 0; }
    if !on_corner(b) { return 2; }
    if level >= 2 && second(b) >= 5 && !two_on_edge(b) { return 2; }
    1
}

fn e3(t0: Instant) {
    let ly = enumerate(seeds0(), 9);
    let opt = start_val(&ly, &solve(&ly, 9, |_, _| true, None).v);
    println!("E3 T=512 optimum without restriction: {:.6}", opt);
    for level in [1u8, 2] {
        // strict: no move may lead to a board where the condition is broken
        let strict = start_val(&ly, &solve(&ly, 9, |_, a| frozen(a, level) != 2, None).v);
        // soft: a move may not break the condition when it holds before the move
        let soft = start_val(&ly, &solve(&ly, 9, |b, a| !(frozen(b, level) == 1 && frozen(a, level) == 2), None).v);
        println!("E3 level {level}: strict {:.6} (loss {:.6})   soft {:.6} (loss {:.6})  [{:.1}s]", strict, opt - strict, soft, opt - soft, t0.elapsed().as_secs_f64());
    }
}

/// E6: optimal for 256 until a 256 exists, then optimal for 512.
fn e6(t0: Instant) {
    let ly = enumerate(seeds0(), 9);
    let s512 = solve(&ly, 9, |_, _| true, None);
    let s256 = solve(&ly, 8, |_, _| true, None);
    let mix: Vec<Vec<u8>> = (0..ly.len()).map(|l| (0..ly[l].len()).map(|i| if maxe(ly[l][i]) >= 8 { s512.pi[l][i] } else { s256.pi[l][i] }).collect()).collect();
    let v = start_val(&ly, &solve(&ly, 9, |_, _| true, Some(&mix)).v);
    let o = start_val(&ly, &s512.v);
    println!("E6 T=512: optimal {:.6}; optimal-for-256 then optimal-for-512 {:.6}; loss {:.6}  [{:.1}s]", o, v, o - v, t0.elapsed().as_secs_f64());
    // same player, but ties of the 256 policy broken by the 512 value
    let (mut cnt, mut tot) = (0usize, 0usize);
    let mix2: Vec<Vec<u8>> = (0..NL).map(|l| (0..ly[l].len()).map(|i| {
        let b = ly[l][i];
        if maxe(b) >= 8 || s256.pi[l][i] == 4 { return s512.pi[l][i]; }
        let mut best = (-1.0, -1.0, 4u8);
        for m in 0..4u8 {
            let a = mv(b, m);
            if a == b { continue; }
            let x8 = if has_nib(a, 8) { 1.0 } else { aval(a, &ly[l + 1], &s256.v[l + 1], &ly[l + 2], &s256.v[l + 2]) };
            let x9 = aval(a, &ly[l + 1], &s512.v[l + 1], &ly[l + 2], &s512.v[l + 2]);
            if x8 > best.0 + 1e-12 || (x8 >= best.0 - 1e-12 && x9 > best.1) { best = (x8.max(best.0), x9, m); }
        }
        tot += 1;
        if best.2 != s512.pi[l][i] { cnt += 1; }
        best.2
    }).collect()).chain((NL..ly.len()).map(|_| Vec::new())).collect();
    let v2 = start_val(&ly, &solve(&ly, 9, |_, _| true, Some(&mix2)).v);
    println!("E6 T=512: same with ties of the 256 policy broken by the 512 value: {:.6}; loss {:.6}; differs from the 512 policy on {} of {} states below 256  [{:.1}s]", v2, o - v2, cnt, tot, t0.elapsed().as_secs_f64());
}

const ADJ: [(usize, usize); 12] = [(0, 1), (1, 2), (3, 4), (4, 5), (6, 7), (7, 8), (0, 3), (3, 6), (1, 4), (4, 7), (2, 5), (5, 8)];
/// The largest tile and the second largest tile are on neighbouring cells.
fn two_adjacent(b: u64) -> bool {
    let (m, s) = (maxe(b), second(b));
    ADJ.iter().any(|&(i, j)| (cell(b, i) == m && cell(b, j) == s) || (cell(b, i) == s && cell(b, j) == m))
}

fn e45(t0: Instant) {
    let ly = enumerate(seeds0(), 9);
    let opt = solve(&ly, 9, |_, _| true, None);
    println!("E4 T=512, game stopped at 512, states counted up to symmetry. Optimum {:.6}", start_val(&ly, &opt.v));
    // reach flags: bit 0 = only optimal moves (all ties), bit 1 = moves within 0.01 of the best, bit 2 = all legal moves
    let mut fl: Vec<Vec<u8>> = ly.iter().map(|l| vec![0u8; l.len()]).collect();
    for (b, _) in cstarts() { let l = tsum(b) / 2; fl[l][find(&ly[l], b)] = 7; }
    for l in 0..NL {
        for i in 0..ly[l].len() {
            let f = fl[l][i];
            if f == 0 { continue; }
            let b = ly[l][i];
            let mut x = [-1.0f64; 4];
            for m in 0..4u8 {
                let a = mv(b, m);
                if a != b { x[m as usize] = if has_nib(a, 9) { 1.0 } else { aval(a, &ly[l + 1], &opt.v[l + 1], &ly[l + 2], &opt.v[l + 2]) }; }
            }
            let best = x.iter().cloned().fold(-1.0, f64::max);
            for m in 0..4u8 {
                let xm = x[m as usize];
                if xm < 0.0 { continue; }
                let g = (f & 4) | if xm >= best - 0.01 { f & 2 } else { 0 } | if xm >= best - 1e-12 { f & 1 } else { 0 };
                let a = mv(b, m);
                if g == 0 || has_nib(a, 9) { continue; }
                for j in 0..9 {
                    if cell(a, j) == 0 {
                        let (i2, i4) = (find(&ly[l + 1], canon(a | 1 << (4 * j))), find(&ly[l + 2], canon(a | 2 << (4 * j))));
                        fl[l + 1][i2] |= g;
                        fl[l + 2][i4] |= g;
                    }
                }
            }
        }
    }
    for (bit, name) in [(1u8, "only optimal moves (all ties)"), (2, "moves within 0.01 of the best"), (4, "all legal moves")] {
        let n: usize = fl.iter().map(|l| l.iter().filter(|&&f| f & bit != 0).count()).sum();
        println!("E4 states reachable with {name}: {n}");
    }
    println!("  [{:.1}s]", t0.elapsed().as_secs_f64());
    drop(fl);
    // exact visit probabilities of the optimal player (ties: first of L,R,U,D)
    let (p, win, _) = fwd(&ly, &opt.pi, 9, |_, _, _| true);
    let npos: usize = p.iter().map(|l| l.iter().filter(|&&q| q > 0.0).count()).sum();
    println!("E4 optimal player (one move per state): {npos} states with visit probability > 0, P(win) {win:.6}");
    for th in [1e-4, 1e-6, 1e-8, 1e-10] {
        let n: usize = p.iter().map(|l| l.iter().filter(|&&q| q > th).count()).sum();
        let (_, w, d) = fwd(&ly, &opt.pi, 9, |l, i, _| p[l][i] > th);
        println!("E4 visit probability > {th:e}: {n:9} states; P(game leaves the set) = {d:.6}; P(win inside the set) = {w:.6}");
    }
    println!("  [{:.1}s]", t0.elapsed().as_secs_f64());
    // E5: what the optimal player does with the large tiles, by band of tile sum
    println!("E5 T=512 optimal player, weighted by visit probability, states where a move is played");
    println!("E5 band(sum)   moves/game  largest on corner  two largest adjacent  off-corner moves per 1000");
    let mut st = vec![[0.0f64; 4]; 9];
    for l in 0..NL {
        for i in 0..ly[l].len() {
            let (q, m, b) = (p[l][i], opt.pi[l][i], ly[l][i]);
            if q == 0.0 || m == 4 { continue; }
            let r = &mut st[(l / 32).min(8)];
            let c = on_corner(b);
            r[0] += q;
            if c { r[1] += q; }
            if two_adjacent(b) { r[2] += q; }
            if c && !on_corner(mv(b, m)) { r[3] += q; }
        }
    }
    let mut tot = [0.0f64; 4];
    for (k, r) in st.iter().enumerate() {
        for j in 0..4 { tot[j] += r[j]; }
        if r[0] > 0.0 { println!("E5 {:4}-{:<4}  {:10.4}  {:17.6}  {:20.6}  {:25.4}", 64 * k, 64 * k + 63, r[0], r[1] / r[0], r[2] / r[0], 1000.0 * r[3] / r[0]); }
    }
    println!("E5 all        {:10.4}  {:17.6}  {:20.6}  {:25.4}", tot[0], tot[1] / tot[0], tot[2] / tot[0], 1000.0 * tot[3] / tot[0]);
    // the most visited state of a few layers (rows of the board, tile values)
    for sum in [100usize, 160, 200, 232, 300, 360, 420, 480] {
        let l = sum / 2;
        let (mut bi, mut bq, mut tq) = (0, -1.0, 0.0);
        for i in 0..ly[l].len() { tq += p[l][i]; if p[l][i] > bq { bq = p[l][i]; bi = i; } }
        let b = ly[l][bi];
        let t: Vec<String> = (0..9).map(|i| if cell(b, i) == 0 { "0".to_string() } else { (1u32 << cell(b, i)).to_string() }).collect();
        println!("E5 sum {sum}: most visited state [{} | {} | {}] p = {:.5} of layer total {:.5}, two largest adjacent: {}", t[0..3].join(" "), t[3..6].join(" "), t[6..9].join(" "), bq, tq, two_adjacent(b));
    }
    println!("  [{:.1}s]", t0.elapsed().as_secs_f64());
}

/// Last stage with n blocks for the target tile 2^tt: the board holds the tiles T/2, T/4, ..., T/2^n once each
/// and every other tile is smaller than T/2^n. Returns the board with those n tiles masked.
fn last_stage(b: u64, tt: u8, n: usize) -> Option<u64> {
    let t = top(b);
    for j in 0..n { if t[j].0 != tt - 1 - j as u8 { return None; } }
    if t[n].0 >= tt - n as u8 { return None; }
    let mut mb = b;
    for j in 0..n { mb |= 15u64 << (4 * t[j].1); }
    Some(mb)
}
/// Blocks of a board as a picture, rows separated by '|'.
fn lay_str(b: u64) -> String {
    (0..3).map(|r| (0..3).map(|c| if cell(b, 3 * r + c) == 15 { 'X' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("|")
}
fn blocks_only(b: u64) -> u64 { (0..9).fold(0u64, |x, j| if cell(b, j) == 15 { x | 15 << (4 * j) } else { x }) }

/// F2, F3: stage values over the real boards where the optimal player begins the last stage.
fn f2(ly: &[Vec<u64>], opt: &Sol, tt: u8, n: usize, vopt: f64, sly: &[Vec<u64>], sv: &[Vec<f64>], clean: &dyn Fn(u64) -> f64) {
    // boards of the stage absorb: p there = probability that this board is the first board of the stage
    let (parr, bypass, a) = fwd(ly, &opt.pi, tt, |l, i, _| last_stage(ly[l][i], tt, n).is_none());
    let (mut ms, mut mt, mut cnt, mut fsum) = (0.0f64, 0.0f64, 0usize, 0.0f64);
    let mut sq: Vec<(f64, f64)> = Vec::new();
    let (mut slo, mut shi, mut tlo, mut thi) = (2.0f64, -1.0f64, 2.0f64, -1.0f64);
    let mut lays: std::collections::HashMap<u64, f64> = std::collections::HashMap::new();
    for l in 0..NL {
        for i in 0..ly[l].len() {
            let q = parr[l][i];
            if q == 0.0 { continue; }
            let mb = match last_stage(ly[l][i], tt, n) { Some(x) => x, None => continue };
            let sl = tsum(mb) / 2;
            let s = sv[sl][find(&sly[sl], canon(mb))];
            let v = opt.v[l][i];
            ms += q * s;
            mt += q * v;
            cnt += 1;
            fsum += q * tsum(mb) as f64;
            sq.push((s, q));
            slo = slo.min(s); shi = shi.max(s); tlo = tlo.min(v); thi = thi.max(v);
            *lays.entry(canon(blocks_only(mb))).or_insert(0.0) += q;
        }
    }
    let p = 1u32 << tt;
    if cnt == 0 { println!("F2 T={p} n={n}: the optimal player never begins this stage"); return; }
    let (&bl, &bq) = lays.iter().max_by(|x, y| x.1.partial_cmp(y.1).unwrap()).unwrap();
    println!("F1 T={p} n={n}: most frequent layout at the stage start {} (share {:.6} of arrivals), clean start value {:.6}", lay_str(bl), bq / a, clean(bl));
    println!("F2 T={p} n={n}: P(optimal play reaches the stage start) = {:.6}; {} arrival boards", a, cnt);
    println!("F2 T={p} n={n}: stage value over arrivals: mean {:.6} min {:.6} max {:.6}; true value V*: mean {:.6} min {:.6} max {:.6}", ms / a, slo, shi, mt / a, tlo, thi);
    // weighted quantiles of the stage value over the arrival boards
    sq.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let quant = |f: f64| { let mut c = 0.0; for &(s, q) in &sq { c += q; if c >= f * a { return s; } } 1.0 };
    println!("F2 T={p} n={n}: stage value over arrivals, quantiles 5% {:.6} 25% {:.6} 50% {:.6} 75% {:.6} 95% {:.6}; mean sum of the free tiles at arrival {:.2}",
        quant(0.05), quant(0.25), quant(0.5), quant(0.75), quant(0.95), fsum / a);
    println!("F3 T={p} n={n}: P(reach stage) x mean stage value = {:.6}; true optimum {:.6}; difference {:+.6}", ms, vopt, ms - vopt);
    println!("F3 T={p} n={n}: check: P(reach stage) x mean V* = {:.6}, plus wins that never pass the stage start {:.6}, sum {:.6}", mt, bypass, mt + bypass);
}

/// F: the claim "optimum = value of the clean start of the last stage in the anonymous-block table".
fn f(t0: Instant, tt: u8) {
    let ly = enumerate(seeds0(), tt);
    let opt = solve(&ly, tt, |_, _| true, None);
    let vopt = start_val(&ly, &opt.v);
    println!("F T={}: true optimum {:.6}, {} states  [{:.1}s]", 1u32 << tt, vopt, count(&ly), t0.elapsed().as_secs_f64());
    for n in 1..=4usize {
        let te = tt - n as u8;
        // all layouts of n blocks, and the stage table from the clean starts and from all real boards of the stage
        let lay: Vec<u64> = (0u32..512).filter(|m| m.count_ones() as usize == n)
            .map(|m| (0..9).fold(0u64, |b, i| if m >> i & 1 == 1 { b | 15 << (4 * i) } else { b })).collect();
        let mut seeds: Vec<u64> = ly.par_iter().flat_map_iter(|l| l.iter().filter_map(|&b| last_stage(b, tt, n))).collect();
        let nreal = seeds.len();
        for &bb in &lay { for i in 0..9 { if cell(bb, i) == 0 { seeds.push(bb | 1 << (4 * i)); seeds.push(bb | 2 << (4 * i)); } } }
        let sly = enumerate(seeds, te);
        let sv = solve(&sly, te, |_, _| true, None).v;
        // clean start: only the blocks, then one fresh tile (mean over its cell and its value)
        let clean = |bb: u64| aval(bb, &sly[1], &sv[1], &sly[2], &sv[2]);
        let mut cl: Vec<(f64, u64)> = lay.iter().map(|&bb| (clean(bb), canon(bb))).collect();
        cl.sort_by(|a, b| b.partial_cmp(a).unwrap());
        cl.dedup_by(|a, b| a.1 == b.1);
        println!("F1 T={} n={n} blocks {}..{}, target {}: stage table {} states ({} real boards of the stage)  [{:.1}s]",
            1u32 << tt, 1u32 << (tt - 1), 1u32 << te, 1u32 << te, count(&sly), nreal, t0.elapsed().as_secs_f64());
        println!("F1 T={} n={n}: clean start, best layout {} value {:.6}; worst layout {} value {:.6}; {} layouts up to symmetry",
            1u32 << tt, lay_str(cl[0].1), cl[0].0, lay_str(cl[cl.len() - 1].1), cl[cl.len() - 1].0, cl.len());
        println!("F1 T={} n={n}: all layouts: {}", 1u32 << tt, cl.iter().map(|x| format!("{} {:.6}", lay_str(x.1), x.0)).collect::<Vec<_>>().join(", "));
        f2(&ly, &opt, tt, n, vopt, &sly, &sv, &clean);
    }
}


/// e7 (Lean 2026-11-27): the squeeze of the 3x3 game to 512 with k large tiles (256, 128, ... down to 2^(9-k), each once): the region
/// is every state with the 256 and tile sum >= the chain's sum. Below the region all arms play the optimum, so they share the entries.
/// In the region: (O) the optimum; (C) a named-tile table on a cut list of arrangements (tiles >= 2^(9-k) with their values, up to
/// symmetry), the arrangements optimal play visits in the region, by coverage of its visit mass; a move out of the list is worth 0
/// (as sq8y); the table's move where it has a positive value, the optimum elsewhere; (G) the record's chain: anonymous blocks, stage goal
/// = the next tile, most blocks first (lab33 stage-wise play, blocks need tile >= 16, at most 6), ties three ways: first move, coarser
/// stages, the optimum's values. Reported per k: entry mass, P(512 | entry) of each arm, gap against the optimum.
fn arr7(b: u64, emin: u8) -> u64 { let mut m = 0u64; for i in 0..9 { let c = cell(b, i); if c >= emin { m |= (c as u64) << (4 * i); } } canon(m) }
fn e7(t0: Instant) {
    let ly = enumerate(seeds0(), 9);
    let opt = solve(&ly, 9, |_, _| true, None); let p_opt = start_val(&ly, &opt.v);
    println!("E7 3x3 to 512: {} states, optimal P(512) from the start {:.6}  [{:.1}s]", count(&ly), p_opt, t0.elapsed().as_secs_f64());
    let (spol0, spol1, cand) = stage_policy(&ly, 4, 6, t0);
    let mval = |l: usize, b: u64, m: u8| -> f64 { let a = mv(b, m); if a == b { -1.0 } else if has_nib(a, 9) { 1.0 } else { aval(a, &ly[l + 1], &opt.v[l + 1], &ly[l + 2], &opt.v[l + 2]) } };
    let spol2: Vec<Vec<u8>> = (0..ly.len()).map(|l| if l >= NL { vec![4u8; ly[l].len()] } else { ly[l].par_iter().enumerate().map(|(i, &b)| { let c = cand[l][i]; if c == 0 { return 4u8; }
        let mut best = (-2.0f64, 4u8); for m in 0..4u8 { if c >> m & 1 == 1 { let x = mval(l, b, m); if x > best.0 { best = (x, m); } } } best.1 }).collect() }).collect();
    let (pfull, _, _) = fwd(&ly, &opt.pi, 9, |_, _, _| true);
    for k in [3usize, 4, 5] {
        let emin = (9 - k) as u8; let s0: usize = (emin..=8).map(|e| 1usize << e).sum();
        let inr = |b: u64| maxe(b) == 8 && tsum(b) >= s0;
        let (pe, _, ent) = fwd(&ly, &opt.pi, 9, |l, i, _| !inr(ly[l][i]));
        let cond = |v: &[Vec<f64>]| -> f64 { let mut s = 0.0; for l in 0..ly.len().min(pe.len()) { for i in 0..ly[l].len() { if pe[l][i] > 0.0 && inr(ly[l][i]) { s += pe[l][i] * v[l][i]; } } } s / ent };
        let o_c = cond(&opt.v);
        println!("E7 k={k} (chain 256 to {}, region from tile sum {s0}, {} free cells at the chain): entry mass {ent:.6}, optimum P(512 | entry) {o_c:.6}", 1u32 << emin, 9 - k);
        let mut am: std::collections::HashMap<u64, f64> = std::collections::HashMap::new();
        for l in 0..ly.len() { for i in 0..ly[l].len() { let b = ly[l][i]; if pfull[l][i] > 0.0 && inr(b) { *am.entry(arr7(b, emin)).or_insert(0.0) += pfull[l][i]; } } }
        let mut av: Vec<(u64, f64)> = am.into_iter().collect(); av.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap()); let tot: f64 = av.iter().map(|x| x.1).sum();
        for q in [0.9, 0.99, 0.999, 1.0] {
            let mut acc = 0.0; let mut list: Vec<u64> = Vec::new(); for &(a, m) in &av { if acc >= q * tot - 1e-15 && q < 1.0 { break; } list.push(a); acc += m; }
            list.sort_unstable(); let inl = |b: u64| list.binary_search(&arr7(b, emin)).is_ok();
            let rs = solve(&ly, 9, |b, a| !inr(b) || has_nib(a, 9) || inl(a), None);
            let mix: Vec<Vec<u8>> = (0..ly.len()).map(|l| ly[l].iter().enumerate().map(|(i, &b)| if inr(b) && inl(b) && rs.v[l][i] > 0.0 { rs.pi[l][i] } else { opt.pi[l][i] }).collect()).collect();
            let pv = solve(&ly, 9, |_, _| true, Some(&mix)).v; let c_play = cond(&pv); let c_own = cond(&rs.v);
            println!("  C named cut list, coverage {q}: {} of {} arrangements; table's own value {c_own:.6}; played {c_play:.6}; gap {:+.3} points  [{:.1}s]", list.len(), av.len(), 100.0 * (c_play - o_c), t0.elapsed().as_secs_f64());
        }
        // C2: the list comes from a formation-keeping player (the optimum restricted to moves that keep the 256 in a corner inside the
        // region), as our lists come from our own play; with and without a one-move ring (the arrangements of every move of a listed state).
        let corner = |b: u64| { let m = maxe(b); [0usize, 2, 6, 8].iter().any(|&c| cell(b, c) == m) };
        let kp = solve(&ly, 9, |b, a| !inr(b) || has_nib(a, 9) || corner(a), None);
        let kpol: Vec<Vec<u8>> = (0..ly.len()).map(|l| ly[l].iter().enumerate().map(|(i, _)| if kp.pi[l][i] != 4 { kp.pi[l][i] } else { opt.pi[l][i] }).collect()).collect();
        let (pk, _, _) = fwd(&ly, &kpol, 9, |_, _, _| true); let (pek, _, entk) = fwd(&ly, &kpol, 9, |l, i, _| !inr(ly[l][i]));
        let mut kpv = 0.0; for l in 0..ly.len() { for i in 0..ly[l].len() { if pek[l][i] > 0.0 && inr(ly[l][i]) { kpv += pek[l][i] * kp.v[l][i]; } } }
        println!("  corner-keeping player: P(512 | its entry) {:.6} (entry mass {entk:.6}); on the optimum's entries {:.6}", kpv / entk, cond(&kp.v));
        let mut km: std::collections::HashMap<u64, f64> = std::collections::HashMap::new();
        for l in 0..ly.len() { for i in 0..ly[l].len() { let b = ly[l][i]; if pk[l][i] > 0.0 && inr(b) { *km.entry(arr7(b, emin)).or_insert(0.0) += pk[l][i]; } } }
        let mut kv: Vec<(u64, f64)> = km.into_iter().collect(); kv.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap()); let ktot: f64 = kv.iter().map(|x| x.1).sum();
        for q in [0.99, 0.999, 1.0] { for ring in [false, true] {
            let mut acc = 0.0; let mut list: Vec<u64> = Vec::new(); for &(a, m) in &kv { if acc >= q * ktot - 1e-15 && q < 1.0 { break; } list.push(a); acc += m; }
            list.sort_unstable();
            if ring { let mut add: Vec<u64> = Vec::new(); for l in 0..ly.len() { for &b in &ly[l] { if inr(b) && list.binary_search(&arr7(b, emin)).is_ok() { for m in 0..4u8 { let a = mv(b, m); if a != b { add.push(arr7(a, emin)); } } } } }
                list.extend(add); list.sort_unstable(); list.dedup(); }
            let inl = |b: u64| list.binary_search(&arr7(b, emin)).is_ok();
            let rs = solve(&ly, 9, |b, a| !inr(b) || has_nib(a, 9) || inl(a), None);
            let mix: Vec<Vec<u8>> = (0..ly.len()).map(|l| ly[l].iter().enumerate().map(|(i, &b)| if inr(b) && inl(b) && rs.v[l][i] > 0.0 { rs.pi[l][i] } else { opt.pi[l][i] }).collect()).collect();
            let pv = solve(&ly, 9, |_, _| true, Some(&mix)).v; let c_play = cond(&pv);
            println!("  C2 list from the corner player, coverage {q}{}: {} arrangements; table's own value {:.6}; played {c_play:.6}; gap {:+.3} points", if ring { " + ring" } else { "" }, list.len(), cond(&rs.v), 100.0 * (c_play - o_c));
        } }
        for (name, sp) in [("first move", &spol0), ("coarser stages", &spol1), ("optimum's values", &spol2)] {
            let mix: Vec<Vec<u8>> = (0..ly.len()).map(|l| ly[l].iter().enumerate().map(|(i, &b)| if inr(b) && sp[l][i] != 4 { sp[l][i] } else { opt.pi[l][i] }).collect()).collect();
            let pv = solve(&ly, 9, |_, _| true, Some(&mix)).v; let g = cond(&pv);
            println!("  G record chain, ties by {name}: played {g:.6}; gap {:+.3} points", 100.0 * (g - o_c));
        }
    }
}

/// e89 (Lean 2026-11-27): (e8) the cut-list tables of e7's C2 with a weak fallback (a 1-ply player: 2 per empty cell, 3 for the largest
/// tile in a corner, 1 for the second largest beside it; a winning move first; ties by the first move) instead of the optimum.
/// (e9) where the optimum and the corner-keeping player (e7) differ below the squeeze region, weighted by the corner-keeper's visits:
/// by tile sum, by corner kept or not after each move, by the largest tile each move shifts, and what each class is worth.
fn e89(t0: Instant) {
    let ly = enumerate(seeds0(), 9);
    let opt = solve(&ly, 9, |_, _| true, None);
    let corner = |b: u64| { let m = maxe(b); [0usize, 2, 6, 8].iter().any(|&c| cell(b, c) == m) };
    let h = |a: u64| -> i32 { let t = top(a); let mut x = 2 * (0..9).filter(|&i| cell(a, i) == 0).count() as i32; if corner(a) { x += 3; }
        let (c0, c1) = (t[0].1 as i32, t[1].1 as i32); if (c0 / 3 == c1 / 3 && (c0 - c1).abs() == 1) || (c0 % 3 == c1 % 3 && (c0 - c1).abs() == 3) { x += 1; } x };
    let weak = |b: u64| -> u8 { let mut best = (i32::MIN, 4u8); for m in 0..4u8 { let a = mv(b, m); if a == b { continue; } let x = if has_nib(a, 9) { 1000 } else { h(a) }; if x > best.0 { best = (x, m); } } best.1 };
    let wpol: Vec<Vec<u8>> = ly.iter().map(|l| l.par_iter().map(|&b| weak(b)).collect()).collect();
    for k in [3usize, 4, 5] {
        let emin = (9 - k) as u8; let s0: usize = (emin..=8).map(|e| 1usize << e).sum();
        let inr = |b: u64| maxe(b) == 8 && tsum(b) >= s0;
        let (pe, _, ent) = fwd(&ly, &opt.pi, 9, |l, i, _| !inr(ly[l][i]));
        let cond = |v: &[Vec<f64>]| -> f64 { let mut s = 0.0; for l in 0..ly.len().min(pe.len()) { for i in 0..ly[l].len() { if pe[l][i] > 0.0 && inr(ly[l][i]) { s += pe[l][i] * v[l][i]; } } } s / ent };
        let o_c = cond(&opt.v);
        let mixw = |f: &dyn Fn(usize, usize, u64) -> Option<u8>| -> Vec<Vec<u8>> { (0..ly.len()).map(|l| ly[l].iter().enumerate().map(|(i, &b)| if inr(b) { f(l, i, b).unwrap_or(wpol[l][i]) } else { opt.pi[l][i] }).collect()).collect() };
        let wv = cond(&solve(&ly, 9, |_, _| true, Some(&mixw(&|_, _, _| None))).v);
        println!("E8 k={k}: optimum {o_c:.6}; weak 1-ply player alone in the region {wv:.6} ({:+.2} points)  [{:.1}s]", 100.0 * (wv - o_c), t0.elapsed().as_secs_f64());
        let kp = solve(&ly, 9, |b, a| !inr(b) || has_nib(a, 9) || corner(a), None);
        let kpol: Vec<Vec<u8>> = (0..ly.len()).map(|l| ly[l].iter().enumerate().map(|(i, _)| if kp.pi[l][i] != 4 { kp.pi[l][i] } else { opt.pi[l][i] }).collect()).collect();
        let (pk, _, _) = fwd(&ly, &kpol, 9, |_, _, _| true);
        let mut km: std::collections::HashMap<u64, f64> = std::collections::HashMap::new();
        for l in 0..ly.len() { for i in 0..ly[l].len() { let b = ly[l][i]; if pk[l][i] > 0.0 && inr(b) { *km.entry(arr7(b, emin)).or_insert(0.0) += pk[l][i]; } } }
        let mut kv: Vec<(u64, f64)> = km.into_iter().collect(); kv.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap()); let ktot: f64 = kv.iter().map(|x| x.1).sum();
        for q in [0.99, 0.999, 1.0] { for ring in [false, true] {
            let mut acc = 0.0; let mut list: Vec<u64> = Vec::new(); for &(a, m) in &kv { if acc >= q * ktot - 1e-15 && q < 1.0 { break; } list.push(a); acc += m; }
            list.sort_unstable();
            if ring { let mut add: Vec<u64> = Vec::new(); for l in 0..ly.len() { for &b in &ly[l] { if inr(b) && list.binary_search(&arr7(b, emin)).is_ok() { for m in 0..4u8 { let a = mv(b, m); if a != b { add.push(arr7(a, emin)); } } } } }
                list.extend(add); list.sort_unstable(); list.dedup(); }
            let inl = |b: u64| list.binary_search(&arr7(b, emin)).is_ok();
            let rs = solve(&ly, 9, |b, a| !inr(b) || has_nib(a, 9) || inl(a), None);
            let pv = solve(&ly, 9, |_, _| true, Some(&mixw(&|l, i, b| if inl(b) && rs.v[l][i] > 0.0 { Some(rs.pi[l][i]) } else { None }))).v; let c = cond(&pv);
            println!("  E8 table on the corner player's list, coverage {q}{}, weak fallback: {} arrangements; played {c:.6}; {:+.2} points against the optimum, {:+.2} against the weak player", if ring { " + ring" } else { "" }, list.len(), 100.0 * (c - o_c), 100.0 * (c - wv));
        } }
        // e9: divergences below the region, weighted by the corner-keeper's visit mass
        let vo = |l: usize, b: u64, m: u8| -> f64 { let a = mv(b, m); if has_nib(a, 9) { 1.0 } else { aval(a, &ly[l + 1], &opt.v[l + 1], &ly[l + 2], &opt.v[l + 2]) } };
        let vk = |l: usize, b: u64, m: u8| -> f64 { let a = mv(b, m); if has_nib(a, 9) { 1.0 } else { aval(a, &ly[l + 1], &kp.v[l + 1], &ly[l + 2], &kp.v[l + 2]) } };
        let shifted = |b: u64, a: u64| -> u8 { (0..9).filter(|&i| cell(b, i) != cell(a, i)).map(|i| cell(b, i)).max().unwrap_or(0) };
        let mut cls: std::collections::HashMap<(bool, bool, u8, u8, usize), (f64, f64, f64)> = std::collections::HashMap::new(); let (mut dm, mut tm) = (0.0, 0.0);
        for l in 0..NL { for i in 0..ly[l].len() { let b = ly[l][i]; let q = pk[l][i]; if q == 0.0 || inr(b) || maxe(b) >= 9 { continue; } tm += q;
            let (mo, mk) = (opt.pi[l][i], kpol[l][i]); if mo == mk || mo == 4 || mk == 4 { continue; } dm += q;
            let (ao, ak) = (mv(b, mo), mv(b, mk)); let key = (corner(ao), corner(ak), shifted(b, ao), shifted(b, ak), (tsum(b) / 64).min(7));
            let e = cls.entry(key).or_insert((0.0, 0.0, 0.0)); e.0 += q; e.1 += q * (vo(l, b, mo) - vo(l, b, mk)); e.2 += q * (vk(l, b, mk) - vk(l, b, mo)); } }
        let mut cv: Vec<_> = cls.into_iter().collect(); cv.sort_by(|x, y| (y.1).0.partial_cmp(&(x.1).0).unwrap());
        println!("E9 k={k}: the corner-keeper's moves below the region differ from the optimum's on visit mass {dm:.4} of {tm:.4}; classes (opt keeps the largest in a corner, keeper does, largest tile the optimum shifts, the keeper shifts, sum band of 64): mass, optimum's loss with the keeper's move, keeper's loss with the optimum's move (points per unit mass, in the region's terms)");
        for (key, (m, lo, lk)) in cv.iter().take(12) { println!("   {:?}: mass {:.4}, optimum loses {:.3} points, keeper loses {:.3} points per unit", key, m, 100.0 * lo / m, 100.0 * lk / m); }
        let (so, sk): (f64, f64) = cv.iter().fold((0.0, 0.0), |a, x| (a.0 + (x.1).1, a.1 + (x.1).2)); println!("   total weighted: optimum loses {:.4} points with the keeper's moves, keeper loses {:.4} with the optimum's  [{:.1}s]", 100.0 * so, 100.0 * sk, t0.elapsed().as_secs_f64());
    }
}
/// e9b (Lean 2026-11-27): e9 weighted by the optimum's own visits below the squeeze region (the entry move included). By the
/// performance difference identity the keeper's one-step losses with the optimum's moves sum to what the keeper loses on the
/// optimum's entries. Classes: corner held before, after the optimum's move, after the keeper's; chain length after each move
/// (steps from the largest tile to the next smaller tiles through adjacent cells, 0 to 3); the largest tile each move shifts;
/// whether the optimum's move enters the region; sum band of 64. Also the first divergence along each game.
fn e9b(t0: Instant) {
    let ly = enumerate(seeds0(), 9);
    let opt = solve(&ly, 9, |_, _| true, None);
    let corner = |b: u64| { let m = maxe(b); [0usize, 2, 6, 8].iter().any(|&c| cell(b, c) == m) };
    let adj = |c0: u8, c1: u8| (c0 / 3 == c1 / 3 && (c0 as i32 - c1 as i32).abs() == 1) || (c0 % 3 == c1 % 3 && (c0 as i32 - c1 as i32).abs() == 3);
    let chain = |a: u64| -> u8 { let t = top(a); let mut n = 0u8; for i in 0..3 { if t[i + 1].0 == 0 || t[i + 1].0 >= t[i].0 || !adj(t[i].1, t[i + 1].1) { break; } n += 1; } n };
    let shifted = |b: u64, a: u64| -> u8 { (0..9).filter(|&i| cell(b, i) != cell(a, i)).map(|i| cell(b, i)).max().unwrap_or(0) };
    for k in [3usize, 4, 5] {
        let emin = (9 - k) as u8; let s0: usize = (emin..=8).map(|e| 1usize << e).sum();
        let inr = |b: u64| maxe(b) == 8 && tsum(b) >= s0;
        let kp = solve(&ly, 9, |b, a| !inr(b) || has_nib(a, 9) || corner(a), None);
        let kpol: Vec<Vec<u8>> = (0..ly.len()).map(|l| ly[l].iter().enumerate().map(|(i, _)| if kp.pi[l][i] != 4 { kp.pi[l][i] } else { opt.pi[l][i] }).collect()).collect();
        let (po, _, ent) = fwd(&ly, &opt.pi, 9, |l, i, _| !inr(ly[l][i]));
        let (mut kc, mut oc) = (0.0, 0.0); for l in 0..ly.len().min(po.len()) { for i in 0..ly[l].len() { if po[l][i] > 0.0 && inr(ly[l][i]) { kc += po[l][i] * kp.v[l][i]; oc += po[l][i] * opt.v[l][i]; } } }
        let (pf, _, _) = fwd(&ly, &opt.pi, 9, |l, i, _| !inr(ly[l][i]) && (opt.pi[l][i] == kpol[l][i] || opt.pi[l][i] == 4 || kpol[l][i] == 4));
        let vo = |l: usize, b: u64, m: u8| -> f64 { let a = mv(b, m); if has_nib(a, 9) { 1.0 } else { aval(a, &ly[l + 1], &opt.v[l + 1], &ly[l + 2], &opt.v[l + 2]) } };
        let vk = |l: usize, b: u64, m: u8| -> f64 { let a = mv(b, m); if has_nib(a, 9) { 1.0 } else { aval(a, &ly[l + 1], &kp.v[l + 1], &ly[l + 2], &kp.v[l + 2]) } };
        type K = (bool, bool, bool, u8, u8, u8, u8, bool, usize);
        let mut cls: std::collections::HashMap<K, (f64, f64, f64, f64)> = std::collections::HashMap::new(); let (mut dm, mut tm, mut fm) = (0.0, 0.0, 0.0);
        for l in 0..NL { for i in 0..ly[l].len() { let b = ly[l][i]; let q = po[l][i]; if q == 0.0 || inr(b) || maxe(b) >= 9 { continue; } tm += q;
            let (mo, mk) = (opt.pi[l][i], kpol[l][i]); if mo == mk || mo == 4 || mk == 4 { continue; } dm += q;
            let qf = if pf[l][i] > 0.0 { pf[l][i] } else { 0.0 }; fm += qf;
            let (ao, ak) = (mv(b, mo), mv(b, mk));
            let key: K = (corner(b), corner(ao), corner(ak), chain(ao), chain(ak), shifted(b, ao), shifted(b, ak), maxe(ao) == 8 && tsum(b) + 2 >= s0, (tsum(b) / 64).min(7));
            let e = cls.entry(key).or_insert((0.0, 0.0, 0.0, 0.0)); e.0 += q; e.1 += q * (vk(l, b, mk) - vk(l, b, mo)); e.2 += q * (vo(l, b, mo) - vo(l, b, mk)); e.3 += qf; } }
        let mut cv: Vec<_> = cls.into_iter().collect(); cv.sort_by(|x, y| (y.1).1.partial_cmp(&(x.1).1).unwrap());
        let (sk, so): (f64, f64) = cv.iter().fold((0.0, 0.0), |a, x| (a.0 + (x.1).1, a.1 + (x.1).2));
        println!("E9b k={k}: optimum's entry mass {ent:.6}; on them the keeper's value {:.6} against the optimum's {:.6}; the identity's check: {:.3} points of game value", kc / ent, oc / ent, 100.0 * (oc - kc));
        println!("   divergence mass {dm:.4} of {tm:.4} visits below the region; first divergences {fm:.4} per game; keeper's summed loss with the optimum's moves {:.3} points, optimum's summed gain over the keeper's moves {:.4} points  [{:.1}s]", 100.0 * sk, 100.0 * so, t0.elapsed().as_secs_f64());
        println!("   classes by the keeper's loss (corner before, corner after opt, after keeper, chain after opt, after keeper, largest shifted by opt, by keeper, opt enters region, sum band): mass, first-divergence mass, keeper's loss, optimum's gain (points, summed)");
        for (key, (m, lk, lo, mf)) in cv.iter().take(16) { println!("   {:?}: mass {:.4}, first {:.4}, keeper loses {:.3}, optimum gains {:.4}", key, m, mf, 100.0 * lk, 100.0 * lo); }
        let mut agg: std::collections::HashMap<(bool, bool, bool), (f64, f64, f64)> = std::collections::HashMap::new();
        for (key, (m, lk, lo, _)) in &cv { let e = agg.entry((key.0, key.1, key.2)).or_insert((0.0, 0.0, 0.0)); e.0 += m; e.1 += lk; e.2 += lo; }
        let mut av: Vec<_> = agg.into_iter().collect(); av.sort_by(|x, y| (y.1).1.partial_cmp(&(x.1).1).unwrap());
        for (key, (m, lk, lo)) in av { println!("   corner (before, opt, keeper) {:?}: mass {:.4}, keeper loses {:.3}, optimum gains {:.4}", key, m, 100.0 * lk, 100.0 * lo); }
        let mut ag2: std::collections::HashMap<(u8, u8), (f64, f64, f64)> = std::collections::HashMap::new();
        for (key, (m, lk, lo, _)) in &cv { let e = ag2.entry((key.3, key.4)).or_insert((0.0, 0.0, 0.0)); e.0 += m; e.1 += lk; e.2 += lo; }
        let mut a2: Vec<_> = ag2.into_iter().collect(); a2.sort_by(|x, y| (y.1).1.partial_cmp(&(x.1).1).unwrap());
        for (key, (m, lk, lo)) in a2 { println!("   chain (opt, keeper) {:?}: mass {:.4}, keeper loses {:.3}, optimum gains {:.4}", key, m, 100.0 * lk, 100.0 * lo); }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("count");
    let t0 = Instant::now();
    match cmd {
        "count" => {
            for t in [11u8, 10, 9, 8, 7] {
                let ly = enumerate(starts().into_iter().map(|x| x.0).collect(), t);
                println!("stop at 2^{t}: {} states, largest layer {}  [{:.1}s]", count(&ly), ly.iter().map(|l| l.len()).max().unwrap(), t0.elapsed().as_secs_f64());
            }
        }
        "e1" => e1(t0),
        "e2" => {
            let emin = args.get(2).map(|s| s.parse().unwrap()).unwrap_or(4);
            let nmax = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(6);
            e2(t0, emin, nmax)
        }
        "e3" => e3(t0),
        "e7" => e7(t0),
        "e89" => e89(t0),
        "e9b" => e9b(t0),
        "e6" => e6(t0),
        "e4" | "e5" | "e45" => e45(t0),
        "f" => f(t0, args.get(2).map(|s| s.parse().unwrap()).unwrap_or(9)),
        _ => eprintln!("unknown command {cmd}"),
    }
}
