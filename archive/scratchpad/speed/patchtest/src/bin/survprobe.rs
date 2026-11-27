//! survprobe TRACE LO HI [NGAMES [HORIZONS [NODECAP]]]: for the games of a trace that die with a tile sum in [LO, HI), the death risk
//! that the survival search sees k moves before the death (k = 1..64), for horizons of 4 to 12 moves: the risk of
//! the safest move, and the risk of the move that was played. Control: boards of the same games 200 to 400 moves
//! before the death. Also the cost in nodes.
use g2048::board::{count_empty, Tables};
use g2048::surv::Surv;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e > 0 { 1u64 << e } else { 0 } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let raw = std::fs::read(&a[1]).unwrap(); let lo: u64 = a[2].parse().unwrap(); let hi: u64 = a[3].parse().unwrap();
    let maxg: usize = a.get(4).map_or(100000, |x| x.parse().unwrap());
    let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let t = Tables::new();
    let hs: Vec<u32> = a.get(5).map_or(vec![4, 6, 8], |x| x.split(',').map(|y| y.parse().unwrap()).collect()); let cap: u64 = a.get(6).map_or(u64::MAX, |x| x.parse().unwrap()); let ks = [1usize, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64];
    // per k, per horizon: sum of best risk, sum of played risk, count of best risk > 1e-3, count played > best + 1e-3
    let mut acc = vec![vec![(0f64, 0f64, 0u32, 0u32); hs.len()]; ks.len()]; let mut cnt = vec![0u32; ks.len()];
    let mut ctl = vec![(0f64, 0u32, 0u32); hs.len()]; let mut nctl = 0u32; let mut nodes = vec![0u64; hs.len()]; let mut calls = 0u64;
    let (mut st, mut games) = (0usize, 0usize);
    for i in 0..w.len() {
        if w[i] != 0 { continue; }
        let g = &w[st..i]; st = i + 1;
        if g.is_empty() { continue; }
        let last = *g.last().unwrap(); let s = tsum(last);
        if (0..16).any(|j| (last >> (4 * j)) & 15 == 15) || s < lo || s >= hi { continue; }
        games += 1; if games > maxg { break; }
        for (ki, &k) in ks.iter().enumerate() {
            if g.len() <= k { continue; }
            let b = g[g.len() - 1 - k]; let nx = g[g.len() - k];
            cnt[ki] += 1;
            for (hi_, &h) in hs.iter().enumerate() {
                let mut sv = Surv::new(&t); sv.cap = cap; let m = sv.moves(b, h); nodes[hi_] += sv.nodes; calls += 1;
                let best = m.iter().flatten().cloned().fold(0f32, f32::max);
                // the move played: the direction whose afterstate differs from the next board by one new tile
                let mut played = best;
                for d in 0..4 { let (x, _) = t.mv(b, d); if x != b && count_empty(x) == count_empty(nx) + 1 && (0..16).filter(|j| (x >> (4 * j)) & 15 != (nx >> (4 * j)) & 15).count() == 1 { played = m[d].unwrap(); break; } }
                let e = &mut acc[ki][hi_]; e.0 += 1.0 - best as f64; e.1 += 1.0 - played as f64;
                if best < 0.999 { e.2 += 1; } if played < best - 0.001 { e.3 += 1; }
            }
        }
        for off in [200usize, 250, 300, 350, 400] {
            if g.len() <= off { continue; }
            let b = g[g.len() - 1 - off]; nctl += 1;
            for (hi_, &h) in hs.iter().enumerate() { let mut sv = Surv::new(&t); sv.cap = cap; let m = sv.moves(b, h);
                let best = m.iter().flatten().cloned().fold(0f32, f32::max); ctl[hi_].0 += 1.0 - best as f64; if best < 0.999 { ctl[hi_].1 += 1; }
                let worst = m.iter().flatten().cloned().fold(1f32, f32::min); if worst < best - 0.001 { ctl[hi_].2 += 1; } }
        }
    }
    println!("{} dying games with a last tile sum in [{lo}, {hi})", games.min(maxg));
    println!("horizons (moves): {:?}", hs);
    println!("moves before the death | mean risk of the safest move per horizon | mean risk of the played move | share with safest risk > 0.1% | share where the played move is riskier than the safest by > 0.1%");
    for (ki, &k) in ks.iter().enumerate() {
        let n = cnt[ki].max(1) as f64;
        println!("{:3} | {} | {} | {} | {}", k,
            acc[ki].iter().map(|e| format!("{:6.2}%", 100.0 * e.0 / n)).collect::<Vec<_>>().join(" "),
            acc[ki].iter().map(|e| format!("{:6.2}%", 100.0 * e.1 / n)).collect::<Vec<_>>().join(" "),
            acc[ki].iter().map(|e| format!("{:5.1}%", 100.0 * e.2 as f64 / n)).collect::<Vec<_>>().join(" "),
            acc[ki].iter().map(|e| format!("{:5.1}%", 100.0 * e.3 as f64 / n)).collect::<Vec<_>>().join(" "));
    }
    let n = nctl.max(1) as f64;
    println!("control (200 to 400 moves before the death, {} boards): mean safest risk {} | share > 0.1% {} | share where some legal move is riskier by > 0.1% {}", nctl,
        ctl.iter().map(|e| format!("{:6.3}%", 100.0 * e.0 / n)).collect::<Vec<_>>().join(" "),
        ctl.iter().map(|e| format!("{:5.1}%", 100.0 * e.1 as f64 / n)).collect::<Vec<_>>().join(" "),
        ctl.iter().map(|e| format!("{:5.1}%", 100.0 * e.2 as f64 / n)).collect::<Vec<_>>().join(" "));
    println!("mean nodes per call, by horizon: {}", nodes.iter().map(|x| format!("{:.0}", *x as f64 / (calls as f64 / hs.len() as f64))).collect::<Vec<_>>().join(" "));
}
