//! shiftx HI LO K MAXB TRACE... (techniques agent A, 2026-11-24, Lean's partial exponent shift on our real exact tables).
//! For the boards to move of the traces that table HI covers (at most MAXB boards), the image one scale down: every tile of 2^K and up
//! moves one exponent down, smaller tiles stay. Counts: images that table LO covers, and on those, how often LO's allowed moves (on the
//! image, the same direction names since the cells do not move) are inside HI's mask: all of them (LO as a rule is exact), some of them.
use g2048::{board::*, blku::UMask};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let hi = UMask::open(&a[1]); let lo = UMask::open(&a[2]); let t = Tables::new();
    let k: u64 = a[3].parse().unwrap(); let maxb: u64 = a[4].parse().unwrap();
    // SHIFT_OUT=FILE: also write every image (u64), the pool of a solve one scale down
    let mut out = std::env::var("SHIFT_OUT").ok().map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap()));
    let mut gapn = 0u64; let (mut n, mut nl, mut all, mut some, mut same, mut legaldiff) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    'outer: for f in &a[5..] {
        let d: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut s0 = 0; for e in 0..d.len() { if d[e] != 0 { continue; } let mut i = s0;
            while i + 1 < e { let b = d[i];
                if let Some(mh) = hi.advise(b, |dd| t.mv(b, dd).0) { n += 1;
                    // K = 0: Lean's gap shift. The highest level g from 1 to GMAX (env SHIFT_GMAX, default 6) with no tile on the board; every tile above g
                    // moves one level down, so no tile lands on a value already present (no false merge). Boards without such a level are skipped.
                    let kk = if k == 0 { let gm: u64 = std::env::var("SHIFT_GMAX").ok().map_or(6, |v| v.parse().unwrap());
                        let absent = |g: &u64| (0..16).all(|c| (b >> (4 * c)) & 15 != *g); let low = std::env::var("SHIFT_LOW").map_or(false, |v| v == "1");   // SHIFT_LOW=1: the lowest absent level instead
                        match (if low { (2..=gm).find(|g| absent(g)) } else { (1..=gm).rev().find(|g| absent(g)) }) { Some(g) => { gapn += 1; g + 1 }, None => { i += 2; continue; } } } else { k };
                    let mut y = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; let w = if v >= kk { v - 1 } else { v }; y |= w << (4 * c); }
                    let lb: Vec<bool> = (0..4).map(|dd| t.mv(b, dd).0 != b).collect(); let ly: Vec<bool> = (0..4).map(|dd| t.mv(y, dd).0 != y).collect();
                    if lb != ly { legaldiff += 1; }
                    if let Some(w) = out.as_mut() { use std::io::Write; w.write_all(&y.to_le_bytes()).unwrap(); }
                    if let Some(ml) = lo.advise(y, |dd| t.mv(y, dd).0) { nl += 1;
                        let inside = (0..4).filter(|&dd| ml[dd]).all(|dd| mh[dd]); let any = (0..4).any(|dd| ml[dd] && mh[dd]);
                        all += inside as u64; some += any as u64; same += (ml == mh) as u64; }
                    if n >= maxb { break 'outer; } }
                i += 2; }
            s0 = e + 1; } }
    if k == 0 { println!("gap shift: {gapn} of {n} covered boards have an absent level (the counts below are on those)"); }
    println!("shift {} -> {} at K={k}: {n} boards covered by HI, images covered by LO {nl} ({:.1}%), legal moves differ on {:.1}%; on covered images LO's moves all inside HI's mask {:.2}%, some inside {:.2}%, masks equal {:.2}%",
        a[1], a[2], 100.0 * nl as f64 / n.max(1) as f64, 100.0 * legaldiff as f64 / n.max(1) as f64, 100.0 * all as f64 / nl.max(1) as f64, 100.0 * some as f64 / nl.max(1) as f64, 100.0 * same as f64 / nl.max(1) as f64);
}
