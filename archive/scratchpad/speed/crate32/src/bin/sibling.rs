//! sibling WEIGHTS NET GAMES SEED PLY: play GAMES games with a PLY-ply search. At sampled moves in the 16384 band,
//! for the afterstate the player takes and for the other legal afterstates (the siblings), compare the network
//! value V with its one-step backup B1 (average over the spawns of the best reward + V). Also the rank test:
//! how often the order of the two best moves by r + V differs from their order by r + B1.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap(); let ply: u32 = a[5].parse().unwrap();
    const NB: usize = 5; const W: usize = 16;
    let tsum = |b: u64| -> f64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; if e == 0 { 0 } else { 1u64 << e } }).sum::<u64>() as f64 };
    let band = |b: u64| -> usize { let f = (tsum(b) - 16384.0) / 16384.0; if f < 0.5 { 0 } else if f < 0.75 { 1 } else if f < 0.9 { 2 } else if f < 0.97 { 3 } else { 4 } };
    let acc = (0..games).into_par_iter().map(|g| {
        let s = Search::new(&net, &t); let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng);
        let mut out = vec![[0.0f64; W]; NB]; let mut k = 0u64;
        while let Some((x, _, _)) = s.choose(b, ply) {
            if max_exp(x) == 14 { k += 1; if k % 16 == 0 {
                let o = &mut out[band(x)];
                // all legal afterstates of b: (r + V, r + B1, V - B1, is the taken one)
                let mut c: Vec<(f64, f64, f64, bool)> = Vec::new();
                for d in 0..4 { let (z, rr) = t.mv(b, d); if z == b { continue; } let v = net.v(z) as f64; let b1 = s.chance(z, 1) as f64; c.push((rr as f64 + v, rr as f64 + b1, v - b1, z == x)); }
                for &(_, _, e, taken) in &c { let j = if taken { 0 } else { 3 }; o[j] += 1.0; o[j + 1] += e; o[j + 2] += e.abs(); }
                if c.len() >= 2 {
                    c.sort_by(|p, q| q.0.partial_cmp(&p.0).unwrap());
                    o[6] += 1.0; o[7] += c[0].0 - c[1].0;                       // gap between the two best by r + V
                    if c[1].1 > c[0].1 { o[8] += 1.0; o[9] += c[1].1 - c[0].1; } // their order flips under B1, and by how much
                    // the best sibling by r + V against the taken move: V - B1 of the greedy runner-up
                    let ru = if c[0].3 { c[1] } else { c[0] }; o[10] += 1.0; o[11] += ru.2; o[12] += ru.2.abs();
                }
            } }
            b = spawn(x, &mut rng);
        }
        (out, (max_exp(b) >= 15) as u64)
    }).reduce(|| (vec![[0.0f64; W]; NB], 0), |mut p, q| { for i in 0..NB { for j in 0..W { p.0[i][j] += q.0[i][j]; } } p.1 += q.1; p });
    println!("{games} games at {ply}-ply, 32768 reached in {:.1}%", 100.0 * acc.1 as f64 / games as f64);
    println!("band     | samples | taken: V - B1 (abs) | siblings: V - B1 (abs) | best other move: V - B1 (abs) | gap of the two best by r + V | order flips under B1 | mean flip size");
    let bn = ["0-50%", "50-75%", "75-90%", "90-97%", "97-100%"];
    for i in 0..NB { let o = acc.0[i]; if o[0] == 0.0 { continue; }
        println!("{:8} | {:7} | {:+8.1} ({:7.1}) | {:+8.1} ({:7.1}) | {:+8.1} ({:7.1}) | {:8.1} | {:5.1}% | {:8.1}", bn[i], o[0] as u64, o[1] / o[0], o[2] / o[0],
            o[4] / o[3].max(1.0), o[5] / o[3].max(1.0), o[11] / o[10].max(1.0), o[12] / o[10].max(1.0), o[7] / o[6].max(1.0), 100.0 * o[8] / o[6].max(1.0), if o[8] > 0.0 { o[9] / o[8] } else { 0.0 }); }
}
