//! envsolve: exact solve inside a probability-mass envelope written by `envfwd run ... OUT` (journal 2026-11-13,
//! MATH.md Proposition 135, Envelope.lean). A state outside the envelope is worth 0, a move that makes the 32768 is
//! worth 1, every legal move is allowed inside. The value printed is therefore a lower bound of the best possible
//! win probability from the start boards (theorem VE_le_V), and a player that follows the stored moves inside the
//! envelope and anything else outside wins at least that much (theorem VE_le_Vpi).
//!   envsolve ENVELOPE POOL [POLICY_OUT]
//! ENVELOPE: for each layer (tile sum = first sum + 2 * index): index u32, count u32, then count x (board u64,
//! mass f32). POOL: the start boards (their mean value is printed). POLICY_OUT: board u64 + move u8 for every state
//! with a positive value.
use g2048::board::Tables;
use rayon::prelude::*;
use std::io::{Read, Write};

fn max_exp(b: u64) -> u64 { (0..16).map(|i| (b >> (4 * i)) & 15).max().unwrap() }

fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let t0 = std::time::Instant::now();
    let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(&a[1]).unwrap());
    let mut layers: Vec<Vec<u64>> = Vec::new(); let mut h = [0u8; 8];
    while f.read_exact(&mut h).is_ok() {
        let (i, n) = (u32::from_le_bytes(h[..4].try_into().unwrap()) as usize, u32::from_le_bytes(h[4..].try_into().unwrap()) as usize);
        let mut buf = vec![0u8; 12 * n]; f.read_exact(&mut buf).unwrap();
        let mut v: Vec<u64> = buf.chunks_exact(12).map(|c| u64::from_le_bytes(c[..8].try_into().unwrap())).collect(); v.par_sort_unstable();
        while layers.len() <= i { layers.push(Vec::new()); } layers[i] = v; }
    let total: usize = layers.iter().map(|l| l.len()).sum();
    println!("{} layers, {} states, largest layer {}, read in {:.0} s", layers.len(), total, layers.iter().map(|l| l.len()).max().unwrap(), t0.elapsed().as_secs_f64());
    let mut vals: Vec<Vec<f32>> = vec![Vec::new(); layers.len() + 2]; let mut pol: Vec<Vec<u8>> = vec![Vec::new(); layers.len()];
    let look = |lay: &Vec<u64>, val: &Vec<f32>, b: u64| -> f32 { match lay.binary_search(&b) { Ok(k) => val[k], Err(_) => 0.0 } };
    let empty: Vec<u64> = Vec::new();
    for i in (0..layers.len()).rev() {
        let (l1, l2) = (layers.get(i + 1).unwrap_or(&empty), layers.get(i + 2).unwrap_or(&empty)); let (v1, v2) = (&vals[i + 1], &vals[i + 2]);
        let r: Vec<(f32, u8)> = layers[i].par_iter().map(|&b| { let (mut best, mut bd) = (0f32, 4u8);
            for d in 0..4 { let (af, _) = t.mv(b, d); if af == b { continue; }
                let v = if max_exp(af) == 15 { 1.0 } else { let (mut s, mut ne) = (0f64, 0u32);
                    for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } ne += 1;
                        s += 0.9 * look(l1, v1, af | 1 << (4 * c)) as f64 + 0.1 * look(l2, v2, af | 2 << (4 * c)) as f64; }
                    (s / ne as f64) as f32 };
                if v > best { best = v; bd = d as u8; } }
            (best, bd) }).collect();
        vals[i] = r.iter().map(|x| x.0).collect(); pol[i] = r.iter().map(|x| x.1).collect();
        if i % 64 == 0 { eprintln!("  layer {i}, {:.0} s", t0.elapsed().as_secs_f64()); }
    }
    // the start boards: layers 0.. hold them (a pool can span several tile sums)
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let s0 = pool.iter().map(|&b| g2048::net::tile_sum(b)).min().unwrap();
    // values of the first layers were dropped on the way: recompute what the pool needs from the kept layers
    let mut sum = 0f64; let mut miss = 0;
    for &b in &pool { let i = ((g2048::net::tile_sum(b) - s0) / 2) as usize;
        if vals[i].is_empty() { miss += 1; continue; }
        sum += look(&layers[i], &vals[i], b) as f64; }
    println!("value inside the envelope, mean over the {} start boards: {:.6}{} | {:.0} s", pool.len(), sum / pool.len() as f64,
        if miss > 0 { format!(" ({miss} boards lie in layers whose values were dropped: rerun with a pool of one tile sum)") } else { String::new() }, t0.elapsed().as_secs_f64());
    if let Some(p) = a.get(3) { let mut o = std::io::BufWriter::new(std::fs::File::create(p).unwrap()); let mut n = 0u64;
        for i in 0..layers.len() { for (k, &b) in layers[i].iter().enumerate() { if pol[i][k] < 4 { o.write_all(&b.to_le_bytes()).unwrap(); o.write_all(&[pol[i][k]]).unwrap(); n += 1; } } }
        println!("wrote {n} moves to {p}"); }
}
