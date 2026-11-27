//! Exact probability of making the tile 2^T on a W x H board when only some moves are allowed (MATH.md, Proposition 25).
//! reachm W H T MOVES     MOVES = letters of the allowed moves among l, r, u, d
//! A state with no allowed move that changes the board is lost. Start: two random spawns, as in the real game.
use rayon::prelude::*;
struct Tab(*mut f32);
unsafe impl Sync for Tab {}
impl Tab { #[inline(always)] fn get(&self, i: usize) -> f32 { unsafe { *self.0.add(i) } } #[inline(always)] fn set(&self, i: usize, v: f32) { unsafe { *self.0.add(i) = v } } }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (w, h, t): (usize, usize, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let n = w * h; let ns = t.pow(n as u32);
    let dirs: Vec<usize> = a[4].chars().map(|c| "lrud".find(c).unwrap()).collect();
    // lines of each direction, cells in the order the tiles move toward
    let line = |d: usize, k: usize| -> Vec<usize> { match d {
        0 => (0..w).map(|c| k * w + c).collect(), 1 => (0..w).rev().map(|c| k * w + c).collect(),
        2 => (0..h).map(|r| r * w + k).collect(), _ => (0..h).rev().map(|r| r * w + k).collect() } };
    let lines: Vec<Vec<Vec<usize>>> = (0..4).map(|d| (0..if d < 2 { h } else { w }).map(|k| line(d, k)).collect()).collect();
    let mut pw = vec![1usize; n]; for i in 1..n { pw[i] = pw[i - 1] * t; }
    // move on a cell array: Some(afterstate) if the board changes, win flag if a 2^T tile is made
    let mv = |c: &[u8], d: usize| -> Option<(Vec<u8>, bool)> {
        let mut o = c.to_vec(); let mut win = false;
        for l in &lines[d] {
            let v: Vec<u8> = l.iter().map(|&i| c[i]).filter(|&x| x != 0).collect();
            let mut res: Vec<u8> = vec![]; let mut i = 0;
            while i < v.len() { if i + 1 < v.len() && v[i] == v[i + 1] { res.push(v[i] + 1); if v[i] as usize + 1 >= t { win = true; } i += 2; } else { res.push(v[i]); i += 1; } }
            for (j, &i) in l.iter().enumerate() { o[i] = if j < res.len() { res[j] } else { 0 }; }
        }
        if o == c { None } else { Some((o, win)) } };
    let dec = |mut i: usize| -> Vec<u8> { (0..n).map(|_| { let e = (i % t) as u8; i /= t; e }).collect() };
    let enc = |c: &[u8]| -> usize { c.iter().enumerate().map(|(i, &e)| e as usize * pw[i]).sum() };
    let hs = |i: usize| -> usize { dec(i).iter().map(|&e| if e == 0 { 0 } else { 1usize << (e - 1) }).sum() };
    let smax = n << (t - 2);
    let mut cnt = vec![0usize; smax + 2];
    let sums: Vec<u32> = (0..ns).into_par_iter().map(|i| hs(i) as u32).collect();
    for &s in &sums { cnt[s as usize + 1] += 1; }
    for s in 0..=smax { cnt[s + 1] += cnt[s]; }
    let mut order = vec![0u32; ns]; { let mut pos = cnt.clone(); for (i, &s) in sums.iter().enumerate() { order[pos[s as usize]] = i as u32; pos[s as usize] += 1; } }
    drop(sums);
    let mut store = vec![0.0f32; ns]; let tab = Tab(store.as_mut_ptr());
    let val = |c: &[u8]| -> f32 {
        let mut best = 0.0f32;
        for &d in &dirs { if let Some((o, win)) = mv(c, d) {
            let v = if win { 1.0 } else { let i = enc(&o); let mut s = 0.0f64; let mut ne = 0;
                for k in 0..n { if o[k] == 0 { ne += 1; s += 0.9 * tab.get(i + pw[k]) as f64 + if t > 2 { 0.1 * tab.get(i + 2 * pw[k]) as f64 } else { 0.1 }; } }
                (s / ne as f64) as f32 };
            if v > best { best = v; } } }
        best };
    for s in (0..=smax).rev() {
        order[cnt[s]..cnt[s + 1]].par_iter().for_each(|&i| { let v = val(&dec(i as usize)); tab.set(i as usize, v); });
    }
    // start: two spawns in two different cells
    let mut p = 0.0f64;
    for i in 0..n { for j in i + 1..n { for (vi, pi) in [(1usize, 0.9), (2, 0.1)] { for (vj, pj) in [(1usize, 0.9), (2, 0.1)] {
        p += pi * pj / (n * (n - 1) / 2) as f64 * store[vi * pw[i] + vj * pw[j]] as f64; } } } }
    // share of states (with at least one empty cell) that are stuck under the allowed moves
    let stuck = (0..ns).into_par_iter().filter(|&i| { let c = dec(i); c.contains(&0) && c.iter().any(|&e| e != 0) && dirs.iter().all(|&d| mv(&c, d).is_none()) }).count();
    println!("{w}x{h}, goal {}, moves {}: P = {p:.5}   ({ns} states, {stuck} stuck states with an empty cell)", 1usize << t, a[4]);
}
