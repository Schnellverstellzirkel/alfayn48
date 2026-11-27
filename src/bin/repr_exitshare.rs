//! repr_exitshare LIST_TABLE MASK9 [WEIGHTS] (data agent 2026-11-27 17:15, Lean's check on the u8x stores, coordinator's order).
//! MASK9 = 9-byte records (u64 canonical board, u8 mask of allowed moves, bit d = move d of Tables::mv), as mask9 files hold them.
//! WEIGHTS = one f32 visit weight per record, in the same order (mask9s.py's OUT.w). LIST_TABLE = a masked table whose list decides
//! "inside" (uni8q for u8x: the same arr.bin). Per row, each allowed move is one of:
//!   won   its afterstate holds the target tile or the doubled chain (the closure's won test),
//!   stay  the afterstate's arrangement (tiles of 2^G and more on their cells) is in the list,
//!   exit  it is not (the move leaves the list; a spawn cannot bring it back, it changes no chain tile).
//! A row is an EXIT row when every allowed move exits, a MIXED row when some do, a STAY row when none does.
//! Prints the shares per board and per visit weight, in all and by tile-sum band, and the same for rows with one allowed move.
use g2048::blku::{doubled_t, tile_sum, UMask};
use g2048::board::Tables;
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let um = UMask::open(&a[1]); let t = Tables::new();
    let raw = std::fs::read(&a[2]).unwrap(); assert!(raw.len() % 9 == 0, "{}: not 9-byte records", a[2]); let n = raw.len() / 9;
    let w: Option<Vec<f32>> = a.get(3).map(|f| { let b = std::fs::read(f).unwrap(); assert!(b.len() == 4 * n, "{f}: {} weights for {n} records", b.len() / 4);
        b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect() });
    let (target, dup) = (um.t.target, um.t.dup);
    const BANDS: [(u64, u64); 5] = [(0, 31744), (31744, 32256), (32256, 32640), (32640, 32768), (32768, u64::MAX)];
    // per band: [rows, exit rows, mixed rows, rows with one allowed move, exit rows among them], then the same five weighted
    let fold = |lo: usize, hi: usize| -> [[f64; 10]; 5] { let mut acc = [[0f64; 10]; 5];
        for i in lo..hi { let r = &raw[9 * i..9 * i + 9]; let b = u64::from_le_bytes(r[0..8].try_into().unwrap()); let m = r[8];
            let (mut na, mut ne) = (0u32, 0u32);
            for d in 0..4 { if m >> d & 1 == 0 { continue; } let y = t.mv(b, d).0; na += 1;
                let won = (0..16).any(|c| (y >> (4 * c)) & 15 == target) || (dup > 0 && doubled_t(y, dup, target));
                if !won && um.t.find(y, um.t.reg_of(tile_sum(y))).is_none() { ne += 1; } }
            let s = tile_sum(b); let k = BANDS.iter().position(|&(l, h)| s >= l && s < h).unwrap(); let wt = w.as_ref().map_or(0.0, |w| w[i] as f64);
            let f = [1.0, (na > 0 && ne == na) as u32 as f64, (ne > 0 && ne < na) as u32 as f64, (na == 1) as u32 as f64, (na == 1 && ne == 1) as u32 as f64];
            for j in 0..5 { acc[k][j] += f[j]; acc[k][5 + j] += f[j] * wt; } }
        acc };
    let step = (n / 512).max(1 << 16);
    let parts: Vec<[[f64; 10]; 5]> = (0..n).step_by(step).collect::<Vec<usize>>().par_iter().map(|&lo| fold(lo, (lo + step).min(n))).collect();
    let mut tot = [[0f64; 10]; 5]; for p in &parts { for k in 0..5 { for j in 0..10 { tot[k][j] += p[k][j]; } } }
    let mut all = [0f64; 10]; for k in 0..5 { for j in 0..10 { all[j] += tot[k][j]; } }
    let line = |name: &str, x: &[f64; 10]| { if x[0] == 0.0 { return; }
        let mut s = format!("  {name}: {} rows | exit rows {:.3}% of rows, mixed {:.3}% | rows with one allowed move {:.2}%, exit among them {:.3}%", x[0] as u64, 100.0 * x[1] / x[0], 100.0 * x[2] / x[0], 100.0 * x[3] / x[0], if x[3] > 0.0 { 100.0 * x[4] / x[3] } else { 0.0 });
        if w.is_some() && x[5] > 0.0 { s += &format!(" | by visit weight: exit {:.3}%, mixed {:.3}% (weight {:.4})", 100.0 * x[6] / x[5], 100.0 * x[7] / x[5], x[5]); }
        println!("{s}"); };
    println!("exitshare {}: list of {} ({} arrangements)", a[2], a[1], um.t.fams.iter().map(|f| f.nl).sum::<usize>());
    line("all", &all);
    for (k, &(l, h)) in BANDS.iter().enumerate() { line(&if h == u64::MAX { format!("{l} and up") } else if l == 0 { format!("under {h}") } else { format!("{l}-{}", h - 1) }, &tot[k]); }
    println!("exitshare summary: exit rows {:.3}% of {} boards{}", 100.0 * all[1] / all[0].max(1.0), all[0] as u64, if w.is_some() && all[5] > 0.0 { format!(", {:.3}% by visit weight", 100.0 * all[6] / all[5]) } else { String::new() });
}
