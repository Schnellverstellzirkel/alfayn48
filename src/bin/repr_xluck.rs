//! repr_xluck META VAL TRACE OUT [LO] (data agent 2026-11-27, the exact luck line, IDEAS_1125 data idea 1): the exact luck of every
//! spawn of a traced game inside a table stage, from the value file of repr_closurev.
//!
//! TRACE = a raw --tracex trace (u64 words b0 x0 b1 x1 ... b_last, a zero word after each game). VAL = repr_closurev's OUT.val.
//! META = the table's meta.txt (target tile and dup rule, for the won test). LO = first tile sum of the stage (default 31744).
//! For every move of a game from the first board at tile sum LO or more: the afterstate x is in the trace. The value of each board
//! that a spawn on x can give is read from VAL (won 1; no legal move 0; value = (lo + hi) / 2). When every such board has a value:
//!   luck = V(the board that came) - sum over the spawns of P(spawn) V(board),  with the game's own P(4) = 6554 / 65536.
//! A step with a board without a value is skipped whole (the choice is made before the spawn, so the sum keeps mean zero), and so is
//! a step whose boards are out of the table (the stage has ended there).
//! OUT: one text line a game: arrival_found arrival_value arrival_gap luck_a luck_b luck_c used skipped regret exited last_sum
//!   luck_a, luck_b, luck_c = the luck summed over the moves from boards of tile sum LO..32255, 32256..32639, 32640 and up;
//!   regret = sum over the used steps of V(board to move) - mean over the spawns (the value the played move gave up), where known;
//!   arrival_gap = hi - lo of the arrival board.
use g2048::{blku::doubled_t, blkt::fsym, board::Tables};
use std::collections::HashMap;
use std::io::{Read, Write};

fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 5 { eprintln!("repr_xluck META VAL TRACE OUT [LO]"); std::process::exit(2); }
    let t = Tables::new(); let lo_sum: u64 = a.get(5).map_or(31744, |v| v.parse().unwrap());
    let meta = std::fs::read_to_string(&a[1]).unwrap(); let p: Vec<&str> = meta.split_whitespace().collect();
    let (target, dup): (u64, u64) = (p[1].parse().unwrap(), p[6].parse().unwrap());
    let won = |b: u64| (0..16).any(|i| (b >> (4 * i)) & 15 == target) || (dup > 0 && doubled_t(b, dup, target));
    let has_move = |b: u64| (0..4).any(|d| t.mv(b, d).0 != b);
    // the value file: layers of (boards, lo, hi)
    let mut lay: HashMap<u64, (Vec<u64>, Vec<f32>, Vec<f32>)> = HashMap::new(); let mut nb = 0u64;
    { let mut f = std::io::BufReader::with_capacity(1 << 22, std::fs::File::open(&a[2]).unwrap()); let mut h = [0u8; 16];
      while f.read_exact(&mut h).is_ok() { let s = u64::from_le_bytes(h[..8].try_into().unwrap()); let n = u64::from_le_bytes(h[8..].try_into().unwrap()) as usize;
        let mut buf = vec![0u8; 16 * n]; f.read_exact(&mut buf).unwrap();
        let b: Vec<u64> = buf[..8 * n].chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let lo: Vec<f32> = buf[8 * n..12 * n].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        let hi: Vec<f32> = buf[12 * n..].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        nb += n as u64; lay.insert(s, (b, lo, hi)); } }
    // value of a board: Some((value, gap)), Some((NaN, 0)) = out of the table, None = no value
    let value = |b: u64| -> Option<(f32, f32)> { let c = canon(b); if won(c) { return Some((1.0, 0.0)); }
        match lay.get(&tsum(c)).and_then(|(k, lo, hi)| k.binary_search(&c).ok().map(|i| (lo[i], hi[i]))) {
            Some((l, h)) => if l.is_nan() { Some((f32::NAN, 0.0)) } else { Some((0.5 * (l + h), h - l)) },
            None => if has_move(c) { None } else { Some((0.0, 0.0)) } } };
    let raw = std::fs::read(&a[3]).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); drop(raw);
    let p4 = 6554.0f64 / 65536.0; let p2 = 1.0 - p4;
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[4]).unwrap());
    let (mut games, mut tot_used, mut tot_skip, mut arr_found) = (0u64, 0u64, 0u64, 0u64); let mut i = 0usize;
    while i < w.len() {
        let mut e = i; while e < w.len() && w[e] != 0 { e += 1; }
        let g = &w[i..e]; i = e + 1; games += 1;
        let (mut af, mut av, mut ag) = (0u8, 0f32, 0f32); let mut luck = [0f64; 3]; let (mut used, mut skipped, mut regret, mut exited) = (0u32, 0u32, 0f64, 0u8); let mut seen = false;
        let mut j = 0usize;
        while j + 2 < g.len() { let (b, x, nx) = (g[j], g[j + 1], g[j + 2]); j += 2; let s = tsum(b);
            if s < lo_sum { continue; }
            if !seen { seen = true; if let Some((v, gp)) = value(b) { if !v.is_nan() { af = 1; av = v; ag = gp; } } }
            if exited == 1 { continue; }
            let ne = (0..16).filter(|&c| (x >> (4 * c)) & 15 == 0).count() as f64; let (mut mean, mut ok, mut out, mut got) = (0f64, true, false, f64::NAN);
            for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, p2), (2u64, p4)] { let ch = x | tile << (4 * c);
                match value(ch) { Some((v, _)) => if v.is_nan() { out = true; } else { mean += pp / ne * v as f64; if ch == nx { got = v as f64; } }, None => { ok = false; } } } }
            if out { exited = 1; continue; }
            if !ok || got.is_nan() { skipped += 1; continue; }
            luck[if s < 32256 { 0 } else if s < 32640 { 1 } else { 2 }] += got - mean; used += 1;
            if let Some((v, _)) = value(b) { if !v.is_nan() { regret += v as f64 - mean; } }
        }
        if !seen { if let Some(&b) = g.last() { if tsum(b) >= lo_sum { if let Some((v, gp)) = value(b) { if !v.is_nan() { af = 1; av = v; ag = gp; } } } } }
        tot_used += used as u64; tot_skip += skipped as u64; arr_found += af as u64;
        writeln!(o, "{af} {av:.6} {ag:.6} {:.6} {:.6} {:.6} {used} {skipped} {regret:.6} {exited} {}", luck[0], luck[1], luck[2], g.last().map_or(0, |&b| tsum(b))).unwrap();
    }
    o.flush().unwrap();
    println!("{} boards with a value; {games} games, arrival with a value in {arr_found}; steps used {tot_used}, skipped {tot_skip} ({:.2}% used)", nb, 100.0 * tot_used as f64 / (tot_used + tot_skip).max(1) as f64);
}
