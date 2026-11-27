//! relcov LO HI MAXB TRACE... (techniques agent A, 2026-11-24): on boards to move with a tile sum in [LO, HI), the coverage of our
//! st tables directly, through the live rel3 relabel onto st11j, and through a general relabel (the gap shift that keeps the target):
//! for a table with parked tops P (16384, 8192, ... down to 2^(t+1)) and target 2^t, the |P| largest tiles of the board, if they are
//! distinct and all above 2^t, are renamed in order to P; the board counts when the table advises on the renamed board.
use g2048::{board::*, blku::UMask};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (lo, hi, maxb): (u64, u64, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let m = "/mnt/steamlibrary/g2048math/blk"; let t = Tables::new();
    let tabs: Vec<(&str, UMask, Vec<u64>, u64)> = vec![("st13c", UMask::open(&format!("{m}/st13c")), vec![14], 13), ("st12i", UMask::open(&format!("{m}/st12i")), vec![14, 13], 12),
        ("st11k", UMask::open(&format!("{m}/st11k")), vec![14, 13, 12], 11)];
    let st11j = UMask::open(&format!("{m}/st11j"));
    let (mut n, mut direct, mut live, mut gen, mut gapb, mut gapnew) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64); let mut per = vec![(0u64, 0u64); 3];
    'o: for f in &a[4..] { let d: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut s0 = 0; for e in 0..d.len() { if d[e] != 0 { continue; } let mut i = s0;
            while i + 1 < e { let b = d[i]; let s = g2048::blku::tile_sum(b);
                if s >= lo && s < hi { n += 1;
                    let mut big: Vec<(u64, usize)> = (0..16).filter_map(|c| { let v = (b >> (4 * c)) & 15; if v >= 11 { Some((v, c)) } else { None } }).collect(); big.sort_by(|x, y| y.cmp(x));
                    let vals: Vec<u64> = big.iter().map(|x| x.0).collect(); let gap = vals.windows(2).any(|w| w[0] > w[1] + 1) || vals.first().map_or(false, |&v| v < 14);
                    let dc = tabs.iter().any(|x| x.1.advise(b, |dd| t.mv(b, dd).0).is_some());
                    let lc = dc || (g2048::blku::rel3(b).map_or(false, |b3| st11j.advise(b3, |dd| t.mv(b3, dd).0).is_some()));
                    let mut gc = lc;
                    for (k, (_, um, p, tg)) in tabs.iter().enumerate() {
                        let mut all: Vec<(u64, usize)> = (0..16).filter_map(|c| { let v = (b >> (4 * c)) & 15; if v > *tg { Some((v, c)) } else { None } }).collect(); all.sort_by(|x, y| y.cmp(x));
                        if all.len() != p.len() || all.windows(2).any(|w| w[0].0 == w[1].0) { continue; }
                        let mut y = b; for (q, &(_, c)) in all.iter().enumerate() { y = (y & !(15u64 << (4 * c))) | (p[q] << (4 * c)); }
                        if y == b { continue; } per[k].0 += 1;
                        if um.advise(y, |dd| t.mv(y, dd).0).is_some() { per[k].1 += 1; gc = true; } }
                    direct += dc as u64; live += lc as u64; gen += gc as u64; if gap { gapb += 1; if gc && !lc { gapnew += 1; } }
                    if n >= maxb { break 'o; } }
                i += 2; }
            s0 = e + 1; } }
    let p = |x: u64| 100.0 * x as f64 / n.max(1) as f64;
    println!("relcov {lo} to {hi}: {n} boards; st tables directly {:.2}%, with the live rel3 onto st11j {:.2}%, with the general relabel {:.2}%; boards with a gap among the large tiles {:.2}%, newly covered gap boards {:.2}%", p(direct), p(live), p(gen), p(gapb), p(gapnew));
    for (k, (nm, _, _, _)) in tabs.iter().enumerate() { println!("  relabel onto {nm}: {} boards renamed, {} covered", per[k].0, per[k].1); }
}
