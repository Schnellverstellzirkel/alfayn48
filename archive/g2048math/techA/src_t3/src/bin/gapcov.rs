//! gapcov MAXB TRACE... (techniques agent A, 2026-11-24, for architecture's G2048_GAPSHIFT): the boards to move of our play that no live
//! masked table covers now (the six --umask tables of player.conf, and rel3 onto st11j from 16384 with a 16384 on the board), and whose gap
//! image (STRATEGY Update 12:20: the highest absent level h below the largest tile; every tile above h one level down) st11k, st12i or
//! st13c covers. By the largest tile of the board and by tile-sum band.
use g2048::{board::*, blku::UMask};
fn image(b: u64) -> Option<u64> { let mut lv = 0u32; let mut top = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; if v > 0 { lv |= 1 << v; top = top.max(v); } }
    let h = (1..if keep() { top - 1 } else { top }).rev().find(|&g| lv >> g & 1 == 0)?; let mut y = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; y |= (if v > h && (v < top || !keep()) { v - 1 } else { v }) << (4 * c); } if y == b { None } else { Some(y) } }
fn keep() -> bool { std::env::var("GAP_KEEPTOP").map_or(false, |v| v == "1") }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let maxb: u64 = a[1].parse().unwrap(); let m = "/mnt/steamlibrary/g2048math/blk"; let t = Tables::new();
    let live: Vec<UMask> = ["sq8y", "uni8q", "st11k", "uni6x", "st13c", "st12i"].iter().map(|n| UMask::open(&format!("{m}/{n}"))).collect(); let st11j = UMask::open(&format!("{m}/st11j"));
    let tgt = [("st11k", 2usize), ("st12i", 5), ("st13c", 4)];
    let bands = [0u64, 8192, 16384, 20480, 24576, 28672, 30720, 31744, 1 << 20];
    let mut cnt = vec![[0u64; 6]; bands.len() - 1]; let mut bytop = vec![[0u64; 3]; 16]; let mut pert = vec![vec![0u64; 7]; 8]; let mut n = 0u64;
    'o: for f in &a[2..] { let d: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut s0 = 0; for e in 0..d.len() { if d[e] != 0 { continue; } let mut i = s0;
            while i + 1 < e { let b = d[i]; let s = g2048::blku::tile_sum(b); let k = bands.windows(2).position(|w| s >= w[0] && s < w[1]).unwrap(); n += 1;
                let cov = live.iter().any(|u| u.advise(b, |dd| t.mv(b, dd).0).is_some()) || (s >= 16384 && max_exp(b) >= 14 && g2048::blku::rel3(b).map_or(false, |b3| st11j.advise(b3, |dd| t.mv(b3, dd).0).is_some()));
                cnt[k][0] += 1; if cov { cnt[k][1] += 1; } else { let top = max_exp(b) as usize; bytop[top][0] += 1;
                    if let Some(y) = image(b) { cnt[k][2] += 1; if keep() { let hit = live.iter().position(|u| u.advise(y, |dd| t.mv(y, dd).0).is_some()).or_else(|| g2048::blku::rel3(y).and_then(|b3| st11j.advise(b3, |dd| t.mv(b3, dd).0)).map(|_| 6));
                        if let Some(li) = hit { pert[k][li] += 1; let q = match li { 2 => 0, 5 => 1, 4 => 2, _ => 2 }; cnt[k][3 + q] += 1; bytop[top][1] += 1; } }
                    else { for (q, &(_, li)) in tgt.iter().enumerate() { if live[li].advise(y, |dd| t.mv(y, dd).0).is_some() { cnt[k][3 + q] += 1; bytop[top][1] += 1; break; } } } } }
                if n >= maxb { break 'o; } i += 2; }
            s0 = e + 1; } }
    println!("gapcov: {n} boards to move");
    for k in 0..bands.len() - 1 { let c = cnt[k]; println!("  tile sum {} to {}: {} boards, covered now {:.2}%, uncovered with a gap image {:.2}%, image covered by st11k {:.2}% st12i {:.2}% st13c {:.2}% (of all boards in the band)",
        bands[k], bands[k + 1] - 1, c[0], 100.0 * c[1] as f64 / c[0].max(1) as f64, 100.0 * c[2] as f64 / c[0].max(1) as f64, 100.0 * c[3] as f64 / c[0].max(1) as f64, 100.0 * c[4] as f64 / c[0].max(1) as f64, 100.0 * c[5] as f64 / c[0].max(1) as f64); }
    if keep() { let nm = ["sq8y", "uni8q", "st11k", "uni6x", "st13c", "st12i", "rel3 st11j"]; for k in 0..bands.len() - 1 { let c = cnt[k][0].max(1) as f64;
        println!("  keep-top by table, tile sum {} to {}: {}", bands[k], bands[k + 1] - 1, (0..7).map(|i| format!("{} {} ({:.2}%)", nm[i], pert[k][i], 100.0 * pert[k][i] as f64 / c)).collect::<Vec<_>>().join(", ")); } }
    for top in 0..16 { if bytop[top][0] > 0 { println!("  uncovered boards with largest tile 2^{top}: {}, image covered {} ({:.2}%)", bytop[top][0], bytop[top][1], 100.0 * bytop[top][1] as f64 / bytop[top][0] as f64); } }
}
