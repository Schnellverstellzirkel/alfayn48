//! The squeeze ladder of a player (MATH.md, "The squeeze ladder").
//! A rung: in some orientation the top row holds four different tiles in falling order, the two largest other tiles are
//! different, smaller than the top row and sit in the second row (the walls A > B = 2^G), and the ten other cells are
//! below 2^G (sqpol::frame). This is a state of the sliding squeeze with parameter G whatever the six tiles are.
//! A rung is climbed when the game later makes another 2^G tile and merges it with B (the sum of the tiles of at least
//! 2^(G+1) grows by 2^(G+1)).
//! The program also prints the survival of the games on the sum clock: the share of games whose tile sum reaches
//! 32768 - 2^e (first table) and 32768 - 2^e - 2^j (second table).
//! ladder WEIGHTS NET GAMES SEED PLY [G:POLICY,G:POLICY,...,dg:K]
//! dg:K: the second arm asks the network about the downgraded board (MATH.md, "Downgrading"): take the largest tile
//! value 2^e that is missing under the largest tile, with all larger tiles different and no move making a 2^e tile,
//! and halve every tile above it. Up to K times.
//! G:POLICY:VALUES:THETA:DELTA: with a values file the policy is gated. In a frame whose table value is below THETA the
//! network decides. Otherwise the network's move is kept when the table value of its afterstate is within DELTA of the
//! value of the state, and the stored move is played when it is not (or when the network's move leaves the frame).
//! cG:POLICY:VALUES[:THETA[:DELTA]]: a chained table (src/bin/sq3c.rs) for the rung with the walls 2^(G+2) and 2^G. After its goal
//! tile the move whose afterstate is worth the most in the table of G + 1 merges the tile with B.
//! s:TOP:WA:WB:POLICY: a score-mode table (src/bin/sq3s.rs) for the frame with the top row TOP (four hex digits, left to
//! right) and the walls 2^WA and 2^WB. It plays every board of that frame. Several can be given.
//! t3:E, t4:E, amin:E: the tables play only where the third and the fourth tile of the top row and the wall A are at least 2^E.
//! acct:1: only the network plays and the tables price its moves (loss accounting, MATH.md Lemma 34).
//! With policies (files of src/bin/sq3l.rs) a second arm plays the same seeds: inside a rung with a policy for its G the
//! policy decides, and after a safe goal tile the scripted collapse is played for as long as it merges.
use g2048::{board::*, net::{Net, syms}, search::Search, sqpol::{SlidePol, collapse_move, frame, safe_goal}};
use rayon::prelude::*;
use std::collections::BTreeMap;
fn nib(b: u64, c: usize) -> u64 { (b >> (4 * c)) & 0xF }
fn big(b: u64, e: u64) -> u64 { (0..16).map(|c| nib(b, c)).filter(|&x| x >= e).map(|x| 1u64 << x).sum() }
#[derive(Clone, Default)] struct Game { rungs: Vec<(u64, bool, bool, f32)>, gated: [u32; 16], netok: [u32; 16], max: u32, sum: u64, moves: [u32; 16], differ: [u32; 16], unusable: [u32; 16], goals: [u32; 16], safe: [u32; 16], step0: u32, dg: u32, dgdiff: u32, last: u64, depth: u32, merged: u32, nomerge: u32, acct: Vec<Acct>, bad: u32, coll: Vec<(u64, bool)>, score: u64, smoves: u32, sdiff: u32, sexit: u32, sx: Vec<(u64, f32, f64, bool)> }
/// loss accounting of one rung in one game (MATH.md Lemma 34): key, table value at the first entry, sum of the gaps of the moves inside the table,
/// sum of the spawn steps, and by kind of exit (safe goal, other goal, forced break, chosen break, other): count, table value at the decision, value found after it
#[derive(Clone, Default)] struct Acct { key: u64, v0: f64, gaps: f64, noise: f64, moves: u32, exits: [[f64; 3]; 5] }
/// the gap of a board: the largest e under the largest tile such that no tile is 2^e, the tiles above 2^e are all
/// different and no move makes a 2^e tile
fn gap(b: u64, t: &Tables, emin: u64) -> Option<u64> {
    let has = |x: u64, e: u64| (0..16).any(|c| nib(x, c) == e);
    let after: Vec<u64> = (0..4).map(|d| t.mv(b, d).0).filter(|&x| x != b).collect();
    let m = max_exp(b) as u64;
    for e in (emin..m).rev() {
        if (0..16).filter(|&c| nib(b, c) == e + 1).count() > 1 { return None; }
        if !has(b, e) && !after.iter().any(|&x| has(x, e)) { return Some(e); }
    }
    None
}
fn downgrade(b: u64, e: u64) -> u64 { let mut y = b; for c in 0..16 { if nib(b, c) > e { y -= 1u64 << (4 * c); } } y }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap(); let ply: u32 = a[5].parse().unwrap();
    let mut pols: Vec<Option<SlidePol>> = (0..16).map(|_| None).collect();
    let mut theta = [0.0f32; 16]; let mut delta = [0.0f32; 16];
    let mut cpol: Option<SlidePol> = None; let mut cth = 0.0f32; let mut cde = 0.0f32;   // cG:POLICY:VALUES[:THETA[:DELTA]] = chained table (src/bin/sq3c.rs) for the rung with walls 2^(G+2) and 2^G
    let mut spols: Vec<(u64, SlidePol)> = vec![];   // s:TOP:WA:WB:POLICY = score-mode table (src/bin/sq3s.rs) of one frame, key = top row | WA << 16 | WB << 20
    let (mut t3, mut t4, mut amin) = (0u64, 0u64, 0u64);   // t3:E, t4:E, amin:E = the tables play only where the third and fourth tile of the top row and the wall A are at least 2^E
    let dumpn: u64 = std::env::var("ACCT_DUMP").ok().and_then(|v| v.parse().ok()).unwrap_or(0);   // print the boards after the chosen breaks of the first games
    let mut acctc = false;   // acct:2 = the outcome of a rung is its whole collapse (the first missing tile above B is made), not the merge with B
    let mut acct = false;   // acct:1 = only the network plays, the tables price its moves (loss accounting)
    let mut dgk = 0; let mut emin = 3u64; let mut dgmax = 0u32; let mut dgf = 0u64;   // dgf:G = downgrade only inside a two-wall frame with B of at least 2^G, at a gap above B
      // dg:K:EMIN:MAX = up to K downgrades, gaps of at least 2^EMIN, only when the largest tile is at least 2^MAX
    if a.len() > 6 { for s in a[6].split(',') { let (g, f) = s.split_once(':').unwrap(); if g == "dgf" { dgf = f.parse().unwrap(); dgk = 1; continue; } if g == "acct" { acct = true; acctc = f == "2"; continue; }
        if g == "s" { let v: Vec<&str> = f.split(':').collect(); let tp: Vec<u64> = v[0].chars().map(|c| c.to_digit(16).unwrap() as u64).collect(); let (wa, wb): (u64, u64) = (v[1].parse().unwrap(), v[2].parse().unwrap());
            spols.push((tp[0] | tp[1] << 4 | tp[2] << 8 | tp[3] << 12 | wa << 16 | wb << 20, SlidePol::new(wb, [tp[0], tp[1], tp[2], tp[3]], wa, wb, v[3]))); continue; } if g == "t3" { t3 = f.parse().unwrap(); continue; } if g == "t4" { t4 = f.parse().unwrap(); continue; } if g == "amin" { amin = f.parse().unwrap(); continue; } if g == "dg" { let v: Vec<u64> = f.split(':').map(|x| x.parse().unwrap()).collect(); dgk = v[0]; if v.len() > 1 { emin = v[1]; } if v.len() > 2 { dgmax = v[2] as u32; } continue; }
        if let Some(cg) = g.strip_prefix('c') { let v: Vec<&str> = f.split(':').collect(); cpol = Some(SlidePol::new(cg.parse().unwrap(), [15, 14, 13, 12], 11, 10, v[0]).with_values(v[1]));
            if v.len() > 2 { cth = v[2].parse().unwrap(); } if v.len() > 3 { cde = v[3].parse().unwrap(); } continue; }
        let g: u64 = g.parse().unwrap(); let v: Vec<&str> = f.split(':').collect(); let mut pol = SlidePol::new(g, [15, 14, 13, 12], 11, 10, v[0]);
        if v.len() > 1 { pol = pol.with_values(v[1]); } if v.len() > 2 { theta[g as usize] = v[2].parse().unwrap(); } if v.len() > 3 { delta[g as usize] = v[3].parse().unwrap(); }
        pols[g as usize] = Some(pol); } }
    let arms = if a.len() > 6 && !acct { 2 } else { 1 };
    let res: Vec<Vec<Game>> = (0..games).into_par_iter().map(|gi| { (0..arms).map(|arm| {
        Search::clear_cache(); let s = Search::new(&net, &t); let mut rng = Rng(seed ^ (gi * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng);
        let mut o = Game::default(); let mut open: Vec<(usize, u64, u64)> = vec![];   // open: (index, G, target sum)
        let mut script: Option<(u64, u64)> = None;   // (G, step)
        let mut merge: Option<u64> = None;   // G of the chained rung whose goal tile was just made
        let mut show = 0u32;
        let mut open2: Vec<(usize, u64, u64)> = vec![];   // (index in coll, m, target sum of the tiles of at least 2^m): the collapse of the rung makes the first missing tile 2^m above B
        let mut prev: Option<(u64, f64)> = None; let mut pending: Vec<(u64, f64, usize)> = vec![];   // accounting: (key, table value of the last afterstate), exits waiting for what comes after
        o.depth = 15;
        loop {
            let mut x = None;
            { let mut d = 15u32; while d > 1 && (0..16).any(|c| nib(b, c) == d as u64 - 1) { d -= 1; } if d < o.depth { o.depth = d; } }   // the chain 16384 .. 2^d is on the board (d = 15: no 16384)
            if let Some((g, k)) = script {
                let (z, e) = collapse_move(&t, b, k, g, g);
                if z != b && e == g + 1 + k { x = Some(z); script = if k < 5 { Some((g, k + 1)) } else { None }; } else { if k == 0 { o.step0 += 1; } script = None; }
            }
            if let Some(g) = merge.take() {
                // merge the goal tile with B: the move whose afterstate is worth the most in the next table
                let mut best: Option<(f32, u64)> = None;
                for d in 0..4 { let z = t.mv(b, d).0; if z == b { continue; } if let Some((yz, ea, eb)) = frame(z) { if eb == g + 1 {
                    let q = pols[eb as usize].as_ref().filter(|p| p.has_values()).and_then(|p| p.after_at(yz, ea, eb)).unwrap_or(0.0);
                    if best.is_none_or(|x| q > x.0) { best = Some((q, z)); } } } }
                if let Some((_, z)) = best { x = Some(z); o.merged += 1; } else { o.nomerge += 1; }
            }
            let chain = |ea: u64, eb: u64| cpol.as_ref().filter(|p| p.g == eb && ea == eb + 2);
            if x.is_none() && arm == 1 && !spols.is_empty() { if let Some((y, ea, eb)) = frame(b) { let key = (y & 0xFFFF) | ea << 16 | eb << 20;
                if let Some((_, sp)) = spols.iter().find(|p| p.0 == key) { if let Some(d) = sp.lookup_at(y, ea, eb) { let z = t.mv(y, d).0;
                    if z != y { o.smoves += 1; if s.choose(y, ply).map(|c| c.0) != Some(z) { o.sdiff += 1; } if z & 0xFFFF != y & 0xFFFF { o.sexit += 1; } x = Some(z); } } } } }
            if x.is_none() && arm == 1 { if let Some((y, ea, eb)) = frame(b).filter(|f| nib(f.0, 2) >= t3 && nib(f.0, 3) >= t4 && f.1 >= amin) { if let Some(pol) = chain(ea, eb).or(pols[eb as usize].as_ref()) {
                let gi = eb as usize; let ischain = chain(ea, eb).is_some(); let (th, de) = if ischain { (cth, cde) } else { (theta[gi], delta[gi]) };
                let zt = t.mv(y, pol.lookup_at(y, ea, eb).unwrap()).0;
                let isgoal = |z: u64| (4..16).filter(|&c| nib(z, c) >= eb).count() >= 3;
                let inside = |z: u64| z != y && z & 0xFFFF == y & 0xFFFF && (isgoal(z) || pol.place_at(z, ea, eb).is_some());
                if inside(zt) {
                    let zn = s.choose(y, ply).map(|c| c.0); let mut z = zt; let mut table = true;
                    if pol.has_values() {
                        let v = pol.value_at(y, ea, eb).unwrap();
                        if v < th { table = false; o.gated[gi] += 1; }
                        else if let Some(zn) = zn { if zn != zt && inside(zn) {
                            let q = if isgoal(zn) { if ischain { -1.0 } else if safe_goal(zn, y & 0xFFFF, ea, eb, eb) { 1.0 } else { 0.0 } } else { pol.after_at(zn, ea, eb).unwrap_or(0.0) };
                            if q >= v - de { z = zn; o.netok[gi] += 1; } } }
                    }
                    if table {
                        o.moves[gi] += 1; if zn != Some(z) { o.differ[gi] += 1; }
                        if isgoal(z) { o.goals[gi] += 1; if ischain { merge = Some(eb); } else if safe_goal(z, y & 0xFFFF, ea, eb, eb) { o.safe[gi] += 1; script = Some((eb, 0)); } }
                        x = Some(z);
                    }
                } else { o.unusable[gi] += 1; }
            } } }
            if x.is_none() && arm == 1 && dgk > 0 && max_exp(b) >= dgmax {
                let mut emin = emin; let mut dgk = dgk; if dgf > 0 { match frame(b) { Some(f) if f.2 >= dgf => emin = f.2 + 1, _ => dgk = 0 } }
                let mut y = b; let mut k = 0; while k < dgk { let Some(e) = gap(y, &t, emin) else { break }; y = downgrade(y, e); k += 1; }
                if k > 0 { o.dg += 1; if let Some(c) = s.choose(y, ply) { let z = t.mv(b, c.2).0; if s.choose(b, ply).map(|q| q.0) != Some(z) { o.dgdiff += 1; } x = Some(z); } }
            }
            if x.is_none() { x = s.choose(b, ply).map(|c| c.0); }
            if acct {
                let fr = frame(b).and_then(|(y, ea, eb)| { let pol = chain(ea, eb).or(pols[eb as usize].as_ref()).filter(|p| p.has_values())?; let v = pol.value_at(y, ea, eb)?; Some((y, ea, eb, pol, v as f64)) });
                if let Some((y, ea, eb, pol, v)) = fr {
                    let top = y & 0xFFFF; let key = top | ea << 16 | eb << 20;
                    let i = match o.acct.iter().position(|r| r.key == key) { Some(i) => i, None => { o.acct.push(Acct { key, v0: v, ..Default::default() }); if prev.is_some() { o.bad += 1; prev = None; } o.acct.len() - 1 } };
                    if let Some((k, q)) = prev.take() { if k == key { o.acct[i].noise += v - q; } else { o.bad += 1; } }
                    else if let Some(p) = pending.iter().position(|p| p.0 == key) { let (_, vd, ty) = pending.swap_remove(p); let e = &mut o.acct[i].exits[ty]; e[0] += 1.0; e[1] += vd; e[2] += v; }
                    else if o.acct[i].moves > 0 { o.bad += 1; }
                    if let Some(x) = x {
                        o.acct[i].moves += 1;
                        let si = syms(b).into_iter().position(|q| q == y).unwrap(); let zn = syms(x)[si];
                        let isgoal = (4..16).filter(|&c| nib(zn, c) >= eb).count() >= 3;
                        let forced = !(0..4).any(|d| { let z = t.mv(y, d).0; z != y && z & 0xFFFF == top });
                        if zn & 0xFFFF != top { pending.push((key, v, if forced { 2 } else { 3 })); if !forced && gi < dumpn && show == 0 { show = 9; eprintln!("game {gi}: chosen break, table value {v:.3}, walls {} {}", 1u32 << ea, 1u32 << eb); } }
                        else if isgoal { pending.push((key, v, if chain(ea, eb).is_none() && safe_goal(zn, top, ea, eb, eb) { 0 } else { 1 })); }
                        else if let Some(q) = pol.after_at(zn, ea, eb) { o.acct[i].gaps += v - q as f64; prev = Some((key, q as f64)); }
                        else { pending.push((key, v, 4)); }
                    }
                } else if let Some((k, q)) = prev.take() { pending.push((k, q, 4)); }
            }
            if show > 0 { show -= 1; let mut l = String::new(); for r in 0..4 { for c in 0..4 { let e = nib(b, 4 * r + c); l += &format!("{:>6}", if e == 0 { 0 } else { 1u32 << e }); } l += "\n"; } eprintln!("game {gi}, frame {}\n{l}", frame(b).is_some()); }
            let Some(x) = x else { break };
            if max_exp(x) >= 15 { b = x; break; }
            let sk = if spols.is_empty() { None } else { frame(b).map(|f| (f.0 & 0xFFFF) | f.1 << 16 | f.2 << 20).filter(|k| spols.iter().any(|p| p.0 == *k)) };
            o.score += (0..4).map(|d| t.mv(b, d)).find(|m| m.0 == x).or_else(|| syms(b).into_iter().find_map(|q| (0..4).map(|d| t.mv(q, d)).find(|m| m.0 == x))).map_or(0, |m| m.1 as u64);
            // an exit of a score-mode frame: the network value of the afterstate, to compare with the score made after it
            if let Some(k) = sk { if frame(x).map(|f| (f.0 & 0xFFFF) | f.1 << 16 | f.2 << 20) != Some(k) { let top = syms(x).into_iter().any(|q| q & 0xFFFF == k & 0xFFFF); o.sx.push((k, net.v(x), o.score as f64, top)); } }
            b = spawn(x, &mut rng);
            if max_exp(b) < 13 { continue; }
            if let Some((y, ea, eb)) = frame(b) { if eb >= 7 {
                let key = (y & 0xFFFF) | ea << 16 | eb << 20;
                if !o.coll.iter().any(|r| r.0 == key) { let mut m = eb + 1; while m == ea || (0..4).any(|c| nib(y, c) == m) { m += 1; } open2.push((o.coll.len(), m, big(b, m) + (1 << m))); o.coll.push((key, false)); }
                if !o.rungs.iter().any(|r| r.0 == key) { open.push((o.rungs.len(), eb, big(b, eb + 1) + (2 << eb))); let col = |e: u64| (4..8).find(|&c| nib(y, c) == e).unwrap(); let ev = chain(ea, eb).or(pols[eb as usize].as_ref()).filter(|p| p.has_values()).and_then(|p| p.value_at(y, ea, eb)).unwrap_or(f32::NAN); o.rungs.push((key, col(eb) < col(ea), false, ev)); }
            } }
            open.retain(|&(i, g, target)| if big(b, g + 1) >= target { o.rungs[i].2 = true; false } else { true });
            open2.retain(|&(i, m, target)| if big(b, m) >= target { o.coll[i].1 = true; false } else { true });
        }
        for &(i, g, target) in &open { if big(b, g + 1) >= target { o.rungs[i].2 = true; } }
        for &(i, m, target) in &open2 { if big(b, m) >= target { o.coll[i].1 = true; } }
        if let Some((k, q)) = prev.take() { pending.push((k, q, 4)); }
        for (k, vd, ty) in pending { let won = if acctc { o.coll.iter().any(|r| r.0 == k && r.1) } else { o.rungs.iter().any(|r| r.0 == k && r.2) }; if let Some(r) = o.acct.iter_mut().find(|r| r.key == k) { let e = &mut r.exits[ty]; e[0] += 1.0; e[1] += vd; if won { e[2] += 1.0; } } }
        for e in o.sx.iter_mut() { e.2 = o.score as f64 - e.2; }
        o.max = max_exp(b); o.sum = big(b, 1); o.last = b; o }).collect() }).collect();
    let n = games as f64;
    if arms == 2 { for e in [13u32, 14, 15] {
        let pa = res.iter().filter(|r| r[0].max >= e).count(); let pb = res.iter().filter(|r| r[1].max >= e).count();
        let lost = res.iter().filter(|r| r[0].max >= e && r[1].max < e).count(); let gained = res.iter().filter(|r| r[0].max < e && r[1].max >= e).count();
        let (k, m) = (lost.min(gained) as u64, (lost + gained) as u64);
        let mut p = 0.0f64; let mut c = 1.0f64; for j in 0..=k { p += c; c = c * (m - j) as f64 / (j + 1) as f64; } let p = (2.0 * p / 2f64.powi(m as i32)).min(1.0);
        println!("{games} games at {ply}-ply, {}: network alone {:.2}%, with the policies {:.2}% (lost {lost}, gained {gained}, sign test p = {p:.4})", 1u32 << e, pa as f64 / n * 100.0, pb as f64 / n * 100.0);
    }
        for g in 0..16 { if pols[g].is_none() { continue; }
            let ent: Vec<&Game> = res.iter().map(|r| &r[1]).filter(|o| o.moves[g] + o.unusable[g] > 0).collect(); let e = ent.len().max(1) as f64; let tm: u64 = ent.iter().map(|o| o.moves[g] as u64).sum();
            if pols[g].as_ref().unwrap().has_values() { let (ga, nk): (u64, u64) = res.iter().fold((0, 0), |p, r| (p.0 + r[1].gated[g] as u64, p.1 + r[1].netok[g] as u64));
                println!("  G = {g}: gate at table value {}, margin {}: per game {:.0} frame boards left to the network, {:.0} decided with the table, of which {:.0} keep the network's move", theta[g], delta[g], ga as f64 / n, res.iter().map(|r| r[1].moves[g] as u64).sum::<u64>() as f64 / n, nk as f64 / n); }
            println!("  G = {g}: {:.1}% of games use the policy; per such game {:.0} policy moves, {:.1}% differ from the {ply}-ply move, {:.2} boards where the stored move is not usable, {:.2} goal tiles, {:.2} safe goal tiles",
                ent.len() as f64 / n * 100.0, tm as f64 / e, ent.iter().map(|o| o.differ[g] as u64).sum::<u64>() as f64 / tm.max(1) as f64 * 100.0, ent.iter().map(|o| o.unusable[g] as f64).sum::<f64>() / e,
                ent.iter().map(|o| o.goals[g] as f64).sum::<f64>() / e, ent.iter().map(|o| o.safe[g] as f64).sum::<f64>() / e);
        }
        if !spols.is_empty() { let (m, d, e): (u64, u64, u64) = res.iter().fold((0, 0, 0), |p, r| (p.0 + r[1].smoves as u64, p.1 + r[1].sdiff as u64, p.2 + r[1].sexit as u64));
            println!("  score-mode tables: {:.1}% of games use one; per game {:.1} table moves, {:.1}% differ from the {ply}-ply move, {:.3} of them move the top row", res.iter().filter(|r| r[1].smoves > 0).count() as f64 / n * 100.0, m as f64 / n, d as f64 / m.max(1) as f64 * 100.0, e as f64 / n); }
        for (key, _) in &spols { for (ty, name) in [(true, "goal tile made, top row kept"), (false, "top row moved")] { for arm in 0..2 {
            let v: Vec<(f64, f64)> = res.iter().flat_map(|r| r[arm].sx.iter().filter(|e| e.0 == *key && e.3 == ty).map(|e| (e.1 as f64, e.2))).collect(); if v.is_empty() { continue; }
            let m = v.len() as f64; let (w, u) = (v.iter().map(|e| e.0).sum::<f64>() / m, v.iter().map(|e| e.1).sum::<f64>() / m); let d = u - w;
            let sd = (v.iter().map(|e| (e.1 - e.0 - d).powi(2)).sum::<f64>() / m / m).sqrt();
            println!("  frame {:06x}, exits of the {} ({name}): {} exits, network value {:.0}, score made after {:.0}, score - value {:+.0} (se {:.0})", key, if arm == 0 { "network arm" } else { "table arm" }, v.len(), w, u, d, sd); } } }
        { let sc = |k: usize| { let m = res.iter().map(|r| r[k].score as f64).sum::<f64>() / n; (m, (res.iter().map(|r| (r[k].score as f64 - m).powi(2)).sum::<f64>() / n / n).sqrt()) }; let (a0, a1) = (sc(0), sc(1));
          let dm = a1.0 - a0.0; let ds = (res.iter().map(|r| (r[1].score as f64 - r[0].score as f64 - dm).powi(2)).sum::<f64>() / n / n).sqrt();
          println!("  score: network alone {:.0} (se {:.0}), with the policies {:.0} (se {:.0}), difference {:+.0} (se {:.0})", a0.0, a0.1, a1.0, a1.1, dm, ds); }
        println!("  scripted collapses whose first move did not merge: {}", res.iter().map(|r| r[1].step0 as u64).sum::<u64>());
        if cpol.is_some() { println!("  chained rung: {} goal tiles merged with B by the next table, {} with no merging move", res.iter().map(|r| r[1].merged as u64).sum::<u64>(), res.iter().map(|r| r[1].nomerge as u64).sum::<u64>()); }
        if dgk > 0 { let (d, f): (u64, u64) = res.iter().fold((0, 0), |p, r| (p.0 + r[1].dg as u64, p.1 + r[1].dgdiff as u64)); println!("  downgraded decisions per game: {:.0}, of which {:.1}% differ from the plain move", d as f64 / n, f as f64 / d.max(1) as f64 * 100.0); }
    }
    if acct {
        // per trajectory: climbed = v0 + noise - gaps + sum over the exits of (value found after - table value at the decision)
        let mut m: BTreeMap<u64, Vec<(&Acct, bool)>> = BTreeMap::new();
        for r in &res { for q in &r[0].acct { m.entry(q.key).or_default().push((q, if acctc { r[0].coll.iter().any(|x| x.0 == q.key && x.1) } else { r[0].rungs.iter().any(|x| x.0 == q.key && x.2) })); } }
        println!("loss accounting of the network inside the tables ({} boards out of order). {}. Per entry of a rung:", res.iter().map(|r| r[0].bad as u64).sum::<u64>(), if acctc { "Outcome: the whole collapse (the first missing tile above B is made)" } else { "Outcome: the goal tile is merged with B" });
        println!("climbed = table value at entry - gaps of the moves inside the table + spawn steps (mean 0) + sum over the exits of (value found after the exit - table value at the exit)");
        let kinds = ["safe goal", "other goal", "forced break", "chosen break", "other"];
        for (key, v) in m.iter().rev() { if v.len() < 20 { continue; } let e = v.len() as f64;
            let mean = |f: &dyn Fn(&Acct) -> f64| v.iter().map(|q| f(q.0)).sum::<f64>() / e;
            let won = v.iter().filter(|q| q.1).count() as f64 / e; let (v0, gaps, noise) = (mean(&|q| q.v0), mean(&|q| q.gaps), mean(&|q| q.noise));
            let ex: f64 = (0..5).map(|k| mean(&|q| q.exits[k][2] - q.exits[k][1])).sum();
            print!("{}", (0..4).map(|i| format!("{:>5}", 1u32 << ((key >> (4 * i)) & 0xF))).collect::<Vec<_>>().join(" "));
            println!(" | {:>4} {:>4} | {} entries, climbed {:.4} | entry {:.4} | gaps -{:.4} ({:.0} moves) | spawn steps {:+.4} | exits {:+.4} | check {:+.5}", 1u32 << ((key >> 16) & 0xF), 1u32 << ((key >> 20) & 0xF), v.len(), won, v0, gaps, mean(&|q| q.moves as f64), noise, ex, v0 - gaps + noise + ex - won);
            for k in 0..5 { let c = mean(&|q| q.exits[k][0]); if c == 0.0 { continue; }
                println!("        {:>12}: {:.3} per entry, table value at the exit {:.4}, found after {:.4}, sum per entry {:+.4}", kinds[k], c, mean(&|q| q.exits[k][1]) / c, mean(&|q| q.exits[k][2]) / c, mean(&|q| q.exits[k][2] - q.exits[k][1])); }
        }
    }
    for arm in 0..arms {
        let res: Vec<&Game> = res.iter().map(|r| &r[arm]).collect();
        println!("\n=== {} ===", if arm == 0 { "network alone" } else { "with the policies" });
        println!("{games} games at {ply}-ply: 16384 {:.1}%, 32768 {:.1}%", res.iter().filter(|r| r.max >= 14).count() as f64 / n * 100.0, res.iter().filter(|r| r.max >= 15).count() as f64 / n * 100.0);
        // the sum clock
        let alive = |s: u64| res.iter().filter(|r| r.max >= 15 || r.sum >= s).count() as f64 / n * 100.0;
        println!("share of games whose tile sum reaches 32768 - 2^e (the tile 2^e is the last one missing from the chain under 16384):");
        for e in (3..=14u32).rev() { print!(" {}: {:.1}%", 1u32 << e, alive(32768 - (1 << e))); } println!(" | 32768: {:.1}%", alive(32768));
        println!("share of games lost while the sum goes from 32768 - 2^e - 2^j to 32768 - 2^e - 2^(j-1) (row: tile 2^e that the game is building, column: 2^j, the part of that build that is left):");
        print!("  2^e \\ 2^j"); for j in (3..=12u32).rev() { print!(" {:>6}", 1u32 << j); } println!("   last 4 | whole build");
        for e in (6..=13u32).rev() {
            print!("  {:>9}", 1u32 << e);
            let base = 32768 - (1u64 << e);
            for j in (3..=12u32).rev() { if j >= e { print!(" {:>6}", ""); } else { print!(" {:>5.1}%", alive(base - (1 << j)) - alive(base - (1 << (j - 1)))); } }
            println!("   {:>5.1}% | {:>5.1}%", alive(base - 4) - alive(base), alive(base - (1 << e)) - alive(base));
        }
        // deaths against the clock: in the window of 2^e the clock says the tiles 16384 .. 2^(e+1) are all made. Is that true on the dead board?
        println!("games that die with 16384 on the board, by the window of the sum at the death (the game is building 2^e by the clock):");
        println!("  2^e | deaths (share of all games) | every tile from 16384 down to 2^(e+1) is on the dead board | not: the tile 2^(e+1) itself is missing | mean number of different tile values on the dead board");
        for e in (0..=13u32).rev() {
            let (lo, hi) = if e == 0 { (32768u64, u64::MAX) } else { (32768 - (2u64 << e), 32768 - (1u64 << e)) };
            let d: Vec<&&Game> = res.iter().filter(|r| r.max == 14 && r.sum >= lo && r.sum < hi).collect(); if d.is_empty() { continue; }
            let k = d.len() as f64;
            let full = d.iter().filter(|r| ((e + 1).min(14)..=14).all(|x| (0..16).any(|c| nib(r.last, c) == x as u64))).count() as f64;
            let low = d.iter().filter(|r| !(0..16).any(|c| nib(r.last, c) == (e + 1).min(14) as u64)).count() as f64;
            let kinds = d.iter().map(|r| (1..16u64).filter(|&x| (0..16).any(|c| nib(r.last, c) == x)).count() as f64).sum::<f64>() / k;
            println!("  {:>5} | {:>4} ({:>4.1}%) | {:>5.1}% | {:>5.1}% | {:.1}", if e == 0 { "over".to_string() } else { (1u32 << e).to_string() }, d.len(), k / n * 100.0, full / k * 100.0, low / k * 100.0, kinds);
        }
        // the chain clock: a game has reached depth e when 16384, 8192, .., 2^e were all on the board at the same time
        let deep = |e: u32| res.iter().filter(|r| r.max >= 15 || r.depth <= e).count() as f64 / n * 100.0;
        println!("chain clock: share of games that had 16384 .. 2^e on the board at the same time (or made 32768), and the loss among the games that reached the tile before:");
        for e in (1..=14u32).rev() { let a = if e == 14 { 100.0 } else { deep(e + 1) }; println!("  {:>5}: {:>5.1}%   lost on the way from the tile before: {:>4.1}% of all games, {:>4.1}% of those there", 1u32 << e, deep(e), a - deep(e), (a - deep(e)) / a * 100.0); }
        println!("  32768: {:>5.1}%   lost with the whole chain down to 2 on the board: {:.1}% of all games, {:.1}% of those there", res.iter().filter(|r| r.max >= 15).count() as f64 / n * 100.0, deep(1) - res.iter().filter(|r| r.max >= 15).count() as f64 / n * 100.0, (1.0 - res.iter().filter(|r| r.max >= 15).count() as f64 / n * 100.0 / deep(1)) * 100.0);
        // the rungs
        let mut m: BTreeMap<u64, [u32; 6]> = BTreeMap::new(); let mut evs: BTreeMap<u64, Vec<(f32, bool, bool)>> = BTreeMap::new();   // key -> entered, climbed, snake entered, snake climbed, won, died with this rung as the last open one
        for r in &res {
            for &(key, snake, ok, ev) in &r.rungs { if !ev.is_nan() { evs.entry(key).or_default().push((ev, ok, r.max >= 15)); } let v = m.entry(key).or_default(); v[0] += 1; v[1] += ok as u32; v[2] += snake as u32; v[3] += (snake && ok) as u32; v[4] += (r.max >= 15) as u32; }
            if r.max < 15 { if let Some(&(key, _, _, _)) = r.rungs.iter().rev().find(|x| !x.2) { m.get_mut(&key).unwrap()[5] += 1; } }
        }
        let lost = res.iter().filter(|r| r.max < 15).count(); let inr: u32 = m.values().map(|v| v[5]).sum();
        println!("{:.1}% of games are lost. {:.1}% of games die with an open rung (entered and not climbed), {:.1}% die outside.", lost as f64 / n * 100.0, inr as f64 / n * 100.0, (lost as f64 - inr as f64) / n * 100.0);
        for g in 7..=9u64 { let d: u32 = m.iter().filter(|(k, _)| (*k >> 20) & 0xF == g).map(|(_, v)| v[5]).sum(); println!("  G = {g}: {:.1}% of games die with such a rung as the last open one", d as f64 / n * 100.0); }
        let val = |k: u64| -> u64 { (0..4).map(|i| 1u64 << nib(k, i)).sum::<u64>() + (1 << ((k >> 16) & 0xF)) + (1 << ((k >> 20) & 0xF)) };
        let mut rows: Vec<(u64, u64, [u32; 6])> = m.into_iter().map(|(k, v)| (val(k), k, v)).collect(); rows.sort();
        println!("top row | walls | G | games that enter | climbed | died with it open (share of all games) | B left of A at entry | climbed if so | climbed if not | 32768 later");
        for (_, k, v) in rows {
            if (v[0] as f64) < n * 0.02 || (k >> 20) & 0xF < 8 { continue; }
            let pct = |a: u32, b: u32| if b == 0 { "-".to_string() } else { format!("{:.1}%", a as f64 / b as f64 * 100.0) };
            println!("{:>5} {:>5} {:>5} {:>5} | {:>4} {:>4} | {} | {:.1}% | {} | {:.1}% | {} | {} | {} | {}", 1u32 << nib(k, 0), 1u32 << nib(k, 1), 1u32 << nib(k, 2), 1u32 << nib(k, 3), 1u32 << ((k >> 16) & 0xF), 1u32 << ((k >> 20) & 0xF), (k >> 20) & 0xF,
                v[0] as f64 / n * 100.0, pct(v[1], v[0]), v[5] as f64 / n * 100.0, pct(v[2], v[0]), pct(v[3], v[2]), pct(v[1] - v[3], v[0] - v[2]), pct(v[4], v[0]));
            if let Some(e) = evs.get(&k) {
                print!("        table value at entry: mean {:.3};", e.iter().map(|x| x.0 as f64).sum::<f64>() / e.len() as f64);
                for (lo, hi) in [(0.0f32, 0.5f32), (0.5, 0.8), (0.8, 0.9), (0.9, 0.95), (0.95, 0.98), (0.98, 1.01)] { let w: Vec<&(f32, bool, bool)> = e.iter().filter(|x| x.0 >= lo && x.0 < hi).collect();
                    if !w.is_empty() { print!(" [{lo}, {}): {:.0}% of entries, climbed {:.1}%, 32768 later {:.1}%;", hi.min(1.0), w.len() as f64 / e.len() as f64 * 100.0, w.iter().filter(|x| x.1).count() as f64 / w.len() as f64 * 100.0, w.iter().filter(|x| x.2).count() as f64 / w.len() as f64 * 100.0); } }
                println!();
            }
        }
    }
}
