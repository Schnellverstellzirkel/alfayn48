//! techret TABLE START LEN OUT TRACE... (techniques agent A, 2026-11-21): "return to the table". On the boards to move of the traces with a
//! 16384 and a tile sum in [START, START + LEN) that the masked table does not cover, the share of the new boards (spawns weighted 0.9/0.1)
//! that the table covers after each legal move. Writes the boards where the move played returns under half of the time while another
//! legal move returns half of the time or more: board, played afterstate, best-returning afterstate, both shares (hex, hex, hex, f, f).
use g2048::{board::*, blku::UMask};
use std::io::Write;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let um = UMask::open(&a[1]); let t = Tables::new(); let st: u64 = a[2].parse().unwrap(); let ln: u64 = a[3].parse().unwrap();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&a[4]).unwrap());
    let cov = |b: u64| um.advise(b, |dd| t.mv(b, dd).0).is_some();
    let share = |x: u64| -> f64 { let e: Vec<usize> = (0..16).filter(|&i| (x >> (4 * i)) & 15 == 0).collect(); if e.is_empty() { return 0.0; }
        e.iter().map(|&i| 0.9 * cov(x | 1 << (4 * i)) as u8 as f64 + 0.1 * cov(x | 2 << (4 * i)) as u8 as f64).sum::<f64>() / e.len() as f64 };
    let (mut unc, mut cand, mut games) = (0u64, 0u64, 0u64);
    for f in &a[5..] {
        let d: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut i = 0;
        while i < d.len() {
            if d[i] == 0 { games += 1; i += 1; continue; }
            if i + 1 < d.len() && d[i + 1] == 0 { i += 1; continue; }
            let (b, x) = (d[i], d[i + 1]); let s = tsum(b);
            if max_exp(b) == 14 && s >= st && s < st + ln && !cov(b) { unc += 1;
                let sp = share(x); let mut best = (sp, x);
                for dd in 0..4 { let (y, _) = t.mv(b, dd); if y == b || y == x { continue; } let sy = share(y); if sy > best.0 { best = (sy, y); } }
                if sp < 0.5 && best.0 >= 0.5 { cand += 1; writeln!(out, "{:016x} {:016x} {:016x} {:.3} {:.3}", b, x, best.1, sp, best.0).unwrap(); } }
            i += 2;
        }
    }
    println!("{} from {} for {}: {} games, {} uncovered boards ({:.2} a game), {} where another move returns to the table and the played one does not ({:.3} a game)", a[1], st, ln, games, unc, unc as f64 / games as f64, cand, cand as f64 / games as f64);
}
