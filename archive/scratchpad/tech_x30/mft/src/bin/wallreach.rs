// Fixed-wall subgame size (techniques agent A, 2026-11-23, for the data agent's play-time solve sizing).
// Tiles >= 2048 on the root board become walls at their real cells: relabelled to distinct values 12..15, they never
// merge, and a move that changes any wall cell is illegal. Small tiles move and merge as usual. The stage is won when a
// small 2048 (value 11) is made, lost when no legal move exists. Reachable boards-to-move are counted layer by layer
// (layer = small-tile sum, +2 or +4 per spawn), exact, with no symmetry (walls break it), until a layer exceeds CAP.
// usage: wallreach BOARDS.bin FIRST COUNT STEP CAP  -> per board: idx, walls, small sum, layers done, total, peak, wins seen, dead seen, capped
use rayon::prelude::*;
use std::io::Read;
fn row_left(r: u16) -> u16 {
    let mut t = [0u16; 4]; let mut n = 0;
    for c in 0..4 { let v = (r >> (4 * c)) & 15; if v != 0 { t[n] = v; n += 1; } }
    let mut o = [0u16; 4]; let (mut i, mut k) = (0, 0);
    while i < n { if i + 1 < n && t[i] == t[i + 1] && t[i] < 12 { o[k] = t[i] + 1; i += 2; } else { o[k] = t[i]; i += 1; } k += 1; }
    o[0] | o[1] << 4 | o[2] << 8 | o[3] << 12
}
fn rev(r: u16) -> u16 { (r & 15) << 12 | (r >> 4 & 15) << 8 | (r >> 8 & 15) << 4 | r >> 12 }
fn tr(b: u64) -> u64 { let mut o = 0u64; for r in 0..4 { for c in 0..4 { o |= ((b >> (4 * (4 * r + c))) & 15) << (4 * (4 * c + r)); } } o }
struct T { l: Vec<u16>, r: Vec<u16> }
impl T {
    fn mv(&self, b: u64, d: usize) -> u64 {
        let (bb, t) = if d >= 2 { (tr(b), true) } else { (b, false) };
        let tab = if d == 0 || d == 2 { &self.l } else { &self.r };
        let mut o = 0u64; for r in 0..4 { o |= (tab[((bb >> (16 * r)) & 0xFFFF) as usize] as u64) << (16 * r); }
        if t { tr(o) } else { o }
    }
}
fn small_sum(b: u64) -> u32 { (0..16).map(|i| { let v = (b >> (4 * i)) & 15; if v > 0 && v < 12 { 1u32 << v } else { 0 } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut buf = vec![]; std::fs::File::open(&a[1]).unwrap().read_to_end(&mut buf).unwrap();
    let bs: Vec<u64> = buf.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let first: usize = a[2].parse().unwrap(); let count: usize = a[3].parse().unwrap(); let step: usize = a[4].parse().unwrap();
    let cap: usize = a[5].parse().unwrap();
    let mut t = T { l: vec![0; 65536], r: vec![0; 65536] };
    for x in 0..65536usize { t.l[x] = row_left(x as u16); t.r[x] = rev(row_left(rev(x as u16))); }
    for j in 0..count {
        let k = first + j * step; if k >= bs.len() { break; }
        // relabel walls: tiles >= 11 become distinct 12.. in decreasing order of value
        let b0 = bs[k]; let mut cells: Vec<(u64, usize)> = (0..16).map(|i| ((b0 >> (4 * i)) & 15, i)).filter(|x| x.0 >= 11).collect();
        cells.sort_by(|x, y| y.cmp(x));
        if cells.len() > 4 { println!("{} skip: {} walls", k, cells.len()); continue; }
        let mut root = b0; let mut wmask = 0u64; let mut wval = 0u64;
        for (n, &(_, i)) in cells.iter().enumerate() { root = (root & !(15u64 << (4 * i))) | ((15 - n as u64) << (4 * i)); wmask |= 15u64 << (4 * i); }
        wval = root & wmask | wval;
        let s0 = small_sum(root);
        let t0 = std::time::Instant::now();
        // layers: map from small sum to sorted unique boards to move
        let mut layers: std::collections::BTreeMap<u32, Vec<u64>> = std::collections::BTreeMap::new();
        layers.insert(s0, vec![root]);
        let (mut total, mut peak, mut nl, mut wins, mut dead, mut capped) = (0u64, 0usize, 0u32, 0u64, 0u64, false);
        while let Some((&s, _)) = layers.iter().next() {
            let mut cur = layers.remove(&s).unwrap(); cur.par_sort_unstable(); cur.dedup();
            total += cur.len() as u64; peak = peak.max(cur.len()); nl += 1; if std::env::var("WR_LAYERS").is_ok() { eprintln!("  layer {} sum {} states {}", nl, s, cur.len()); }
            if cur.len() > cap { capped = true; break; }
            let res: Vec<(Vec<u64>, Vec<u64>, u64, u64)> = cur.par_chunks(4096).map(|ch| {
                let (mut n2, mut n4, mut w, mut dd) = (vec![], vec![], 0u64, 0u64);
                for &b in ch {
                    let mut any = false;
                    for d in 0..4 { let x = t.mv(b, d); if x == b || x & wmask != wval { continue; } any = true;
                        if (0..16).any(|i| (x >> (4 * i)) & 15 == 11) { w += 1; continue; }
                        for i in 0..16 { if (x >> (4 * i)) & 15 == 0 { n2.push(x | 1u64 << (4 * i)); n4.push(x | 2u64 << (4 * i)); } } }
                    if !any { dd += 1; }
                }
                n2.sort_unstable(); n2.dedup(); n4.sort_unstable(); n4.dedup(); (n2, n4, w, dd)
            }).collect();
            for (n2, n4, w, dd) in res { wins += w; dead += dd; layers.entry(s + 2).or_default().extend(n2); layers.entry(s + 4).or_default().extend(n4); }
            for v in layers.values_mut() { if v.len() > 4 * cap { v.par_sort_unstable(); v.dedup(); } }
        }
        println!("{} walls {} small {} layers {} total {} peak {} wins {} dead {} capped {} | {:.1} s", k, cells.len(), s0, nl, total, peak, wins, dead, capped, t0.elapsed().as_secs_f64());
    }
}
