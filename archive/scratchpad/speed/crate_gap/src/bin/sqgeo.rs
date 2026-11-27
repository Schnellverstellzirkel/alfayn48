//! Which lock geometry is best? The static obstacle game for any set of locked cells (MATH.md, "Lock geometry").
//! The locked cells hold different big tiles that never move. The other cells hold tiles below 2^G. A move is allowed
//! when it changes the board and leaves every locked cell as it is. Won when a 2^G tile is made, lost when no allowed
//! move is left. The value is the exact win probability under the best play, from one random spawn in an empty region.
//! sqgeo G MASK[,MASK...]     MASK = 16-bit hex, bit c set = cell c locked (cell c = 4 * row + column)
//! sqgeo G all K              every set of K locked cells, one per symmetry class, sorted by value
use g2048::board::*;
use rayon::prelude::*;
struct Tab(*mut f32);
unsafe impl Sync for Tab {}
fn sym_masks(m: u16) -> [u16; 8] {
    let cell = |r: usize, c: usize| 4 * r + c;
    let mut out = [0u16; 8];
    for s in 0..8 { let mut x = 0u16; for r in 0..4 { for c in 0..4 { if m >> cell(r, c) & 1 == 1 {
        let (mut r2, mut c2) = (r, c); if s & 1 != 0 { c2 = 3 - c2; } if s & 2 != 0 { r2 = 3 - r2; } if s & 4 != 0 { std::mem::swap(&mut r2, &mut c2); }
        x |= 1 << cell(r2, c2); } } } out[s] = x; }
    out
}
/// (value from an empty region, share of the one-tile starts that have an allowed move, states)
fn solve(g: usize, mask: u16, t: &Tables, par: bool) -> (f64, usize) {
    let free: Vec<usize> = (0..16).filter(|&c| mask >> c & 1 == 0).collect(); let f = free.len();
    let mut block = 0u64; let mut hi = 15u64; let mut lmask = 0u64;
    for c in 0..16 { if mask >> c & 1 == 1 { block |= hi << (4 * c); lmask |= 0xF << (4 * c); hi -= 1; } }
    let mut pw = vec![1usize; f + 1]; for k in 1..=f { pw[k] = pw[k - 1] * g; }
    let n = pw[f];
    // order of the states by falling tile sum (a spawn raises the sum, a move keeps it)
    let sum_of = |i: usize| -> u32 { let mut x = i; let mut s = 0; for _ in 0..f { let e = x % g; x /= g; if e > 0 { s += 1u32 << e; } } s };
    let smax = (f as u32) << (g - 1);
    let mut cnt = vec![0usize; smax as usize / 2 + 2];
    for i in 0..n { cnt[sum_of(i) as usize / 2 + 1] += 1; }
    for k in 1..cnt.len() { cnt[k] += cnt[k - 1]; }
    let mut order = vec![0u32; n]; let mut pos = cnt.clone();
    for i in 0..n { let s = sum_of(i) as usize / 2; order[pos[s]] = i as u32; pos[s] += 1; }
    let mut store = vec![0.0f32; n]; let tab = Tab(store.as_mut_ptr());
    let board = |i: usize| -> u64 { let mut x = i; let mut b = block; for k in 0..f { b |= ((x % g) as u64) << (4 * free[k]); x /= g; } b };
    let index = |b: u64| -> usize { let mut i = 0; for k in 0..f { i += ((b >> (4 * free[k])) & 0xF) as usize * pw[k]; } i };
    let tabr = &tab;
    let value = |i: usize| -> f32 {
        let b = board(i); let mut bv = 0.0f32;
        for d in 0..4 {
            let (y, _) = t.mv(b, d); if y == b || y & lmask != block { continue; }
            if free.iter().any(|&c| (y >> (4 * c)) & 0xF >= g as u64) { return 1.0; }
            let yi = index(y); let mut v = 0.0f64; let mut ne = 0;
            for k in 0..f { if (y >> (4 * free[k])) & 0xF == 0 { ne += 1; unsafe { v += 0.9 * *tabr.0.add(yi + pw[k]) as f64 + 0.1 * *tabr.0.add(yi + 2 * pw[k]) as f64; } } }
            let v = (v / ne as f64) as f32; if v > bv { bv = v; }
        }
        bv
    };
    for s in (0..cnt.len() - 1).rev() {
        let layer = &order[cnt[s]..cnt[s + 1]];
        if par { layer.par_iter().for_each(|&i| unsafe { *tabr.0.add(i as usize) = value(i as usize) }); }
        else { for &i in layer { unsafe { *tabr.0.add(i as usize) = value(i as usize) }; } }
    }
    let start: f64 = (0..f).map(|k| 0.9 * store[pw[k]] as f64 + 0.1 * store[2 * pw[k]] as f64).sum::<f64>() / f as f64;
    (start, n)
}
fn show(mask: u16) -> String { (0..4).map(|r| (0..4).map(|c| if mask >> (4 * r + c) & 1 == 1 { '#' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("/") }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let g: usize = a[1].parse().unwrap(); let t = Tables::new();
    if a[2] == "all" {
        let k: u32 = a[3].parse().unwrap();
        let masks: Vec<u16> = (0..=u16::MAX).filter(|m| m.count_ones() == k && sym_masks(*m).iter().all(|x| x >= m)).collect();
        eprintln!("{} classes of {k} locked cells, G = {g}", masks.len());
        let mut res: Vec<(f64, u16)> = masks.par_iter().map(|&m| (solve(g, m, &t, false).0, m)).collect();
        res.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
        for (v, m) in &res { println!("{v:.5} {m:04x} {}", show(*m)); }
    } else {
        for ms in a[2].split(',') { let m = u16::from_str_radix(ms, 16).unwrap(); let t0 = std::time::Instant::now(); let (v, n) = solve(g, m, &t, true);
            println!("G = {g} locked {} ({ms}): {n} states, value from an empty region {v:.5}, {:.0} s", show(m), t0.elapsed().as_secs_f64()); }
    }
}
