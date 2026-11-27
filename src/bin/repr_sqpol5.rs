//! repr_sqpol5 DIR POOL [CAP] [OUT] (data agent 2026-11-27 06:50, coordinator 06:45 after Lean's correction): repr_sqpol3 with SQPOL_TIES=1.
//! A table board with code 0 (every legal move allowed: all moves tie within eps; UMask::advise gives None) is inside the domain, not an
//! exit. With SQPOL_LOAD, the loaded closure is extended layer by layer: a loaded exit board that the table locates (t.locate is Some) plays
//! its first legal move, and every new board is expanded the same way (advised moves; first legal move at a tie; exit only when t.locate
//! fails, or over the tile sum SQPOL_SUMCAP, default 32912). A missing layer cannot be told from a tie through UMask's public fields and
//! is followed as a tie (Lean: 27 of 50,948 base games spawn into one).
//! repr_sqpol3 DIR POOL [CAP] [OUT] (data agent 2026-11-27 05:50, coordinator 05:20): repr_sqpol2 plus a real value for exits.
//! SQPOL_EXITV="SUM:V,SUM:V,..." values an exit board (no advice) by its tile sum: the V of the largest SUM at or under the board's sum, 0
//! under the first SUM. Every policy also carries Xv, its valued exit mass, so V + Xv is its estimated real win. Policy 3 is now max V + Xv.
//! Use with SQPOL_LOAD (the closure of repr_sqpol2). OUT lines: board, then V exit dead Xv for each of the four policies.
//! repr_sqpol2 DIR POOL [CAP] [OUT] (data agent 2026-11-27 05:00): repr_sqpol with four ways to choose among the moves the table allows,
//! solved in one backward pass, each on its own values: 0 max V (repr_sqpol), 1 least death mass (ties to max V), 2 most death mass (the
//! worst choice among the allowed moves), 3 max V + exit mass (a hand-off to the rest of the player counted as a win). The table's own
//! solve values an exit like a death (0), so policy 1 and 3 ask what a death-averse choice among its allowed moves gives.
//! SQPOL_SAVE=file writes the forward closure (per layer: sum, count, boards, kinds); SQPOL_LOAD=file reads it in place of the forward pass.
//! OUT lines: board, then V exit dead for each of the four policies.
//! repr_sqpol DIR POOL [CAP] [OUT] (data agent 2026-11-27 03:45, coordinator 03:25 squeeze line): the exact value of the squeeze table
//! DIR (blku --maskout, e.g. blk/sq8y) when it plays its own moves, from the real boards of POOL. Real game, boards folded over the 8
//! symmetries. From each board only the moves the table allows (UMask::advise) are expanded, with every spawn. A move that makes the
//! table's win (its target tile, or with dup V two tiles of 2^V or more) is worth 1; a board without a legal move is 0; a board the table
//! gives no advice on (outside its list, its content cap or its tile-sum cap) is an exit, worth 0 as in the table's own solve.
//! Forward closure layer by tile sum (stops when a layer holds more than CAP states, default 200M), then the backward solve:
//! V = max over the allowed moves of the mean over the spawns. Prints the layers, then per POOL board: V, the exit mass under the
//! table's best play (probability of reaching a board without advice), the death mass, and with OUT writes "board V exit dead" lines.
//! 04:10: the allowed moves are kept from the forward pass (bits 2 to 5 of the node kind), so the backward pass asks the table nothing.
use g2048::blku::{UMask, doubled_t};
use g2048::board::Tables;
use g2048::net::syms;
use rayon::prelude::*;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn canon(b: u64) -> u64 { syms(b).into_iter().min().unwrap() }
fn has(b: u64, v: u64) -> bool { (0..16).any(|i| (b >> (4 * i)) & 15 == v) }
// node kinds: 0 expanded (advice), 1 exit (no advice), 2 dead
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let um = UMask::open(&a[1]);
    let (target, dup) = (um.t.target, um.t.dup);
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let cap: usize = a.get(3).map_or(200_000_000, |v| v.parse().unwrap()); let out = a.get(4).cloned();
    let win = |x: u64| has(x, target) || (dup > 0 && doubled_t(x, dup, target));
    let exv: Vec<(u64, f32)> = std::env::var("SQPOL_EXITV").ok().map_or(Vec::new(), |v| v.split(',').map(|p| { let (a, b) = p.split_once(':').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) }).collect());
    println!("exit values by tile sum: {exv:?}"); let ev = |b: u64| -> f32 { let s = tsum(b); exv.iter().filter(|x| x.0 <= s).last().map_or(0.0, |x| x.1) };
    let mut pend: std::collections::BTreeMap<u64, Vec<u64>> = std::collections::BTreeMap::new();
    for &b in &pool { pend.entry(tsum(b)).or_default().push(canon(b)); }
    let mut lay: Vec<(u64, Vec<u64>, Vec<u8>)> = Vec::new(); let (mut total, mut nexit, mut ndead, mut nmulti) = (0usize, 0usize, 0usize, 0usize); let t0 = std::time::Instant::now();
    if let Ok(f) = std::env::var("SQPOL_LOAD") { let d = std::fs::read(&f).unwrap(); let mut p = 0usize; let rd = |p: &mut usize| { let x = u64::from_le_bytes(d[*p..*p + 8].try_into().unwrap()); *p += 8; x };
        while p < d.len() { let s = rd(&mut p); let n = rd(&mut p) as usize; let b: Vec<u64> = d[p..p + 8 * n].chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); p += 8 * n;
            let k = d[p..p + n].to_vec(); p += n; total += n; nexit += k.iter().filter(|&&x| x == 1).count(); ndead += k.iter().filter(|&&x| x == 2).count(); nmulti += k.iter().filter(|&&x| (x >> 2).count_ones() > 1).count(); lay.push((s, b, k)); }
        pend.clear(); println!("loaded the closure from {f}: {total} states in {} layers ({:.0} s)", lay.len(), t0.elapsed().as_secs_f64()); }
    if std::env::var("SQPOL_TIES").map_or(false, |v| v == "1") {
        let sumcap: u64 = std::env::var("SQPOL_SUMCAP").map_or(32912, |v| v.parse().unwrap());
        let first = |b: u64| -> Option<usize> { (0..4).find(|&d| t.mv(b, d).0 != b) };
        let kind_of = |b: u64, s: u64| -> (u8, Vec<u64>) { let af: [u64; 4] = [0, 1, 2, 3].map(|d| t.mv(b, d).0); if af.iter().all(|&x| x == b) { return (2, Vec::new()); }
            let mut mm = [false; 4]; let mut tie = false;
            match um.advise(b, |d| af[d]) { Some(m) => mm = m, None => { if s > sumcap || um.t.locate(b).is_none() { return (1, Vec::new()); } mm[first(b).unwrap()] = true; tie = true; } }
            let mut ch = Vec::new(); let mut kd = 0u8;
            for d in 0..4 { if !mm[d] || af[d] == b { continue; } kd |= 1 << (2 + d); let x = af[d]; if win(x) { continue; }
                for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } ch.push(canon(x | 1 << (4 * c))); ch.push(canon(x | 2 << (4 * c))); } }
            let _ = tie; (kd, ch) };
        let mut lm: std::collections::BTreeMap<u64, (Vec<u64>, Vec<u8>)> = lay.drain(..).map(|(s, b, k)| (s, (b, k))).collect();
        let mut pn: std::collections::BTreeMap<u64, Vec<u64>> = std::collections::BTreeMap::new(); let (mut nfix, mut nnew, mut nex) = (0usize, 0usize, 0usize); let mut s = 0u64;
        loop {
            let a = lm.range(s..).next().map(|x| *x.0); let b2 = pn.range(s..).next().map(|x| *x.0);
            s = match (a, b2) { (Some(x), Some(y)) => x.min(y), (Some(x), None) => x, (None, Some(y)) => y, (None, None) => break };
            let (mut bs, mut ks) = lm.remove(&s).unwrap_or_default();
            let mut nw = pn.remove(&s).unwrap_or_default(); nw.par_sort_unstable(); nw.dedup(); nw.retain(|x| bs.binary_search(x).is_err());
            let fix: Vec<(usize, u8, Vec<u64>)> = (0..bs.len()).into_par_iter().filter(|&i| ks[i] == 1).filter_map(|i| { let (kd, ch) = kind_of(bs[i], s); if kd == 1 { None } else { Some((i, kd, ch)) } }).collect();
            let nk: Vec<(u8, Vec<u64>)> = nw.par_iter().map(|&b| kind_of(b, s)).collect();
            let mut c2: Vec<u64> = Vec::new(); let mut c4: Vec<u64> = Vec::new();
            nfix += fix.len(); for (i, kd, ch) in fix { ks[i] = kd; for x in ch { if tsum(x) == s + 2 { c2.push(x); } else { c4.push(x); } } }
            nnew += nw.len(); let mut nkk: Vec<u8> = Vec::with_capacity(nw.len());
            for (kd, ch) in nk { if kd == 1 { nex += 1; } nkk.push(kd); for x in ch { if tsum(x) == s + 2 { c2.push(x); } else { c4.push(x); } } }
            c2.par_sort_unstable(); c2.dedup(); c4.par_sort_unstable(); c4.dedup();
            if !c2.is_empty() { pn.entry(s + 2).or_default().extend(c2); } if !c4.is_empty() { pn.entry(s + 4).or_default().extend(c4); }
            if !nw.is_empty() { let mut z: Vec<(u64, u8)> = bs.into_iter().zip(ks).chain(nw.into_iter().zip(nkk)).collect(); z.par_sort_unstable_by_key(|x| x.0); bs = z.iter().map(|x| x.0).collect(); ks = z.iter().map(|x| x.1).collect(); }
            lay.push((s, bs, ks)); if lay.len() % 8 == 0 { println!("ties: layer sum {s} done, {nfix} tie boards followed, {nnew} new boards ({nex} of them exits) ({:.0} s)", t0.elapsed().as_secs_f64()); }
            s += 1;
        }
        total = lay.iter().map(|x| x.1.len()).sum(); nexit = lay.iter().map(|x| x.2.iter().filter(|&&k| k == 1).count()).sum(); ndead = lay.iter().map(|x| x.2.iter().filter(|&&k| k == 2).count()).sum();
        println!("ties followed: {nfix} loaded tie boards now play their first legal move, {nnew} new boards ({nex} exits); {total} states, {} layers, exits {nexit}, dead {ndead} ({:.0} s)", lay.len(), t0.elapsed().as_secs_f64()); }
    while let Some((&s, _)) = pend.iter().next() {
        let mut cur = pend.remove(&s).unwrap(); cur.par_sort_unstable(); cur.dedup(); total += cur.len();
        if cur.len() > cap { println!("layer sum {s}: {} states over the cap {cap}: stop ({total} so far)", cur.len()); return; }
        let res: Vec<(u8, u8, Vec<u64>)> = cur.par_iter().map(|&b| {
            let af: [u64; 4] = [0, 1, 2, 3].map(|d| t.mv(b, d).0); if af.iter().all(|&x| x == b) { return (2u8, 0u8, Vec::new()); }
            let Some(m) = um.advise(b, |d| af[d]) else { return (1u8, 0u8, Vec::new()); };
            let mut ch = Vec::new(); let mut k = 0u8; let mut kd = 0u8;
            for d in 0..4 { if !m[d] || af[d] == b { continue; } k += 1; kd |= 1 << (2 + d); let x = af[d]; if win(x) { continue; }
                for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } ch.push(canon(x | 1 << (4 * c))); ch.push(canon(x | 2 << (4 * c))); } }
            (kd, k, ch) }).collect();
        let mut kinds = Vec::with_capacity(cur.len()); let (mut c2, mut c4): (Vec<u64>, Vec<u64>) = (Vec::new(), Vec::new());
        for (kd, k, ch) in res { kinds.push(kd); if kd == 1 { nexit += 1; } if kd == 2 { ndead += 1; } if k > 1 { nmulti += 1; }   // kd: 1 exit, 2 dead, else the allowed moves in bits 2 to 5
            for x in ch { if tsum(x) == s + 2 { c2.push(x); } else { c4.push(x); } } }
        c2.par_sort_unstable(); c2.dedup(); c4.par_sort_unstable(); c4.dedup();
        if !c2.is_empty() { pend.entry(s + 2).or_default().extend(c2); } if !c4.is_empty() { pend.entry(s + 4).or_default().extend(c4); }
        if lay.len() % 8 == 0 { println!("layer sum {s}: {} states; {total} so far, exits {nexit}, dead {ndead}, several allowed moves {nmulti} ({:.0} s)", cur.len(), t0.elapsed().as_secs_f64()); }
        lay.push((s, cur, kinds));
    }
    println!("closure: {total} states in {} layers (sums {} to {}), exits {nexit}, dead {ndead}, boards with several allowed moves {nmulti}; {:.2} GB for keys and values ({:.0} s)",
        lay.len(), lay[0].0, lay.last().unwrap().0, total as f64 * 21.0 / 1e9, t0.elapsed().as_secs_f64());
    if let Ok(f) = std::env::var("SQPOL_SAVE") { use std::io::Write; let mut w = std::io::BufWriter::new(std::fs::File::create(&f).unwrap());
        for (s, b, k) in &lay { w.write_all(&s.to_le_bytes()).unwrap(); w.write_all(&(b.len() as u64).to_le_bytes()).unwrap(); for x in b { w.write_all(&x.to_le_bytes()).unwrap(); } w.write_all(k).unwrap(); }
        println!("closure saved to {f}"); }
    // backward: per state (V, exit mass, dead mass) under the table's best play
    type Q = [(f32, f32, f32, f32); 4]; let mut vals: std::collections::BTreeMap<u64, Vec<Q>> = std::collections::BTreeMap::new(); let idx: std::collections::HashMap<u64, usize> = lay.iter().enumerate().map(|(i, x)| (x.0, i)).collect();
    for li in (0..lay.len()).rev() {
        let (s, ref st, ref kinds) = lay[li];
        let look = |x: u64| -> Q { let s2 = tsum(x); let j = idx[&s2]; let p = lay[j].1.binary_search(&x).unwrap(); vals[&s2][p] };
        let v: Vec<Q> = st.par_iter().zip(kinds.par_iter()).map(|(&b, &kd)| {
            if kd == 1 { let e = ev(b); return [(0.0, 1.0, 0.0, e); 4]; } if kd == 2 { return [(0.0, 0.0, 1.0, 0.0); 4]; }
            let af: [u64; 4] = [0, 1, 2, 3].map(|d| t.mv(b, d).0); let mut best: Q = [(-1f32, 0f32, 0f32, 0f32); 4]; let mut init = [false; 4];
            for d in 0..4 { if (kd >> (2 + d)) & 1 == 0 || af[d] == b { continue; } let x = af[d];
                let q: Q = if win(x) { [(1.0, 0.0, 0.0, 0.0); 4] } else { let ne = (0..16).filter(|&c| (x >> (4 * c)) & 15 == 0).count() as f32; let mut q: Q = [(0f32, 0f32, 0f32, 0f32); 4];
                    for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } for (tile, p) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let y = look(canon(x | tile << (4 * c)));
                        for j in 0..4 { q[j].0 += p / ne * y[j].0; q[j].1 += p / ne * y[j].1; q[j].2 += p / ne * y[j].2; q[j].3 += p / ne * y[j].3; } } } q };
                for j in 0..4 { let (n, o) = (q[j], best[j]); let take = !init[j] || match j { 0 => n.0 > o.0, 1 => n.2 < o.2 - 1e-7 || (n.2 <= o.2 + 1e-7 && n.0 > o.0), 2 => n.2 > o.2 + 1e-7 || (n.2 >= o.2 - 1e-7 && n.0 > o.0), _ => n.0 + n.3 > o.0 + o.3 };
                    if take { best[j] = n; init[j] = true; } } }
            best }).collect();
        vals.insert(s, v); vals.retain(|&k, _| k <= s + 4); if li % 8 == 0 { println!("backward: layer sum {s} done ({:.0} s)", t0.elapsed().as_secs_f64()); }
    }
    let mut o = String::new(); let mut mv = [[0f64; 4]; 4];
    for &b in &pool { let c = canon(b); let s = tsum(c); let p = lay[idx[&s]].1.binary_search(&c).unwrap(); let v = vals.get(&s).map(|x| x[p]).unwrap_or([(f32::NAN, 0.0, 0.0, 0.0); 4]);
        o += &format!("{b:016x}"); for j in 0..4 { mv[j][0] += v[j].0 as f64; mv[j][1] += v[j].1 as f64; mv[j][2] += v[j].2 as f64; mv[j][3] += v[j].3 as f64; o += &format!(" {:.6} {:.6} {:.6} {:.6}", v[j].0, v[j].1, v[j].2, v[j].3); } o += "\n"; }
    let nm = ["max V", "least death", "most death", "max V + valued exit"]; let np = pool.len() as f64;
    for j in 0..4 { println!("{} boards, policy {j} ({}): mean V {:.4}, exit {:.4}, death {:.4}, valued exit {:.4}, estimated win V + valued exit {:.4}", pool.len(), nm[j], mv[j][0] / np, mv[j][1] / np, mv[j][2] / np, mv[j][3] / np, (mv[j][0] + mv[j][3]) / np); }
    println!("({:.0} s)", t0.elapsed().as_secs_f64());
    if let Some(f) = out { std::fs::write(&f, o).unwrap(); }
}
