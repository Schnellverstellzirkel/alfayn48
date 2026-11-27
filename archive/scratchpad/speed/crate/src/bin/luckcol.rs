//! luckcol: a luck column computed after the games, from their recorded boards (speed agent, 2026-11-18).
//!   luckcol TRACE WEIGHTS NET MODE OUT [--chunk MOVES]      (environment of the network set; the GPU evaluates)
//! TRACE: for every game the boards to move and the afterstates chosen, then the last board, then a zero word
//! (b0 x0 b1 x1 ... bT xT b_last 0), u64 little endian, as written by luck --trace FILE --tracex
//! (runs/speed_apply_tracex.py). SPEED.md, "Fewer games per test" and "Ready to merge" item 11.
//! For every move, with x the afterstate and b the board that came: luck = w(b) - sum over the new tiles of
//! p / (empty cells) * w(x + tile), p = 0.9 for a 2 and 0.1 for a 4. Its mean is zero for any function w of the board,
//! so any column made this way keeps the estimate of runs/luckfit.py unbiased. The lucks of a game are summed per
//! band of 1024 of the tile sum of x (33 bands), one line of 33 numbers per game on OUT.
//! MODE, the function w (WEIGHTS is the network it reads; an afterstate with a 32768 is worth 1e6, as in luck --luck2):
//!   v1   best over the moves of reward + value of the afterstate (the column of luck --luck2)
//!   v2   best over the moves of reward + value one tile ahead (the chance node of depth 1 of the afterstate)
//!   v3   best over the moves of reward + value two tiles ahead
//!   u1, u2, u3   the same without the rule of the 32768 (for a network of the score, such as f94: u2 is the search value
//!        that luck uses for its first column at 3-ply)
//!   pv1, pv2   the value (pv1) or the value one tile ahead (pv2) of the afterstate that the player's own shallow policy
//!        picks on the board: the reply of --policyin FILE, which a run in mode u2 with the player's network wrote with
//!        --policy FILE (for every move and every new tile the best reply by reward + value one tile ahead, 0 if none)
//! --games N: only the first N games of the trace.
//! --fine LO:W FILE: a second file of sums, in bands of W of the tile sum from LO to 32768 and one band above (the last
//!   stage decides most games and the worth of a new tile changes fast there).
//! --from SUM: only the moves whose afterstate has a tile sum of SUM or more are evaluated (the others count 0).
//! --dump FILE: every move in binary for fits outside (u32 game, u32 band, u32 n, f32 w of the board that came, then the n
//! values w of the boards that could have come, in the order of the cells, the 2 before the 4)
use g2048::{board::*, fastgpu::GpuNodes, net::Net};
use rayon::prelude::*;
use std::io::Write;
const NB: usize = 33;
fn tsum(x: u64) -> u64 { (0..16).map(|i| (x >> (4 * i)) & 0xF).filter(|&k| k > 0).map(|k| 1u64 << k).sum() }
/// the moves of a board: (afterstate, reward), None for an afterstate with a 32768 (worth 1e6)
fn replies(t: &Tables, y: u64, winrule: bool) -> Vec<(u64, u32, bool)> { (0..4).filter_map(|d| { let (z, r) = t.mv(y, d); if z == y { None } else { Some((z, r, winrule && max_exp(z) >= 15)) } }).collect() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    let raw: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let mode = a[4].as_str(); let depth: u32 = match mode { "v1" | "u1" | "pv1" => 0, "v2" | "u2" | "pv2" => 1, "v3" | "u3" => 2, _ => panic!("MODE: v1, v2, v3, u1, u2, u3, pv1 or pv2") };
    let winrule = !mode.starts_with('u'); let pol = mode.starts_with('p');
    let polin: Vec<u64> = if pol { std::fs::read(opt("--policyin").expect("--policyin FILE")).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect() } else { Vec::new() };
    let mut polout = opt("--policy").map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap())); let mut pk = 0usize;
    let maxg: u32 = opt("--games").map_or(u32::MAX, |x| x.parse().unwrap()); let from: u64 = opt("--from").map_or(0, |x| x.parse().unwrap()); let mut dump = opt("--dump").map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap()));
    let chunk: usize = opt("--chunk").map_or(if depth == 2 { 2000 } else { 16000 }, |x| x.parse().unwrap());
    // the moves: (game, afterstate, board that came)
    let mut moves: Vec<(u32, u64, u64)> = Vec::new(); let mut g = 0u32; let mut i = 0;
    while i < raw.len() { let mut j = i; while raw[j] != 0 { j += 1; } let gm = &raw[i..j]; assert!(gm.len() % 2 == 1, "a game of the trace has an even number of boards");
        if g < maxg { for k in 0..gm.len() / 2 { if tsum(gm[2 * k + 1]) >= from { moves.push((g, gm[2 * k + 1], gm[2 * k + 2])); } } g += 1; } i = j + 1; }
    let games = g as usize; let ms = moves.iter().map(|m| g2048::net::tile_sum(m.1)).min().unwrap();
    let lazy = moves.iter().all(|m| max_exp(m.1) >= 14);
    let net = if lazy { Net::load_from_sum(&a[2], &a[3], ms).0 } else { Net::load(&a[2], &a[3]) };
    let gpu = GpuNodes::start(&net, &a[3]).unwrap(); drop(net);
    let t = Tables::new(); let t0 = std::time::Instant::now(); let (mut nodes, mut tg) = (0u64, 0f64);
    let mut col = vec![[0f64; NB]; games];
    let fine: Option<(u64, u64, String)> = a.iter().position(|x| x == "--fine").map(|i| { let (lo, w) = a[i + 1].split_once(':').unwrap(); (lo.parse().unwrap(), w.parse().unwrap(), a[i + 2].clone()) });
    let nf = fine.as_ref().map_or(0, |&(lo, w, _)| ((32768 - lo) / w + 1) as usize); let mut fcol = vec![vec![0f64; nf]; games];
    // values of chance nodes of depth `d` (d >= 1) for a list of afterstates without repeats: depth 1 from the GPU, depth 2 from depth 1
    let mut eval = |d: u32, list: Vec<u64>| -> Vec<f32> { if list.is_empty() { return Vec::new(); }
        let tq = std::time::Instant::now(); nodes += list.len() as u64;
        let v = if d == 0 { gpu.eval(0, list) } else if d == 1 { gpu.eval(1, list) } else {
            // depth 2: for every new tile on the afterstate, the best reply by reward + depth-1 value, in the order of Search::fchance
            let per: Vec<(Vec<(u32, u32, u8, bool)>, Vec<u64>, u32)> = list.par_iter().map(|&x| { let mut it = Vec::new(); let mut zs = Vec::new();
                for i in 0..16 { if (x >> (4 * i)) & 0xF != 0 { continue; } for tile in [1u64, 2] { let rp = replies(&t, x | tile << (4 * i), winrule); if rp.is_empty() { it.push((u32::MAX, 0, 0, false)); }
                    for &(z, r, win) in &rp { it.push((zs.len() as u32, r, rp.len() as u8, win)); zs.push(z); } } }
                (it, zs, count_empty(x)) }).collect();
            let mut index: std::collections::HashMap<u64, u32> = std::collections::HashMap::new(); let mut sub: Vec<u64> = Vec::new();
            let maps: Vec<Vec<u32>> = per.iter().map(|p| p.1.iter().map(|&z| *index.entry(z).or_insert_with(|| { sub.push(z); sub.len() as u32 - 1 })).collect()).collect();
            nodes += sub.len() as u64; let sv = gpu.eval(1, sub);
            per.par_iter().zip(maps.par_iter()).map(|((it, _, ne), m)| { let (mut sum, mut j, mut k) = (0f64, 0usize, 0usize);
                while j < it.len() { let mut best: Option<f32> = None;
                    if it[j].2 == 0 { j += 1; } else { for _ in 0..it[j].2 { let (n, r, _, win) = it[j]; let v = r as f32 + if win { 1e6 } else { sv[m[n as usize] as usize] }; if best.map_or(true, |bv| v > bv) { best = Some(v); } j += 1; } }
                    sum += (if k & 1 == 0 { 0.9f64 } else { 0.1f64 }) * best.unwrap_or(0.0) as f64; k += 1; }
                (sum / *ne as f64) as f32 }).collect() };
        tg += tq.elapsed().as_secs_f64(); v };
    for ch in moves.chunks(chunk) {
        // per move: for every new tile (in order) its replies
        let per: Vec<Vec<(u64, f64, Vec<(u64, u32, bool)>)>> = ch.par_iter().map(|&(_, x, _)| { let mut ys = Vec::new();
            for i in 0..16 { if (x >> (4 * i)) & 0xF != 0 { continue; } for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] { let y = x | (tile << (4 * i)); ys.push((y, p, replies(&t, y, winrule))); } } ys }).collect();
        // pv modes: only the reply of the stored policy stays (its reward is not added: the value alone is read)
        let per: Vec<Vec<(u64, f64, Vec<(u64, u32, bool)>)>> = if pol { per.into_iter().map(|ys| ys.into_iter().map(|(y, p, rp)| { let z = polin[pk]; pk += 1;
            (y, p, rp.into_iter().filter(|r| r.0 == z).map(|r| (r.0, 0u32, r.2)).collect()) }).collect()).collect() } else { per };
        let mut index: std::collections::HashMap<u64, u32> = std::collections::HashMap::new(); let mut list: Vec<u64> = Vec::new();
        for ys in &per { for y in ys { for &(z, _, win) in &y.2 { if !win { index.entry(z).or_insert_with(|| { list.push(z); list.len() as u32 - 1 }); } } } }
        let vals = eval(depth, list);
        for (&(g, x, b), ys) in ch.iter().zip(&per) { let ne = count_empty(x) as f64; let (mut e2, mut wb) = (0f64, 0f64);
            let mut ws: Vec<f32> = Vec::with_capacity(ys.len());
            for (y, p, rp) in ys { let mut best = f64::MIN; let mut bz = 0u64;
                for &(z, r, win) in rp { let v = r as f64 + if win { 1e6 } else { vals[index[&z] as usize] as f64 }; if v > best { best = v; bz = z; } }
                if let Some(o) = polout.as_mut() { o.write_all(&bz.to_le_bytes()).unwrap(); }
                let w = if best == f64::MIN { 0.0 } else { best }; e2 += p / ne * w; if *y == b { wb = w; } ws.push(w as f32); }
            if let Some(o) = dump.as_mut() { let band = ((tsum(x) >> 10) as usize).min(NB - 1) as u32;
                o.write_all(&g.to_le_bytes()).unwrap(); o.write_all(&band.to_le_bytes()).unwrap(); o.write_all(&(ws.len() as u32).to_le_bytes()).unwrap(); o.write_all(&(wb as f32).to_le_bytes()).unwrap();
                for w in &ws { o.write_all(&w.to_le_bytes()).unwrap(); } }
            if let Some((lo, w, _)) = &fine { let ts = tsum(x); if ts >= *lo { fcol[g as usize][(((ts - lo) / w) as usize).min(nf - 1)] += wb - e2; } }
            col[g as usize][((tsum(x) >> 10) as usize).min(NB - 1)] += wb - e2; }
    }
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[5]).unwrap());
    for c in &col { let s: Vec<String> = c.iter().map(|v| format!("{v:.6e}")).collect(); writeln!(o, "{}", s.join(" ")).unwrap(); }
    if let Some((_, _, f)) = &fine { let mut o = std::io::BufWriter::new(std::fs::File::create(f).unwrap()); for c in &fcol { let s: Vec<String> = c.iter().map(|v| format!("{v:.6e}")).collect(); writeln!(o, "{}", s.join(" ")).unwrap(); } }
    println!("luckcol {mode}: {} games, {} moves, {} nodes sent to the GPU, {:.1} s ({:.1} s in the evaluation)", games, moves.len(), nodes, t0.elapsed().as_secs_f64(), tg);
}
