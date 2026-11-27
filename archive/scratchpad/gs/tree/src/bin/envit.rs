//! envit: envelope policy iteration on real boards (journal 2026-11-13, MATH.md Proposition 135, Envelope.lean).
//!   envit WEIGHTS POOL T CAP ROUNDS EPS [POLICY_OUT|-] [AFTERSTATES_OUT]
//! Round 0: forward pass of the 1-ply network player from the boards of POOL (equal mass). The states reached with
//! mass >= T (at most CAP per layer, the heaviest) form the set E. Exact solve inside E: a move that makes the 32768
//! is worth 1, a state outside E is worth 0, every legal move is allowed. Round r >= 1: forward pass of the player
//! "the move of the table where the table has a positive value, else the 1-ply network". The states it visits with
//! mass >= T are added to E, and E is solved again. With EPS > 0 the forward passes explore: the chosen move keeps
//! the whole mass and every other move that the network values within G2048_ENVDELTA of its best move (default
//! 8000 score units, or 0.02 for a probability network) gets EPS times the mass on top, so that E holds, for the
//! solve, the alternatives where the network is unsure and the moves where the network and the table disagree.
//! (All other legal moves at EPS 0.01 gave more than 2e8 states in round 0, eval/envit16i.txt.) The mass of a growing pass is then a weight (visit probability times EPS per deviation), not a
//! probability: a state reached by k deviations enters E when its probability is above T / EPS^k. (A first version
//! took the EPS away from the chosen move: over 250 moves the on-policy states fell under the threshold and E
//! filled with junk, eval/envit16e.txt.) A last pass without exploration and without growth measures the final
//! table player. The value of the solve is a proved lower bound of the best possible win probability
//! (VE_le_V) and it can only grow with E (VE_mono). The mass "won" of the last pass is a lower bound of the win
//! rate of the table player with the 1-ply network outside: its true rate lies between won and won + leaked.
//! AFTERSTATES_OUT: training targets for a win-probability network. For every state of E and every legal move
//! that does not make the 32768, one record of 20 bytes: the afterstate (u64), its exact value inside E (f32), the
//! mass of the state in the last growing pass (f32, with the sign bit set on the first record of each state, so
//! that the records of one state can be grouped), and the reward of the move (f32).
//! G2048_DUMPOUT=x: only the afterstates with at most the share x of their successors (by probability) outside E are
//! written (default 1 = all). With the outside at 0 the value of an afterstate near the edge of E is too low, and
//! such records would teach a network that the edge is bad.
//! G2048_PROBNET=1: WEIGHTS is a win-probability network, the player takes the move with the highest value and
//! ignores the rewards. The solve then values the successors outside E by the network's value of the afterstate
//! (divided by G2048_PROBSCALE, default 1, and cut to 0..1) instead of 0, so that the table can choose to leave E
//! where the network says the outside is good, and the next round adds what it finds there. The table's moves
//! come from this solve. The column "proved" is the value of these moves with the outside at 0, which is still a
//! lower bound of the table player's win rate. G2048_NOBND=1 turns the boundary values off.
//! Set G2048_LOADFROM to the smallest tile sum of the boards and the table rule of the network (G2048_SUMSPLIT, ...).
use g2048::{board::Tables, net::Net, tb::Tb};
use std::os::unix::fs::FileExt as _;
/// G2048_ENVTB="SPEC:POLICY[:MAXP[:LOW]] ...": exact frames as in luck --tb, in the same order. Where the envelope
/// table has no move, the guide plays the frame move before the 1-ply network (the frames player as the guide).
static FR: std::sync::OnceLock<Vec<(Tb, std::fs::File, Option<std::fs::File>)>> = std::sync::OnceLock::new();
fn frame_move(t: &Tables, b: u64) -> Option<usize> {
    for (tb, f, lowf) in FR.get()? { if let Some((p, b2, ts)) = tb.norm(b) {
        if let Some(lf) = lowf { if tb.low_at(lf, p, b2) { continue; } }
        let d2 = tb.pol_at(f, p, b2); let a2 = t.mv(b2, d2).0;
        if a2 != b2 { for d in 0..4 { let (z, _) = t.mv(b, d); if z != b && (if ts == 0 { z } else { tb.apply(ts, z) }) == a2 { return Some(d); } } }
        return None; } }
    None }
use rayon::prelude::*;
use std::io::Write;

fn max_exp(b: u64) -> u64 { (0..16).map(|i| (b >> (4 * i)) & 15).max().unwrap() }
fn tsum(b: u64) -> u64 { g2048::net::tile_sum(b) }
#[derive(Default)]
struct Layer { b: Vec<u64>, v: Vec<f32>, vl: Vec<f32>, p: Vec<u8>, m: Vec<f32> }
type Bnd<'a> = Option<(&'a Net, f32)>;
/// G2048_BNDCAL=FILE: boundary values from measured win rates. Lines "band_lo value_lo p", bands and values ascending:
/// an afterstate outside E is worth p of the last line with band_lo <= its tile sum and value_lo <= its network
/// value, times G2048_BNDMUL (default 1). The printed values are then estimates, not bounds.
static CAL: std::sync::OnceLock<Vec<(u64, Vec<(f32, f32)>)>> = std::sync::OnceLock::new();
fn calv(c: &[(u64, Vec<(f32, f32)>)], s: u64, v: f32) -> f32 {
    let k = c.partition_point(|x| x.0 <= s).max(1) - 1; let r = &c[k].1; let j = r.partition_point(|x| x.0 <= v).max(1) - 1; r[j].1 }
fn squash(v: &mut Vec<(u64, f32)>) { v.par_sort_unstable_by_key(|x| x.0); let mut w = 0;
    for r in 0..v.len() { if w > 0 && v[w - 1].0 == v[r].0 { v[w - 1].1 += v[r].1; } else { v[w] = v[r]; w += 1; } } v.truncate(w); }
/// sorted union of a sorted list and a squashed layer, with the masses of the layer (0 for the other boards)
fn union(a: &[u64], c: &[(u64, f32)]) -> (Vec<u64>, Vec<f32>) { let mut o = Vec::with_capacity(a.len() + c.len()); let mut om = Vec::with_capacity(a.len() + c.len()); let (mut i, mut j) = (0, 0);
    while i < a.len() || j < c.len() { if j == c.len() || (i < a.len() && a[i] < c[j].0) { o.push(a[i]); om.push(0.0); i += 1; }
        else { if i < a.len() && a[i] == c[j].0 { i += 1; } o.push(c[j].0); om.push(c[j].1); j += 1; } } (o, om) }
/// value of an afterstate (the 32768 is not on it): (with the boundary estimate, with the outside at 0, share of the
/// successors outside E)
fn afval(l1: &Layer, l2: &Layer, af: u64, bnd: Bnd) -> (f32, f32, f32) { let (mut s, mut sl, mut ne, mut out) = (0f64, 0f64, 0u32, 0f64);
    for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } ne += 1;
        for (l, k, w) in [(l1, 1u64, 0.9f64), (l2, 2u64, 0.1f64)] {
            match l.b.binary_search(&(af | k << (4 * c))) { Ok(j) => { s += w * l.v[j] as f64; sl += w * l.vl[j] as f64; } Err(_) => out += w } } }
    if out > 0.0 { if let Some((n, sc)) = bnd { s += out * match CAL.get() { Some(c) => calv(c, tsum(af), n.v(af)), None => (n.v(af) / sc).clamp(0.0, 1.0) } as f64; } }
    ((s / ne as f64) as f32, (sl / ne as f64) as f32, (out / ne as f64) as f32) }

/// The move of the player on board b. Ok((afterstate, the other legal afterstates)), Err(true) = the 32768 is made,
/// Err(false) = no legal move. `ft` is set when the move comes from the table.
/// `delta` < 0: no exploration. Else the other afterstates are the moves the network values within delta of its best.
fn choose(t: &Tables, net: &Net, lay: &Layer, b: u64, ft: &mut bool, prob: bool, delta: f32) -> Result<(u64, [u64; 3], usize), bool> {
    let mut afs = [(0u64, f32::NEG_INFINITY); 4]; let mut pick = 4usize;
    if let Ok(k) = lay.b.binary_search(&b) { if k < lay.p.len() && lay.p[k] < 4 { *ft = true; pick = lay.p[k] as usize; } }
    if pick == 4 { if let Some(d) = frame_move(t, b) { pick = d; } }
    let need = pick == 4 || delta >= 0.0;      // the network values are needed
    for d in 0..4 { let (a, r) = t.mv(b, d); if a == b { continue; } if max_exp(a) == 15 { return Err(true); }
        afs[d] = (a, if !need { 0.0 } else if prob { net.v(a) } else { r as f32 + net.v(a) }); }
    let (mut best, mut bd) = (f32::NEG_INFINITY, 4usize); for d in 0..4 { if afs[d].1 > best { best = afs[d].1; bd = d; } }
    if bd == 4 { return Err(false); }
    if pick == 4 { pick = bd; }
    let (mut o, mut n) = ([0u64; 3], 0);
    if delta >= 0.0 { for d in 0..4 { if d != pick && afs[d].1 >= best - delta { o[n] = afs[d].0; n += 1; } } }
    Ok((afs[pick].0, o, n))
}

struct Stats { win: f64, dead: f64, leak: f64, leak_lo: f64, tab: f64, all: f64, added: u64 }

fn forward(t: &Tables, net: &Net, boards: &[u64], e: &mut Vec<Layer>, s0: usize, thr: f32, cap: usize, eps: f32, grow: bool) -> Stats {
    let li = |s: u64| (s as usize - s0) / 2; let i768 = if s0 < 32768 { (32768 - s0) / 2 } else { 0 };
    let mut layers: Vec<Vec<(u64, f32)>> = Vec::new(); let none = Layer::default(); let prob = std::env::var("G2048_PROBNET").is_ok();
    let sc: f32 = std::env::var("G2048_PROBSCALE").ok().map_or(1.0, |x| x.parse().unwrap());
    let delta: f32 = if eps > 0.0 { std::env::var("G2048_ENVDELTA").ok().map_or(if prob { 0.02 * sc } else { 8000.0 }, |x| x.parse().unwrap()) } else { -1.0 };
    for &b in boards { let i = li(tsum(b)); while layers.len() <= i { layers.push(Vec::new()); } layers[i].push((b, 1.0 / boards.len() as f32)); }
    let mut st = Stats { win: 0.0, dead: 0.0, leak: 0.0, leak_lo: 0.0, tab: 0.0, all: 0.0, added: 0 };
    let mut i = 0;
    while i < layers.len() {
        let mut cur = std::mem::take(&mut layers[i]); squash(&mut cur);
        let mut cut = thr;
        if cur.len() > cap { let mut m: Vec<f32> = cur.iter().map(|x| x.1).collect(); let k = m.len() - cap; m.select_nth_unstable_by(k, |p, q| p.partial_cmp(q).unwrap()); cut = cut.max(m[k]); }
        let lk = cur.iter().filter(|x| x.1 < cut).map(|x| x.1 as f64).sum::<f64>(); st.leak += lk; if i < i768 { st.leak_lo += lk; }
        cur.retain(|x| x.1 >= cut);
        if grow { while e.len() <= i { e.push(Layer::default()); } } while layers.len() <= i + 2 { layers.push(Vec::new()); }
        for chunk in cur.chunks(1 << 18) {
            let lay = e.get(i).unwrap_or(&none);
            let res: Vec<(f64, f64, f64, f64, Vec<(u64, f32)>, Vec<(u64, f32)>)> = chunk.par_chunks(1 << 12).map(|part| {
                let (mut w, mut d, mut tb, mut al, mut n1, mut n2) = (0f64, 0f64, 0f64, 0f64, Vec::new(), Vec::new());
                let mut spawn = |af: u64, m: f32| { let ne = (0..16).filter(|c| (af >> (4 * c)) & 15 == 0).count() as f32;
                    for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } n1.push((af | 1 << (4 * c), m * 0.9 / ne)); n2.push((af | 2 << (4 * c), m * 0.1 / ne)); } };
                for &(b, m) in part { let mut ft = false; al += m as f64;
                    match choose(t, net, lay, b, &mut ft, prob, delta) { Err(true) => w += m as f64, Err(false) => d += m as f64,
                        Ok((af, o, n)) => { spawn(af, m); if eps > 0.0 { for k in 0..n { spawn(o[k], m * eps); } } } }
                    if ft { tb += m as f64; } }
                (w, d, tb, al, n1, n2) }).collect();
            for (w, d, tb, al, n1, n2) in res { st.win += w; st.dead += d; st.tab += tb; st.all += al; layers[i + 1].extend(n1); layers[i + 2].extend(n2); }
            for j in [i + 1, i + 2] { if layers[j].len() > 32 << 20 { squash(&mut layers[j]); } }
        }
        if grow { let (nb, nm) = union(&e[i].b, &cur); st.added += (nb.len() - e[i].b.len()) as u64; e[i] = Layer { b: nb, v: Vec::new(), vl: Vec::new(), p: Vec::new(), m: nm }; }
        if layers[i + 1..].iter().all(|l| l.is_empty()) { break; }
        i += 1;
    }
    st
}

/// exact solve inside E, last layer first
fn solve(t: &Tables, e: &mut Vec<Layer>, bnd: Bnd) {
    for i in (0..e.len()).rev() {
        let none = Layer::default(); let (l1, l2) = (e.get(i + 1).unwrap_or(&none), e.get(i + 2).unwrap_or(&none));
        let res: Vec<(f32, u8, f32)> = e[i].b.par_iter().map(|&b| { let (mut best, mut bd, mut bl) = (0f32, 4u8, 0f32);
            for d in 0..4 { let (af, _) = t.mv(b, d); if af == b { continue; }
                let v = if max_exp(af) == 15 { (1.0, 1.0, 0.0) } else { afval(l1, l2, af, bnd) };
                if v.0 > best { best = v.0; bd = d as u8; bl = v.1; } }
            (best, bd, bl) }).collect();
        e[i].v = res.iter().map(|x| x.0).collect(); e[i].p = res.iter().map(|x| x.1).collect(); e[i].vl = res.iter().map(|x| x.2).collect();
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let net = Net::load(&a[1], "8x6");
    let boards: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let thr: f32 = a[3].parse().unwrap(); let cap: usize = a[4].parse::<f64>().unwrap() as usize; let rounds: usize = a[5].parse().unwrap(); let eps: f32 = a[6].parse().unwrap();
    let s0 = boards.iter().map(|&b| tsum(b)).min().unwrap() as usize; let li = |s: u64| (s as usize - s0) / 2;
    let i768 = if s0 < 32768 { (32768 - s0) / 2 } else { 0 };     // first layer at tile sum 32768
    let mut e: Vec<Layer> = Vec::new(); let t0 = std::time::Instant::now();
    let sc: f32 = std::env::var("G2048_PROBSCALE").ok().map_or(1.0, |x| x.parse().unwrap());
    if let Ok(f) = std::env::var("G2048_BNDCAL") { let mul: f32 = std::env::var("G2048_BNDMUL").ok().map_or(1.0, |x| x.parse().unwrap());
        let mut c: Vec<(u64, Vec<(f32, f32)>)> = Vec::new();
        for l in std::fs::read_to_string(&f).unwrap().lines() { let w: Vec<&str> = l.split_whitespace().collect(); if w.len() < 3 { continue; }
            let (b, v, q): (u64, f32, f32) = (w[0].parse().unwrap(), w[1].parse().unwrap(), w[2].parse().unwrap());
            if c.last().map_or(true, |x| x.0 != b) { c.push((b, Vec::new())); } c.last_mut().unwrap().1.push((v, (q * mul).clamp(0.0, 1.0))); }
        println!("boundary from measured win rates: {} bands from tile sum {}, scale {}", c.len(), c[0].0, mul); CAL.set(c).unwrap(); }
    if let Ok(v) = std::env::var("G2048_ENVTB") { let fr: Vec<_> = v.split_whitespace().map(|x| { let p: Vec<&str> = x.split(':').collect();
            (Tb::load(p[0], p.get(2).filter(|x| !x.is_empty()).map_or(usize::MAX, |x| x.parse().unwrap())), std::fs::File::open(p[1]).unwrap(), p.get(3).map(|x| std::fs::File::open(x).unwrap())) }).collect();
        println!("guide: {} exact frames, then the 1-ply network", fr.len()); FR.set(fr).ok().unwrap(); }
    let bnd: Bnd = if (std::env::var("G2048_PROBNET").is_ok() || CAL.get().is_some()) && std::env::var("G2048_NOBND").is_err() { Some((&net, sc)) } else { None };
    let mean = |e: &Vec<Layer>, est: bool| -> f64 { boards.iter().map(|&b| { let l = &e[li(tsum(b))]; match l.b.binary_search(&b) { Ok(k) => (if est { l.v[k] } else { l.vl[k] }) as f64, Err(_) => 0.0 } }).sum::<f64>() / boards.len() as f64 };
    println!("{} start boards, tile sum from {}, mass threshold {:e}, at most {} states per layer, {} rounds after round 0, exploration {}", boards.len(), s0, thr, cap, rounds, eps);
    println!("round   states in E   below 32768   added   | forward: won      dead      leaked (below 32768)   by the table | value inside E: proved, with boundary estimates   seconds");
    for r in 0..=rounds {
        let st = forward(&t, &net, &boards, &mut e, s0, thr, cap, eps, true);
        solve(&t, &mut e, bnd);
        let (val, vest) = (mean(&e, false), mean(&e, true));
        let n: usize = e.iter().map(|l| l.b.len()).sum(); let nlo: usize = e.iter().take(i768).map(|l| l.b.len()).sum();
        println!("{:5}   {:11}   {:11}   {:9} | {:.6}   {:.6}   {:.6} ({:.6})   {:.4} | {:.6}   {:.6}   {:.0}", r, n, nlo, st.added, st.win, st.dead, st.leak, st.leak_lo, st.tab / st.all.max(1e-30), val, vest, t0.elapsed().as_secs_f64());
        std::io::stdout().flush().unwrap();
    }
    let st = forward(&t, &net, &boards, &mut e, s0, thr, cap, 0.0, false);
    println!("final table player, no exploration: won {:.6}   dead {:.6}   leaked {:.6} ({:.6} below 32768)   by the table {:.4}   {:.0} s", st.win, st.dead, st.leak, st.leak_lo, st.tab / st.all.max(1e-30), t0.elapsed().as_secs_f64());
    // how often the 1-ply network already plays the table's move, and what its other picks cost (exact values inside
    // E): the size of a table of exceptions. Counted over the states the last growing pass visited, by state and by
    // mass, for regret thresholds 0, 1e-4, 1e-3, 1e-2.
    { let prob = std::env::var("G2048_PROBNET").is_ok(); let none = Layer::default();
      let (mut cnt, mut cm) = ([0u64; 5], [0f64; 5]);
      for i in 0..e.len() { let (l1, l2) = (e.get(i + 1).unwrap_or(&none), e.get(i + 2).unwrap_or(&none)); let lay = &e[i];
        let r: Vec<(u8, f32)> = (0..lay.b.len()).into_par_iter().map(|k| { if lay.p[k] >= 4 || lay.m[k] <= 0.0 { return (9, 0.0); } let b = lay.b[k];
            let (mut bn, mut dn, mut win) = (f32::NEG_INFINITY, 4usize, false);
            for d in 0..4 { let (af, rw) = t.mv(b, d); if af == b { continue; } if max_exp(af) == 15 { win = true; break; }
                let v = if prob { net.v(af) } else { rw as f32 + net.v(af) }; if v > bn { bn = v; dn = d; } }
            if win || dn == 4 { return (9, 0.0); }
            let reg = if dn == lay.p[k] as usize { 0.0 } else { lay.v[k] - afval(l1, l2, t.mv(b, dn).0, bnd).0 };
            (if dn == lay.p[k] as usize { 0 } else if reg <= 1e-4 { 1 } else if reg <= 1e-3 { 2 } else if reg <= 1e-2 { 3 } else { 4 }, lay.m[k]) }).collect();
        for (c, m) in r { if c < 9 { cnt[c as usize] += 1; cm[c as usize] += m as f64; } } }
      let (n, m): (u64, f64) = (cnt.iter().sum(), cm.iter().sum());
      println!("1-ply network against the table on {} visited states: same move {:.2}% of states ({:.2}% by mass) | other move with regret up to 1e-4: {:.2}% ({:.2}%), up to 1e-3: {:.2}% ({:.2}%), up to 1e-2: {:.2}% ({:.2}%), above: {:.2}% ({:.2}%)", n,
        100.0 * cnt[0] as f64 / n as f64, 100.0 * cm[0] / m, 100.0 * cnt[1] as f64 / n as f64, 100.0 * cm[1] / m, 100.0 * cnt[2] as f64 / n as f64, 100.0 * cm[2] / m,
        100.0 * cnt[3] as f64 / n as f64, 100.0 * cm[3] / m, 100.0 * cnt[4] as f64 / n as f64, 100.0 * cm[4] / m); }
    if let Some(p) = a.get(7).filter(|p| p.as_str() != "-") { let mut o = std::io::BufWriter::with_capacity(1 << 24, std::fs::File::create(p).unwrap()); let mut n = 0u64;
        for l in &e { for (k, &b) in l.b.iter().enumerate() { if l.p[k] < 4 { o.write_all(&b.to_le_bytes()).unwrap(); o.write_all(&[l.p[k]]).unwrap(); n += 1; } } }
        println!("wrote {n} moves to {p}"); }
    if let Some(p) = a.get(8) { let mut o = std::io::BufWriter::with_capacity(1 << 24, std::fs::File::create(p).unwrap()); let mut n = 0u64; let none = Layer::default();
        let dout: f32 = std::env::var("G2048_DUMPOUT").ok().map_or(1.0, |x| x.parse().unwrap());
        for i in 0..e.len() { let (l1, l2) = (e.get(i + 1).unwrap_or(&none), e.get(i + 2).unwrap_or(&none));
            let rec: Vec<[(u64, f32, f32); 4]> = e[i].b.par_iter().map(|&b| { let mut q = [(0u64, 0f32, 0f32); 4];
                for d in 0..4 { let (af, r) = t.mv(b, d); if af != b && max_exp(af) != 15 { let v = afval(l1, l2, af, bnd); if v.2 <= dout { q[d] = (af, v.0, r as f32); } } } q }).collect();
            for (k, q) in rec.iter().enumerate() { let mut first = true;
                for &(af, v, r) in q { if af != 0 { let m = if first { -e[i].m[k] } else { e[i].m[k] }; first = false;
                    o.write_all(&af.to_le_bytes()).unwrap(); o.write_all(&v.to_le_bytes()).unwrap(); o.write_all(&m.to_le_bytes()).unwrap(); o.write_all(&r.to_le_bytes()).unwrap(); n += 1; } } } }
        println!("wrote {n} afterstates (board, value, mass of the state, reward: 20 bytes) to {p}"); }
}
