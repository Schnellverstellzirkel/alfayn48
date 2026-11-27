//! techcov TABLE START LEN TRACE... (techniques agent A, 2026-11-21): coverage of a masked table (--umask) on real play. For every game
//! of the traces (luck --trace --tracex format), the boards to move with a 16384 and a tile sum in [START, START + LEN): the share the
//! table advises on, at the arrival board (the first one) and over the whole stretch.
use g2048::{board::*, blku::UMask};
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let um = UMask::open(&a[1]); let t = Tables::new(); let st: u64 = a[2].parse().unwrap(); let ln: u64 = a[3].parse().unwrap();
    let (mut arr, mut arrc, mut n, mut nc) = (0u64, 0u64, 0u64, 0u64); let mut g = [[0u64; 2]; 2];
    for f in &a[4..] {
        let d: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut i = 0; let mut first = true; let mut unc = false;
        while i < d.len() {
            if d[i] == 0 { let won = max_exp(d[i - 1]) >= 15; if !first { g[unc as usize][won as usize] += 1; } first = true; unc = false; i += 1; continue; }
            // boards to move are at even offsets from the start of the game; the trace is b0 x0 b1 x1 ... b_last 0
            let b = d[i]; let s = tsum(b);
            if max_exp(b) == 14 && s >= st && s < st + ln { let c = um.advise(b, |dd| t.mv(b, dd).0).is_some();
                n += 1; nc += c as u64; if !c { unc = true; } if first { arr += 1; arrc += c as u64; first = false; } }
            if i + 1 < d.len() && d[i + 1] == 0 { i += 1; } else { i += 2; }
        }
    }
    println!("{} from {} for {}: arrival boards {} covered {:.1}% | all boards {} covered {:.1}%", a[1], st, ln, arr, 100.0 * arrc as f64 / arr.max(1) as f64, n, 100.0 * nc as f64 / n.max(1) as f64);
    let r = |k: usize| 100.0 * g[k][1] as f64 / (g[k][0] + g[k][1]).max(1) as f64;
    println!("  games always covered in the stretch: {} won {:.1}% | games with an uncovered board: {} won {:.1}%", g[0][0] + g[0][1], r(0), g[1][0] + g[1][1], r(1));
}
