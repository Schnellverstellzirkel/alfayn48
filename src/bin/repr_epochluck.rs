//! repr_epochluck (data agent 2026-11-27, the exact luck line): per-spawn exact luck on every board whose tiles of 2^G and more are
//! all different, from the block game "K blocks, 16 - K free cells with tiles under 2^G, make a tile 2^G" (src/blkt.rs, blk ROWS G K).
//! repr_winluck does this for the carry windows (G = 6, K = 8) through a probe pool. Here every K is taken, and the values are held
//! in memory, so no pool is needed. Between two makings of a tile 2^G the blocks of a board never change, and a spawn never changes
//! them, so every board a spawn can give is a board of the same block game. Luck of a spawn = V(the board that came) less the mean of
//! V over all spawns, with the game's own P(4) = 6554 / 65536. Its sum has mean zero for any V and any player.
//! V = the exact value of the block game in which the blocks may stand on the layouts real play visits (all 8 turns of each), a move
//! to any other layout being worth 0.
//!
//! repr_epochluck count OUT.txt G TRACE...
//!   lines "K LAYOUT COUNT": the block layouts (least 16-bit mask of the 8 turns) of the boards to move whose move keeps the blocks.
//! repr_epochluck luck OUTDIR G K COUNTS.txt BUDGET TRACE...
//!   takes the commonest layouts of K from COUNTS until 99.95% of the moves are held or the table would pass BUDGET states, solves,
//!   and writes OUTDIR/<trace name>.el<G>k<K>: one line a game, 10 luck sums by band of the tile sum (0, 16384, 24576, 28672, 30720,
//!   31744, 32256, 32512, 32640, 32704 and up), then the 10 counts of spawns used and the 10 counts skipped (no value).
//! TRACE = raw --tracex traces (u64 words b0 x0 b1 x1 ... b_last, a zero word after each game).
use g2048::blkt::{fsym, hv, Blk, X};
use std::arch::x86_64::_pext_u64;
use std::collections::HashMap;
use std::io::Write;

/// (number of blocks, their 16-bit mask, the board with X on the blocks, half-sum of the other tiles); None when two blocks are equal
#[inline] fn blocks(b: u64, g: u64) -> Option<(usize, u16, u64, usize)> {
    let (mut seen, mut k, mut mask, mut bb, mut h) = (0u32, 0usize, 0u16, 0u64, 0usize);
    for i in 0..16 { let e = (b >> (4 * i)) & 15;
        if e >= g { if seen >> e & 1 == 1 { return None; } seen |= 1 << e; k += 1; mask |= 1 << i; bb |= X << (4 * i); } else { bb |= e << (4 * i); h += hv(e as usize); } }
    Some((k, mask, bb, h))
}
fn spread(m: u16) -> u64 { (0..16).map(|i| ((m >> i & 1) as u64) << (4 * i)).sum() }
fn squeeze(b: u64) -> u16 { let mut m = 0u16; for i in 0..16 { if (b >> (4 * i)) & 1 == 1 { m |= 1 << i; } } m }
fn turns(m: u16) -> Vec<u16> { let mut v: Vec<u16> = (0..8).map(|s| squeeze(fsym(spread(m), s))).collect(); v.sort_unstable(); v.dedup(); v }
fn layout_str(m: u16) -> String { (0..4).map(|r| (0..4).map(|c| if m >> (4 * r + c) & 1 == 1 { 'X' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("/") }
fn layout_of(s: &str) -> u16 { let mut m = 0u16; for (r, row) in s.split('/').enumerate() { for (c, ch) in row.chars().enumerate() { if ch == 'X' { m |= 1 << (4 * r + c); } } } m }
fn words(path: &str) -> Vec<u64> { use std::io::Read; let mut f = std::fs::File::open(path).unwrap(); let n = f.metadata().unwrap().len() as usize / 8; let mut v = vec![0u64; n];
    f.read_exact(unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr() as *mut u8, 8 * n) }).unwrap(); v }
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
const EDGES: [u64; 9] = [16384, 24576, 28672, 30720, 31744, 32256, 32512, 32640, 32704];

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "count" => { let g: u64 = a[3].parse().unwrap(); let mut cnt: HashMap<(usize, u16), u64> = HashMap::new(); let (mut all, mut kept) = (0u64, 0u64);
            for tr in &a[4..] { let w = words(tr); let mut i = 0usize;
                while i + 2 < w.len() { if w[i] == 0 { i += 1; continue; } if w[i + 1] == 0 { i += 2; continue; } let (b, x) = (w[i], w[i + 1]); i += 2; all += 1;
                    let (Some((k, m, _, _)), Some((k2, _, _, _))) = (blocks(b, g), blocks(x, g)) else { continue; }; if k != k2 { continue; }
                    kept += 1; *cnt.entry((k, *turns(m).first().unwrap())).or_insert(0) += 1; } }
            let mut v: Vec<((usize, u16), u64)> = cnt.into_iter().collect(); v.sort_by(|p, q| p.0 .0.cmp(&q.0 .0).then(q.1.cmp(&p.1)));
            let mut o = std::io::BufWriter::new(std::fs::File::create(&a[2]).unwrap()); for ((k, m), n) in &v { writeln!(o, "{k} {} {n}", layout_str(*m)).unwrap(); }
            let mut by = [0u64; 17]; for ((k, _), n) in &v { by[*k] += n; }
            println!("count: {all} moves, {kept} on a board with all tiles of 2^{g} and more different and kept so by the move ({:.2}%); by number of blocks: {}", 100.0 * kept as f64 / all as f64,
                (0..17).filter(|&k| by[k] > 0).map(|k| format!("{k}: {:.4}", by[k] as f64 / all as f64)).collect::<Vec<_>>().join(", ")); }
        "luck" => { let g: u64 = a[3].parse().unwrap(); let k: usize = a[4].parse().unwrap(); let budget: f64 = a[6].parse().unwrap(); let t0 = std::time::Instant::now();
            let mut cls: Vec<(u16, u64)> = std::fs::read_to_string(&a[5]).unwrap().lines().filter_map(|l| { let p: Vec<&str> = l.split_whitespace().collect();
                if p.len() == 3 && p[0].parse::<usize>().ok() == Some(k) { Some((layout_of(p[1]), p[2].parse().unwrap())) } else { None } }).collect();
            cls.sort_by(|p, q| q.1.cmp(&p.1)); let total: u64 = cls.iter().map(|x| x.1).sum(); let per = (g as f64).powi(16 - k as i32);
            let (mut masks, mut held, mut nc): (Vec<u32>, u64, usize) = (Vec::new(), 0, 0);
            for (m, n) in &cls { let t = turns(*m); if nc > 0 && ((masks.len() + t.len()) as f64 * per > budget || held as f64 >= 0.9995 * total as f64) { break; }
                masks.extend(t.iter().map(|&x| x as u32)); held += n; nc += 1; }
            masks.sort_unstable(); masks.dedup();
            let x = Blk::new(4, g as usize, k, Some(masks.clone()), false); let nl = x.nl;
            let mut v: Vec<Vec<f32>> = vec![Vec::new(); x.hmax + 3];
            for h in (1..=x.hmax).rev() { if x.len(h) == 0 { continue; } let av = x.pass_a(h, &v[h + 1], &v[h + 2]); let (v0, _) = x.pass_v(h, &av, None); v[h] = v0; }
            let states: usize = (1..=x.hmax).map(|h| x.len(h) * nl).sum();
            println!("K = {k}: {nc} of {} layout classes ({} layouts with their turns), {:.4}% of the moves, {states} states solved in {:.0} s", cls.len(), nl, 100.0 * held as f64 / total.max(1) as f64, t0.elapsed().as_secs_f64());
            let value = |b: u64| -> Option<f32> { let (k2, m, bb, h) = blocks(b, g)?; if k2 != k || h == 0 || h > x.hmax { return None; }
                let l = x.lidx[m as usize]; if l == u32::MAX { return None; } let l = l as usize;
                Some(v[h][x.rank(h, unsafe { _pext_u64(bb, x.fm[l]) }) * nl + l]) };
            let p4 = 6554.0f64 / 65536.0; let p2 = 1.0 - p4; let (mut tu, mut ts) = (0u64, 0u64);
            for tr in &a[7..] { let w = words(tr); let name = std::path::Path::new(tr).file_name().unwrap().to_str().unwrap();
                let mut o = std::io::BufWriter::new(std::fs::File::create(format!("{}/{}.el{}k{}", a[2], name, g, k)).unwrap()); let mut i = 0usize;
                while i < w.len() { let mut e = i; while e < w.len() && w[e] != 0 { e += 1; } let gm = &w[i..e]; i = e + 1;
                    let (mut luck, mut used, mut skip) = ([0f64; 10], [0u32; 10], [0u32; 10]); let mut j = 0usize;
                    while j + 2 < gm.len() { let (b, xa, nx) = (gm[j], gm[j + 1], gm[j + 2]); j += 2;
                        let Some((kb, _, _, _)) = blocks(b, g) else { continue; }; if kb != k { continue; }
                        match blocks(xa, g) { Some((k2, _, _, _)) if k2 == k => {}, _ => continue }
                        let band = EDGES.iter().position(|&s| tsum(b) < s).unwrap_or(9);
                        let ne = (0..16).filter(|&c| (xa >> (4 * c)) & 15 == 0).count() as f64; let (mut mean, mut ok) = (0f64, true);
                        for c in 0..16 { if (xa >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, p2), (2u64, p4)] {
                            match value(xa | tile << (4 * c)) { Some(val) => mean += pp / ne * val as f64, None => ok = false } } }
                        let got = value(nx); if !ok || got.is_none() { skip[band] += 1; continue; }
                        luck[band] += got.unwrap() as f64 - mean; used[band] += 1; }
                    let s: Vec<String> = luck.iter().map(|z| format!("{z:.6}")).chain(used.iter().map(|z| z.to_string())).chain(skip.iter().map(|z| z.to_string())).collect();
                    writeln!(o, "{}", s.join(" ")).unwrap(); tu += used.iter().sum::<u32>() as u64; ts += skip.iter().sum::<u32>() as u64; }
                o.flush().unwrap(); }
            println!("K = {k}: spawns used {tu}, skipped {ts} ({:.2}% used), {:.0} s in all", 100.0 * tu as f64 / (tu + ts).max(1) as f64, t0.elapsed().as_secs_f64()); }
        _ => panic!("mode: count or luck") }
}
