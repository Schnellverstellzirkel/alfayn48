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
    // read in chunks of 16M records so that memory stays near 0.3 GB whatever the size of the cut
    use std::io::Read;
    let n = std::fs::metadata(&a[2]).unwrap().len() as usize / 9; assert!(std::fs::metadata(&a[2]).unwrap().len() % 9 == 0, "{}: not 9-byte records", a[2]);
    let mut fm = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(&a[2]).unwrap());
    let mut fw = a.get(3).map(|f| { assert!(std::fs::metadata(f).unwrap().len() as usize == 4 * n, "{f}: not one f32 per record"); std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(f).unwrap()) });
    let has_w = fw.is_some();
    let (target, dup) = (um.t.target, um.t.dup);
    const BANDS: [(u64, u64); 5] = [(0, 31744), (31744, 32256), (32256, 32640), (32640, 32768), (32768, u64::MAX)];
    // per band: [rows, exit rows, mixed rows, rows with one allowed move, exit rows among them], then the same five weighted
    let fold = |raw: &[u8], w: &[f32], lo: usize, hi: usize| -> [[f64; 10]; 5] { let mut acc = [[0f64; 10]; 5];
        for i in lo..hi { let r = &raw[9 * i..9 * i + 9]; let b = u64::from_le_bytes(r[0..8].try_into().unwrap()); let m = r[8];
            let (mut na, mut ne) = (0u32, 0u32);
            for d in 0..4 { if m >> d & 1 == 0 { continue; } let y = t.mv(b, d).0; na += 1;
                let won = (0..16).any(|c| (y >> (4 * c)) & 15 == target) || (dup > 0 && doubled_t(y, dup, target));
                if !won && um.t.find(y, um.t.reg_of(tile_sum(y))).is_none() { ne += 1; } }
            let s = tile_sum(b); let k = BANDS.iter().position(|&(l, h)| s >= l && s < h).unwrap(); let wt = if w.is_empty() { 0.0 } else { w[i] as f64 };
            let f = [1.0, (na > 0 && ne == na) as u32 as f64, (ne > 0 && ne < na) as u32 as f64, (na == 1) as u32 as f64, (na == 1 && ne == 1) as u32 as f64];
            for j in 0..5 { acc[k][j] += f[j]; acc[k][5 + j] += f[j] * wt; } }
        acc };
    const CH: usize = 1 << 24; let mut tot = [[0f64; 10]; 5]; let mut done = 0usize; let mut raw = vec![0u8; 9 * CH]; let mut wb = vec![0u8; 4 * CH];
    while done < n { let c = CH.min(n - done); fm.read_exact(&mut raw[..9 * c]).unwrap();
        let w: Vec<f32> = match fw.as_mut() { Some(f) => { f.read_exact(&mut wb[..4 * c]).unwrap(); wb[..4 * c].chunks_exact(4).map(|x| f32::from_le_bytes(x.try_into().unwrap())).collect() } None => Vec::new() };
        let step = (c / 256).max(1 << 14);
        let parts: Vec<[[f64; 10]; 5]> = (0..c).step_by(step).collect::<Vec<usize>>().par_iter().map(|&lo| fold(&raw, &w, lo, (lo + step).min(c))).collect();
        for p in &parts { for k in 0..5 { for j in 0..10 { tot[k][j] += p[k][j]; } } } done += c; }
    let mut all = [0f64; 10]; for k in 0..5 { for j in 0..10 { all[j] += tot[k][j]; } }
    let line = |name: &str, x: &[f64; 10]| { if x[0] == 0.0 { return; }
        let mut s = format!("  {name}: {} rows | exit rows {:.3}% of rows, mixed {:.3}% | rows with one allowed move {:.2}%, exit among them {:.3}%", x[0] as u64, 100.0 * x[1] / x[0], 100.0 * x[2] / x[0], 100.0 * x[3] / x[0], if x[3] > 0.0 { 100.0 * x[4] / x[3] } else { 0.0 });
        if has_w && x[5] > 0.0 { s += &format!(" | by visit weight: exit {:.3}%, mixed {:.3}% (weight {:.4})", 100.0 * x[6] / x[5], 100.0 * x[7] / x[5], x[5]); }
        println!("{s}"); };
    println!("exitshare {}: list of {} ({} arrangements)", a[2], a[1], um.t.fams.iter().map(|f| f.nl).sum::<usize>());
    line("all", &all);
    for (k, &(l, h)) in BANDS.iter().enumerate() { line(&if h == u64::MAX { format!("{l} and up") } else if l == 0 { format!("under {h}") } else { format!("{l}-{}", h - 1) }, &tot[k]); }
    println!("exitshare summary: exit rows {:.3}% of {} boards{}", 100.0 * all[1] / all[0].max(1.0), all[0] as u64, if has_w && all[5] > 0.0 { format!(", {:.3}% by visit weight", 100.0 * all[6] / all[5]) } else { String::new() });
}
