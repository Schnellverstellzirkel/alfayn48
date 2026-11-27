//! SUPERSEDED by repr_freesolve2 (FREE_LAMBDA=0 gives these rounds): here the policy of round >= 1 is a direction in the frame of the
//! board first seen for a merged state, so it is wrong on the other turns of that state. Round 0 is right.
//! repr_freesolve POOL N (data agent 2026-11-25): a reach-restricted solve of the record's free12_2048 stage, by rounds.
//! Stage as in repr_freeclos: walls 16384 8192 4096 2048 (anonymous: real distinct values cannot merge before the win), the stage is won
//! when a move makes a second 2048, no legal move loses. States merge on the masked key (walls -> 15) up to the 8 turns.
//! Round r: (1) forward closure from the roots under the policy of round r-1 (round 0: the f94 greedy move; a state outside the
//! policy map also takes the f94 move), one move a state, states under visit 2^-CLOS_FLOOR not expanded; the expanded states are the
//! reach R. (2) backward solve over R with every legal move: a child outside R takes the border value, 0 for V_L (exit counts as a loss)
//! and 1 for V_U. V_L <= V* <= V_U at every state of R (Lean, 2026-11-25: monotone in the border; V_L is reached by playing argmax V_L
//! with exits as losses). (3) the new policy is argmax V_L (the old move kept on ties). Prints per round: |R|, the closure outcome
//! (won, dead, floor mass), the mean V_L and V_U over the roots, the share of R decisions certified (best V_L >= every other move's
//! V_U) and changed. FREE_ROUNDS (default 3). CLOS_SAMPLE / CLOS_OFFSET pick the roots. CLOS_NET and the f94 layout env are required.
use g2048::{blkt::fsym, board::Tables};
use rayon::prelude::*;
use std::collections::BTreeMap;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn mask(b: u64) -> u64 { let mut m = b; for i in 0..16 { if (b >> (4 * i)) & 15 >= 11 { m |= 15 << (4 * i); } } m }
fn key(b: u64) -> u64 { let m = mask(b); (0..8).map(|s| fsym(m, s)).min().unwrap() }
fn n11(x: u64) -> usize { (0..16).filter(|&c| (x >> (4 * c)) & 15 == 11).count() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect();
    let env = |k: &str, d: f64| std::env::var(k).ok().map_or(d, |v| v.parse().unwrap());
    let floor = 2f64.powf(-env("CLOS_FLOOR", 26.0)); let rounds = env("FREE_ROUNDS", 3.0) as usize;
    let net = g2048::net::Net::load_from_sum(&std::env::var("CLOS_NET").expect("CLOS_NET"), "8x6", 30720).0;
    let pool: Vec<u64> = pool.into_iter().skip(env("CLOS_OFFSET", 0.0) as usize).step_by(env("CLOS_SAMPLE", 1.0) as usize).collect();
    let walls = |b: u64| { let mut v: Vec<u64> = (0..16).map(|i| (b >> (4 * i)) & 15).collect(); v.sort_unstable_by(|x, y| y.cmp(x)); v[0] == 14 && v[1] == 13 && v[2] == 12 && v[3] == 11 && v[4] < 11 };
    let n0: usize = a[2].parse().unwrap(); let roots: Vec<u64> = pool.iter().copied().filter(|&b| walls(b)).take(n0).collect();
    let n = roots.len(); let w0 = 1.0 / n as f64;
    println!("{n} roots with the walls 16384 8192 4096 2048; floor 2^-{:.1}; small sum of the roots: mean {:.1}", -floor.log2(), roots.iter().map(|&b| (tsum(b) - 30720) as f64).sum::<f64>() / n as f64);
    let greedy = |b: u64| -> Option<usize> { (0..4).filter_map(|d| { let (x, r) = t.mv(b, d); if x == b { None } else { Some((r as f32 + net.v(x), d)) } }).max_by(|p, q| p.0.partial_cmp(&q.0).unwrap()).map(|p| p.1) };
    let mut pol: Vec<(u64, u8)> = Vec::new();
    for round in 0..rounds {
        let t0 = std::time::Instant::now();
        let mv_of = |k: u64, b: u64| -> Option<usize> {
            if let Ok(i) = pol.binary_search_by_key(&k, |x| x.0) { let d = pol[i].1 as usize; let (x, _) = t.mv(b, d); if x != b { return Some(d); } }
            greedy(b) };
        // (1) forward closure; R per layer: (key, board, move played) sorted by key
        let mut lay: BTreeMap<u64, Vec<(u64, u64, f64)>> = BTreeMap::new(); for &b in &roots { lay.entry(tsum(b)).or_default().push((key(b), b, w0)); }
        let merge = |mut v: Vec<(u64, u64, f64)>| { v.par_sort_unstable_by_key(|x| x.0); let mut m: Vec<(u64, u64, f64)> = Vec::with_capacity(v.len()); for x in v { if let Some(l) = m.last_mut() { if l.0 == x.0 { l.2 += x.2; continue; } } m.push(x); } m };
        let mut rset: Vec<(u64, Vec<(u64, u64, u8)>)> = Vec::new(); let (mut won, mut dead, mut fl) = (0f64, 0f64, 0f64);
        while let Some((&s, _)) = lay.iter().next() {
            let m = merge(lay.remove(&s).unwrap());
            let (v, low): (Vec<_>, Vec<_>) = m.into_iter().partition(|x| x.2 >= floor); fl += low.iter().map(|x| x.2).sum::<f64>();
            let dirs: Vec<Option<usize>> = v.par_iter().map(|&(k, b, _)| mv_of(k, b)).collect();
            let mut kids: Vec<(u64, u64, u64, f64)> = Vec::new(); let mut keep: Vec<(u64, u64, u8)> = Vec::with_capacity(v.len());
            for (i, &(k, b, w)) in v.iter().enumerate() {
                let Some(d) = dirs[i] else { dead += w; keep.push((k, b, 255)); continue; }; keep.push((k, b, d as u8));
                let (af, _) = t.mv(b, d); if n11(af) >= 2 { won += w; continue; }
                let ne = (0..16).filter(|&c| (af >> (4 * c)) & 15 == 0).count() as f64;
                for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9), (2u64, 0.1)] { let ch = af | tile << (4 * c); kids.push((s + 2 * tile, key(ch), ch, w * pp / ne)); } }
            }
            rset.push((s, keep));
            for (s2, k, b, w) in kids { lay.entry(s2).or_default().push((k, b, w)); }
            for x in lay.values_mut() { if x.len() > 1 << 22 { *x = merge(std::mem::take(x)); } }
        }
        let nr: usize = rset.iter().map(|x| x.1.len()).sum(); let t1 = t0.elapsed().as_secs_f64();
        // (2) backward solve: values (V_L, V_U) per layer, the layers of s+2 and s+4 kept
        let mut vals: BTreeMap<u64, Vec<(f32, f32)>> = BTreeMap::new(); let idx: BTreeMap<u64, usize> = rset.iter().enumerate().map(|(i, x)| (x.0, i)).collect();
        let (mut cert, mut chg, mut ndec) = (0u64, 0u64, 0u64); let mut newpol: Vec<(u64, u8)> = Vec::with_capacity(nr);
        let mut rootk: BTreeMap<u64, Vec<u64>> = BTreeMap::new(); for &b in &roots { rootk.entry(tsum(b)).or_default().push(key(b)); }
        let (mut rl, mut ru, mut rmiss) = (0f64, 0f64, 0usize);
        for li in (0..rset.len()).rev() {
            let (s, ref st) = rset[li];
            let look = |s2: u64, k: u64| -> (f32, f32) { match (idx.get(&s2), vals.get(&s2)) { (Some(&j), Some(vv)) => match rset[j].1.binary_search_by_key(&k, |x| x.0) { Ok(p) => vv[p], Err(_) => (0.0, 1.0) }, _ => (0.0, 1.0) } };
            let res: Vec<((f32, f32), u8, bool)> = st.par_iter().map(|&(_, b, played)| {
                if played == 255 { return ((0.0, 0.0), 255, true); }
                let mut q: Vec<(usize, f32, f32)> = Vec::with_capacity(4);
                for d in 0..4 { let (x, _) = t.mv(b, d); if x == b { continue; } if n11(x) >= 2 { q.push((d, 1.0, 1.0)); continue; }
                    let ne = (0..16).filter(|&c| (x >> (4 * c)) & 15 == 0).count() as f32; let (mut l, mut u) = (0f32, 0f32);
                    for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let (cl, cu) = look(s + 2 * tile, key(x | tile << (4 * c))); l += pp / ne * cl; u += pp / ne * cu; } }
                    q.push((d, l, u)); }
                let pl = q.iter().find(|x| x.0 == played as usize).map(|x| x.1).unwrap_or(-1.0);
                let best = q.iter().cloned().fold((played as usize, pl, 0f32), |acc, x| if x.1 > acc.1 + 1e-6 { x } else { acc });
                let bu = q.iter().map(|x| x.2).fold(0f32, f32::max); let bl = q.iter().map(|x| x.1).fold(0f32, f32::max);
                let ok = q.iter().all(|x| x.0 == best.0 || x.2 <= best.1);
                ((bl, bu), best.0 as u8, ok) }).collect();
            for (i, r) in res.iter().enumerate() { if r.1 != 255 { ndec += 1; cert += r.2 as u64; chg += (r.1 != st[i].2) as u64; newpol.push((st[i].0, r.1)); } }
            if let Some(rk) = rootk.get(&s) { for &k in rk { match st.binary_search_by_key(&k, |x| x.0) { Ok(p) => { rl += res[p].0 .0 as f64 * w0; ru += res[p].0 .1 as f64 * w0; } Err(_) => rmiss += 1 } } }
            vals.insert(s, res.into_iter().map(|r| r.0).collect());
            vals.retain(|&k, _| k <= s + 4);
        }
        assert!(rmiss == 0, "{rmiss} roots not in R");
        newpol.par_sort_unstable_by_key(|x| x.0); pol = newpol;
        println!("round {round}: R {nr} states ({ndec} decisions), {} layers; closure under the round's policy: won {won:.5} dead {dead:.5} under the floor {fl:.5}; roots V_L {rl:.5} V_U {ru:.5}; certified {:.4}, changed {:.4}; {t1:.0} s closure, {:.0} s solve",
            rset.len(), cert as f64 / ndec.max(1) as f64, chg as f64 / ndec.max(1) as f64, t0.elapsed().as_secs_f64() - t1);
    }
}
