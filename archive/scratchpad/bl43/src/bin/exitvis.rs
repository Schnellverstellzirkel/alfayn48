//! exitvis (Lean agent, 2026-11-25): coordinator picks 3 and 6 of IDEAS_1125 on the traced live games.
//!   exitvis census OUTDIR TABLEDIR [TABLEDIR ...] -- TRACE.tr [TRACE.tr ...]
//! For every traced board, the first live table that advises (the player's order), and for that table each legal move's
//! afterstate: a win, inside the list, a list exit (arrangement not listed: worth --outv, 0 in the live tables) or a cap exit
//! (worth 0 always). Counts per table and game; the boards with a list exit go to OUTDIR/exitadj_T.bin (u64 board, u32 visits)
//! for the probe solves; the conversion of each table's visits into its own target by tile sum (the border value).
//!   exitvis ledger KEEP_PATTERN BAG_PATTERN -- TRACE.tr [TRACE.tr ...]
//! Along every traced game from 32512 to 32848, the 2-ply value of each move read in the chained store (data's
//! repr_store2ply reads). Splits the loss from the 32512 arrival into the store's own value, our move losses
//! (best minus played) and the spawn terms (played minus the next board's value), with the calibration of the store.
//! A TRACE.tr is pairs (board, afterstate) per move, games ended by 0; TRACE.out has one line a game, '1' first when won.
use g2048::{blkt::fsym, blku::{doubled_t, tile_sum, UMask}, board::Tables};
use rayon::prelude::*;
use std::collections::HashMap;
fn games(tr: &str) -> (Vec<Vec<u64>>, Vec<bool>) {
    use std::io::Read; let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(tr).unwrap()); let mut buf = vec![0u8; 1 << 23];
    let mut gs = Vec::new(); let mut cur = Vec::new();
    loop { let mut got = 0; while got < buf.len() { let k = f.read(&mut buf[got..]).unwrap(); if k == 0 { break; } got += k; } if got == 0 { break; }
        for c in buf[..got].chunks_exact(8) { let x = u64::from_le_bytes(c.try_into().unwrap()); if x == 0 { gs.push(std::mem::take(&mut cur)); } else { cur.push(x); } } }
    let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
    assert!(won.len() >= gs.len(), "{}: {} games in the trace, {} lines in the out", tr, gs.len(), won.len()); (gs, won) }
fn hastile(b: u64, v: u64) -> bool { (0..16).any(|i| (b >> (4 * i)) & 15 == v) }
fn maxtile(b: u64) -> u64 { (0..16).map(|i| (b >> (4 * i)) & 15).max().unwrap() }
// ---- the chained store (repr_store2ply's reads, base cut) ----
fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn g_of(l: usize) -> u64 { 8 - l as u64 }
fn nogap(b: u64, g: u64) -> Option<u64> { let mut p = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= 1 && e < g { p |= 1 << e; } } (1..g).find(|&j| p >> j & 1 == 0) }
fn shift(b: u64, j: u64) -> u64 { let mut o = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; o |= (if e > j { e - 1 } else { e }) << (4 * i); } o }
fn bagkey(b: u64, g: u64) -> (u64, u64) { let mut arr = 0u64; let mut cnt = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= g { arr |= e << (4 * i); } else { cnt += 1 << (4 * e); } } (canon(arr), cnt) }
struct Store { keep: Vec<Option<HashMap<u64, f32>>>, bag: Vec<HashMap<(u64, u64), f32>> }
// read counters: 0 store, 1 bag, 2 bag miss, 3 past level 5, 4 won, 5 dead
fn child(st: &Store, t: &Tables, c: u64, l: usize, cnt: &mut [u64; 6]) -> f32 { let mut b = c; let mut l = l;
    loop { if l > 5 || st.keep[l].is_none() { cnt[3] += 1; return 0.0; } let g = g_of(l); if (0..4).all(|d| t.mv(b, d).0 == b) { cnt[5] += 1; return 0.0; }
        match nogap(b, g) { None => { if let Some(&v) = st.keep[l].as_ref().unwrap().get(&canon(b)) { if !v.is_nan() { cnt[0] += 1; return v; } }
                if let Some(&v) = st.bag[l].get(&bagkey(b, g)) { cnt[1] += 1; return v; } cnt[2] += 1; return 0.0; }
            Some(j) => { b = shift(b, j); l += 1; } } } }
fn qvals(st: &Store, t: &Tables, b: u64, cnt: &mut [u64; 6]) -> [f64; 4] { let mut out = [-1f64; 4];
    for d in 0..4 { let a = t.mv(b, d).0; if a == b { continue; } if hastile(a, 15) || doubled_t(a, 10, 15) { cnt[4] += 1; out[d] = 1.0; continue; }
        let ne = (0..16).filter(|&i| (a >> (4 * i)) & 15 == 0).count() as f64; let mut s = 0f64;
        for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } for (tile, p) in [(1u64, 0.9), (2u64, 0.1)] { s += p / ne * child(st, t, a | tile << (4 * i), 0, cnt) as f64; } }
        out[d] = s; }
    out }
fn ledger(a: &[String]) {
    let t = Tables::new(); let rd = |r: &[u8]| (u64::from_le_bytes(r[0..8].try_into().unwrap()), f32::from_le_bytes(r[8..12].try_into().unwrap()), f32::from_le_bytes(r[12..16].try_into().unwrap()));
    let mut keep = Vec::new(); let mut bag = Vec::new();
    for l in 0..6 { keep.push(std::fs::read(a[2].replace("{L}", &l.to_string())).ok().map(|raw| { let mut m = HashMap::new(); for r in raw.chunks_exact(16) { let (k, v, w) = rd(r); if w > 0.0 { m.insert(k, v); } } m }));
        let mut bm = HashMap::new(); if let Ok(raw) = std::fs::read(a[3].replace("{L}", &l.to_string())) { for r in raw.chunks_exact(24) {
            bm.insert((u64::from_le_bytes(r[0..8].try_into().unwrap()), u64::from_le_bytes(r[8..16].try_into().unwrap())), f32::from_le_bytes(r[16..20].try_into().unwrap())); } }
        println!("level {l}: {} kept boards, {} bag classes", keep[l].as_ref().map_or(0, |m| m.len()), bm.len()); bag.push(bm); }
    let st = Store { keep, bag }; let trs: Vec<&String> = a.iter().skip_while(|x| *x != "--").skip(1).collect();
    // per game: (won, arrival value, move loss, spawn terms, move loss by band, decisions, lossy decisions >1e-3, sum where the value first falls under 0.5, death sum, value at the first board of sum 32768 or more, reads, left the window)
    struct G { won: bool, v0: f64, ml: f64, sp: f64, mlb: [f64; 3], nd: u64, nl3: u64, nl2: u64, fall: u64, dsum: u64, v768: f64, cnt: [u64; 6], left: bool, last: f64 }
    let band = |s: u64| if s < 32640 { 0 } else if s < 32768 { 1 } else { 2 };
    let mut all: Vec<G> = Vec::new(); let mut ngames = 0usize;
    for tr in &trs { let (gs, won) = games(tr); ngames += gs.len();
        let r: Vec<Option<G>> = gs.par_iter().enumerate().map(|(gi, w)| { let n = w.len() / 2; let mut cnt = [0u64; 6];
            let inwin = |b: u64| { let s = tile_sum(b); s >= 32512 && s <= 32848 && maxtile(b) < 15 };
            let k0 = (0..n).find(|&k| inwin(w[2 * k]))?; let mut gg = G { won: won[gi], v0: 0.0, ml: 0.0, sp: 0.0, mlb: [0.0; 3], nd: 0, nl3: 0, nl2: 0, fall: 0, dsum: tile_sum(w[2 * (n - 1)]), v768: -1.0, cnt, left: false, last: 0.0 };
            let mut qn = qvals(&st, &t, w[2 * k0], &mut cnt); gg.v0 = qn.iter().cloned().fold(0.0, f64::max);
            for k in k0..n { let (b, x) = (w[2 * k], w[2 * k + 1]); let q = qn; let v2 = q.iter().cloned().fold(0.0, f64::max); let s = tile_sum(b);
                if gg.fall == 0 && v2 < 0.5 { gg.fall = s; } if gg.v768 < 0.0 && s >= 32768 { gg.v768 = v2; }
                let Some(dp) = (0..4).find(|&d| t.mv(b, d).0 == x) else { break }; let loss = v2 - q[dp]; gg.ml += loss; gg.mlb[band(s)] += loss; gg.nd += 1;
                if loss > 1e-3 { gg.nl3 += 1; } if loss > 1e-2 { gg.nl2 += 1; }
                let vnext: f64;
                if hastile(x, 15) { vnext = 1.0; }
                else if k + 1 < n { let b2 = w[2 * k + 2]; if !inwin(b2) { gg.left = true; gg.last = q[dp]; break; } qn = qvals(&st, &t, b2, &mut cnt); vnext = qn.iter().cloned().fold(0.0, f64::max); }
                else { vnext = if won[gi] { 1.0 } else { 0.0 }; }
                gg.sp += q[dp] - vnext; gg.last = vnext; if k + 1 >= n || hastile(x, 15) { break; } }
            gg.cnt = cnt; Some(gg) }).collect();
        all.extend(r.into_iter().flatten()); }
    let n = all.len() as f64; let nw = all.iter().filter(|g| g.won).count() as f64;
    let mean = |f: &dyn Fn(&G) -> f64, sel: &dyn Fn(&G) -> bool| { let v: Vec<f64> = all.iter().filter(|g| sel(g)).map(|g| f(g)).collect(); (v.iter().sum::<f64>() / v.len().max(1) as f64, v.len()) };
    println!("{} games, {} reach a board of sum 32512 to 32848 without the 32768; {} of those win ({:.4})", ngames, all.len(), nw, nw / n);
    let (v0, _) = mean(&|g| g.v0, &|_| true); let (ml, _) = mean(&|g| g.ml, &|_| true); let (sp, _) = mean(&|g| g.sp, &|_| true); let (lastv, _) = mean(&|g| g.last, &|g| g.left);
    let nleft = all.iter().filter(|g| g.left).count();
    println!("store value at the arrival (2-ply): mean {:.4}; real win {:.4}; so the loss from the arrival {:.4} = store loss {:.4} + our move losses {:.4} + spawn terms {:.4} (spawn terms = store calibration plus the reads past the window)", v0, nw / n, 1.0 - nw / n, 1.0 - v0, ml, sp);
    println!("check: arrival value - move losses - spawn terms = {:.4} against the real win {:.4}; {} games leave the window above 32848 without the tile (their last read value {:.4} stands for their outcome)", v0 - ml - sp, nw / n, nleft, lastv);
    for (name, sel) in [("won", Box::new(|g: &G| g.won) as Box<dyn Fn(&G) -> bool>), ("lost", Box::new(|g: &G| !g.won)), ("lost at sum 32768 or more", Box::new(|g: &G| !g.won && g.dsum >= 32768))] {
        let (c, k) = mean(&|_| 1.0, sel.as_ref()); let _ = c;
        let (a0, _) = mean(&|g| g.v0, sel.as_ref()); let (m0, _) = mean(&|g| g.ml, sel.as_ref()); let (s0, _) = mean(&|g| g.sp, sel.as_ref());
        let (b0, _) = mean(&|g| g.mlb[0], sel.as_ref()); let (b1, _) = mean(&|g| g.mlb[1], sel.as_ref()); let (b2, _) = mean(&|g| g.mlb[2], sel.as_ref());
        let (d, _) = mean(&|g| g.nd as f64, sel.as_ref()); let (l3, _) = mean(&|g| g.nl3 as f64, sel.as_ref()); let (l2, _) = mean(&|g| g.nl2 as f64, sel.as_ref());
        let (v7, k7) = mean(&|g| g.v768, &|g| sel(g) && g.v768 >= 0.0);
        println!("{name}: {k} games; arrival value {a0:.4}; move loss {m0:.5} a game (32512-32639 {b0:.5}, 32640-32767 {b1:.5}, 32768+ {b2:.5}); spawn terms {s0:.4}; {d:.1} decisions a game, {l3:.2} lose over 1e-3, {l2:.3} over 1e-2; value at the first board of sum 32768+ {v7:.4} ({k7} games)"); }
    let lost: Vec<&G> = all.iter().filter(|g| !g.won).collect(); let mut h: std::collections::BTreeMap<u64, usize> = Default::default();
    for g in &lost { *h.entry(if g.fall == 0 { 0 } else { g.fall / 64 * 64 }).or_default() += 1; }
    println!("lost games, sum where the store value first falls under 0.5 (by 64; 0 = never): {}", h.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(" "));
    let mut hw: std::collections::BTreeMap<u64, usize> = Default::default(); for g in all.iter().filter(|g| g.won) { *hw.entry(if g.fall == 0 { 0 } else { g.fall / 64 * 64 }).or_default() += 1; }
    println!("won games, the same: {}", hw.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(" "));
    // calibration by arrival value decile, and the store-luck adjusted win
    let mut cal = vec![(0f64, 0f64, 0usize); 10]; for g in &all { let i = ((g.v0 * 10.0) as usize).min(9); cal[i].0 += g.v0; cal[i].1 += g.won as u8 as f64; cal[i].2 += 1; }
    println!("calibration (arrival value band: mean value, real win, games): {}", cal.iter().enumerate().filter(|x| x.1 .2 > 0).map(|(i, c)| format!("{:.1}: {:.3} {:.3} {}", i as f64 / 10.0, c.0 / c.2 as f64, c.1 / c.2 as f64, c.2)).collect::<Vec<_>>().join(" | "));
    let y: Vec<f64> = all.iter().map(|g| g.won as u8 as f64).collect(); let ya: Vec<f64> = all.iter().map(|g| g.won as u8 as f64 + g.sp).collect();
    let var = |v: &[f64]| { let m = v.iter().sum::<f64>() / v.len() as f64; v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len() as f64 };
    println!("variance of the win from the arrival {:.5}; of the win plus the spawn terms (store luck removed) {:.5}: SE ratio {:.3}", var(&y), var(&ya), (var(&ya) / var(&y)).sqrt());
    let mut c = [0u64; 6]; for g in &all { for i in 0..6 { c[i] += g.cnt[i]; } } let tot: u64 = c.iter().sum();
    println!("child reads {}: store {:.2}%, bag {:.2}%, bag miss {:.3}%, past level 5 {:.3}%, won {:.2}%, dead {:.2}%", tot, 100.0 * c[0] as f64 / tot as f64, 100.0 * c[1] as f64 / tot as f64, 100.0 * c[2] as f64 / tot as f64, 100.0 * c[3] as f64 / tot as f64, 100.0 * c[4] as f64 / tot as f64, 100.0 * c[5] as f64 / tot as f64);
}
fn census(a: &[String]) {
    let t = Tables::new(); let out = &a[2]; std::fs::create_dir_all(out).unwrap();
    let dirs: Vec<String> = a[3..].iter().take_while(|x| *x != "--").cloned().collect(); let trs: Vec<&String> = a.iter().skip_while(|x| *x != "--").skip(1).collect();
    let names: Vec<String> = dirs.iter().map(|d| d.trim_end_matches('/').rsplit('/').next().unwrap().to_string()).collect();
    let ums: Vec<UMask> = dirs.iter().map(|d| UMask::open(d)).collect(); let nt = ums.len();
    for (i, u) in ums.iter().enumerate() { println!("table {}: G {}, target {}, dup {}, scap {}, {} families", names[i], u.t.g, u.t.target, u.t.dup, u.t.scap, u.t.fams.len()); }
    // per table: visits, visits with a list exit among the legal moves, with a cap exit, exits the mask allows, played exits, exit moves seen; per band of 256: visits, reached target, exit-adjacent visits, reached target
    #[derive(Clone, Default)] struct C { vis: u64, exa: u64, capa: u64, exall: u64, expl: u64, exm: u64, onlyex: u64, band: HashMap<u64, [u64; 4]>, wonv: u64, wonx: u64 }
    let mut tot: Vec<C> = vec![C::default(); nt]; let mut adj: Vec<HashMap<u64, u32>> = vec![HashMap::new(); nt]; let mut ngames = 0u64;
    for tr in &trs { let (gs, won) = games(tr); ngames += gs.len() as u64;
        let r: Vec<(Vec<C>, Vec<Vec<u64>>)> = gs.par_chunks(64).enumerate().map(|(ci, ch)| { let mut c: Vec<C> = vec![C::default(); nt]; let mut ad: Vec<Vec<u64>> = vec![Vec::new(); nt];
            for (gj, w) in ch.iter().enumerate() { let gi = ci * 64 + gj; let n = w.len() / 2;
                // the first move at which each target tile exists, to say whether a visit's game reached the table's target
                let mut first = [usize::MAX; 16]; for k in 0..n { let m = maxtile(w[2 * k + 1]) as usize; for v in 0..=m { if first[v] == usize::MAX { first[v] = k; } } }
                for k in 0..n { let (b, x) = (w[2 * k], w[2 * k + 1]); let s = tile_sum(b);
                    let Some((i, m)) = ums.iter().enumerate().find_map(|(i, u)| u.advise(b, |d| t.mv(b, d).0).map(|m| (i, m))) else { continue };
                    let u = &ums[i]; let r = u.t.reg_of(s); let (mut ex, mut cap, mut nin) = ([false; 4], false, 0);
                    for d in 0..4 { let y = t.mv(b, d).0; if y == b { continue; } if hastile(y, u.t.target) || (u.t.dup > 0 && doubled_t(y, u.t.dup, u.t.target)) { nin += 1; continue; }
                        match u.t.find(y, r) { None => ex[d] = true, Some((f2, _, _)) => if u.t.layer(f2, s).is_none() { cap = true } else { nin += 1 } } }
                    let reached = first[u.t.target as usize] != usize::MAX || (u.t.target == 15 && won[gi]); let cc = &mut c[i]; cc.vis += 1; if reached { cc.wonv += 1; }
                    let bd = cc.band.entry(s / 256 * 256).or_default(); bd[0] += 1; if reached { bd[1] += 1; }
                    if cap { cc.capa += 1; }
                    if ex.iter().any(|&e| e) { cc.exa += 1; bd[2] += 1; if reached { bd[3] += 1; cc.wonx += 1; } ad[i].push(b); cc.exm += ex.iter().filter(|&&e| e).count() as u64;
                        if (0..4).any(|d| ex[d] && m[d]) { cc.exall += 1; } if (0..4).any(|d| ex[d] && t.mv(b, d).0 == x) { cc.expl += 1; } if nin == 0 { cc.onlyex += 1; } } } }
            (c, ad) }).collect();
        for (c, ad) in r { for i in 0..nt { let tt = &mut tot[i]; tt.vis += c[i].vis; tt.exa += c[i].exa; tt.capa += c[i].capa; tt.exall += c[i].exall; tt.expl += c[i].expl; tt.exm += c[i].exm; tt.onlyex += c[i].onlyex; tt.wonv += c[i].wonv; tt.wonx += c[i].wonx;
                for (k, v) in &c[i].band { let e = tt.band.entry(*k).or_default(); for j in 0..4 { e[j] += v[j]; } } for &b in &ad[i] { *adj[i].entry(b).or_default() += 1; } } } }
    println!("{} games", ngames);
    for i in 0..nt { let c = &tot[i]; let g = ngames as f64;
        println!("{}: {:.2} advised visits a game (target reached after {:.4}); {:.3} a game with a list exit among the legal moves ({:.2}%; target reached after {:.4}), {:.2} exit moves each; cap exits {:.3} a game; the mask allows the exit on {}, the played move exits on {}, only exits legal on {}; {} distinct exit boards",
            names[i], c.vis as f64 / g, c.wonv as f64 / c.vis.max(1) as f64, c.exa as f64 / g, 100.0 * c.exa as f64 / c.vis.max(1) as f64, c.wonx as f64 / c.exa.max(1) as f64, c.exm as f64 / c.exa.max(1) as f64, c.capa as f64 / g, c.exall, c.expl, c.onlyex, adj[i].len());
        let mut ks: Vec<&u64> = c.band.keys().collect(); ks.sort();
        println!("   by tile sum (visits, target reached, exit-adjacent visits, reached): {}", ks.iter().map(|k| { let v = c.band[*k]; format!("{}: {} {:.3} {} {:.3}", k, v[0], v[1] as f64 / v[0].max(1) as f64, v[2], v[3] as f64 / v[2].max(1) as f64) }).collect::<Vec<_>>().join(" | "));
        let mut o: Vec<u8> = Vec::new(); for (b, n) in &adj[i] { o.extend(b.to_le_bytes()); o.extend(n.to_le_bytes()); } std::fs::write(format!("{out}/exitadj_{}.bin", names[i]), o).unwrap();
        let p: Vec<u8> = adj[i].keys().flat_map(|b| b.to_le_bytes()).collect(); std::fs::write(format!("{out}/exitadj_{}.u64", names[i]), p).unwrap(); }
}

// ledger2 VALUES[,VALUES...] -- TRACES: the same ledger on exact values of the listed solve (solve A: u64 canonical board, f64 value),
// with no 2-ply reads. Move loss = V(board) - Q(played), Q = the spawn mean of V over the played afterstate's children; spawn term =
// Q(played) - V(next board). Only decisions whose board and every child of the played move have a value are counted.
fn ledger2(a: &[String]) {
    let t = Tables::new(); let mut m: HashMap<u64, f32> = HashMap::new();
    for f in a[2].split(',') { let raw = std::fs::read(f).unwrap(); for r in raw.chunks_exact(16) { m.insert(u64::from_le_bytes(r[0..8].try_into().unwrap()), f64::from_le_bytes(r[8..16].try_into().unwrap()) as f32); } }
    println!("{} boards with an exact value", m.len());
    let trs: Vec<&String> = a.iter().skip_while(|x| *x != "--").skip(1).collect();
    let v = |b: u64| -> Option<f64> { if (0..4).all(|d| t.mv(b, d).0 == b) { return Some(0.0); } if tile_sum(b) > 32848 { return Some(0.0); } m.get(&canon(b)).map(|&x| x as f64) };
    let q = |a2: u64| -> Option<f64> { if hastile(a2, 15) || doubled_t(a2, 10, 15) { return Some(1.0); } let ne = (0..16).filter(|&i| (a2 >> (4 * i)) & 15 == 0).count() as f64; let mut s = 0f64;
        for i in 0..16 { if (a2 >> (4 * i)) & 15 != 0 { continue; } for (tile, p) in [(1u64, 0.9), (2u64, 0.1)] { s += p / ne * v(a2 | tile << (4 * i))?; } } Some(s) };
    struct G { won: bool, v0: f64, ml: f64, sp: f64, mlb: [f64; 3], nd: u64, cov: u64, nl3: u64, nl2: u64, dsum: u64, fall: u64, v768: f64, cont: bool }
    let band = |s: u64| if s < 32640 { 0 } else if s < 32768 { 1 } else { 2 };
    let mut all: Vec<G> = Vec::new(); let mut ngames = 0usize; let mut nb = [0u64; 3];
    for tr in &trs { let (gs, won) = games(tr); ngames += gs.len();
        let r: Vec<(Option<G>, [u64; 3])> = gs.par_iter().enumerate().map(|(gi, w)| { let n = w.len() / 2; let mut c = [0u64; 3];
            let inwin = |b: u64| { let s = tile_sum(b); s >= 32512 && s <= 32848 && maxtile(b) < 15 };
            let Some(k0) = (0..n).find(|&k| inwin(w[2 * k])) else { return (None, c) };
            let Some(v0) = v(w[2 * k0]) else { c[2] += 1; return (None, c) };
            let mut g = G { won: won[gi], v0, ml: 0.0, sp: 0.0, mlb: [0.0; 3], nd: 0, cov: 0, nl3: 0, nl2: 0, dsum: tile_sum(w[2 * (n - 1)]), fall: 0, v768: -1.0, cont: true };
            for k in k0..n { let (b, x) = (w[2 * k], w[2 * k + 1]); if !inwin(b) { break; } let s = tile_sum(b); g.nd += 1; c[0] += 1;
                let Some(vb) = v(b) else { g.cont = false; continue }; if g.fall == 0 && vb < 0.5 { g.fall = s; } if g.v768 < 0.0 && s >= 32768 { g.v768 = vb; }
                let Some(qp) = q(x) else { g.cont = false; continue }; c[1] += 1; g.cov += 1; let loss = (vb - qp).max(0.0); g.ml += loss; g.mlb[band(s)] += loss;
                if loss > 1e-3 { g.nl3 += 1; } if loss > 1e-2 { g.nl2 += 1; }
                let vn = if hastile(x, 15) { Some(1.0) } else if k + 1 < n { let b2 = w[2 * k + 2]; if inwin(b2) { v(b2) } else { None } } else if won[gi] { Some(1.0) } else { Some(0.0) };
                match vn { Some(z) => g.sp += qp - z, None => g.cont = false }
                if hastile(x, 15) { break; } }
            (Some(g), c) }).collect();
        for (g, c) in r { for i in 0..3 { nb[i] += c[i]; } if let Some(g) = g { all.push(g); } } }
    let n = all.len() as f64; let nw = all.iter().filter(|g| g.won).count() as f64;
    println!("{} games; {} reach the window with an exact value at the arrival ({} arrivals without one); win {:.4}", ngames, all.len(), nb[2], nw / n);
    println!("decisions in the window {}; with V(board) and Q(played) exact {} ({:.2}%); games whose whole chain is exact {}", nb[0], nb[1], 100.0 * nb[1] as f64 / nb[0] as f64, all.iter().filter(|g| g.cont).count());
    let mean = |f: &dyn Fn(&G) -> f64, sel: &dyn Fn(&G) -> bool| { let v: Vec<f64> = all.iter().filter(|g| sel(g)).map(|g| f(g)).collect(); (v.iter().sum::<f64>() / v.len().max(1) as f64, v.len()) };
    for (name, sel) in [("all", Box::new(|_: &G| true) as Box<dyn Fn(&G) -> bool>), ("all, whole chain exact", Box::new(|g: &G| g.cont)), ("won", Box::new(|g: &G| g.won)), ("lost", Box::new(|g: &G| !g.won)), ("lost, whole chain exact", Box::new(|g: &G| !g.won && g.cont)), ("lost at sum 32768 or more", Box::new(|g: &G| !g.won && g.dsum >= 32768))] {
        let (a0, k) = mean(&|g| g.v0, sel.as_ref()); let (wr, _) = mean(&|g| g.won as u8 as f64, sel.as_ref()); let (m0, _) = mean(&|g| g.ml, sel.as_ref()); let (s0, _) = mean(&|g| g.sp, sel.as_ref());
        let (b0, _) = mean(&|g| g.mlb[0], sel.as_ref()); let (b1, _) = mean(&|g| g.mlb[1], sel.as_ref()); let (b2, _) = mean(&|g| g.mlb[2], sel.as_ref());
        let (d, _) = mean(&|g| g.nd as f64, sel.as_ref()); let (cv, _) = mean(&|g| g.cov as f64, sel.as_ref()); let (l3, _) = mean(&|g| g.nl3 as f64, sel.as_ref()); let (l2, _) = mean(&|g| g.nl2 as f64, sel.as_ref());
        let (v7, k7) = mean(&|g| g.v768, &|g| sel(g) && g.v768 >= 0.0);
        println!("{name}: {k} games, win {wr:.4}; exact value at the arrival {a0:.4}; move loss {m0:.5} a game (32512-32639 {b0:.5}, 32640-32767 {b1:.5}, 32768+ {b2:.5}); spawn terms {s0:+.4}; {d:.1} decisions a game, {cv:.1} exact; {l3:.3} lose over 1e-3, {l2:.4} over 1e-2; value at the first board of 32768+ {v7:.4} ({k7})"); }
    let mut h: std::collections::BTreeMap<u64, usize> = Default::default(); for g in all.iter().filter(|g| !g.won) { *h.entry(if g.fall == 0 { 0 } else { g.fall / 64 * 64 }).or_default() += 1; }
    println!("lost games, sum where the exact value first falls under 0.5 (by 64; 0 = never): {}", h.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(" "));
    let mut cal = vec![(0f64, 0f64, 0usize); 10]; for g in &all { let i = ((g.v0 * 10.0) as usize).min(9); cal[i].0 += g.v0; cal[i].1 += g.won as u8 as f64; cal[i].2 += 1; }
    println!("calibration (arrival value band: mean value, real win, games): {}", cal.iter().enumerate().filter(|x| x.1 .2 > 0).map(|(i, c)| format!("{:.1}: {:.3} {:.3} {}", i as f64 / 10.0, c.0 / c.2 as f64, c.1 / c.2 as f64, c.2)).collect::<Vec<_>>().join(" | "));
    let sel: Vec<&G> = all.iter().filter(|g| g.cont).collect(); let y: Vec<f64> = sel.iter().map(|g| g.won as u8 as f64).collect(); let ya: Vec<f64> = sel.iter().map(|g| g.won as u8 as f64 + g.sp).collect();
    let var = |v: &[f64]| { let m = v.iter().sum::<f64>() / v.len().max(1) as f64; v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len().max(1) as f64 };
    println!("whole-chain games: variance of the win {:.5}; of the win plus the spawn terms (exact luck removed) {:.5}: SE ratio {:.3}", var(&y), var(&ya), (var(&ya) / var(&y).max(1e-12)).sqrt());
}
// cmpmask LIVE NEW ADJ.bin NGAMES [DISJOINT_OUT [EXITS_OUT]]: the allowed-move sets of two solves of one table on the exit-adjacent boards of the census
// (ADJ = u64 board, u32 visits). Counts visits whose set changes, whose new set admits a list exit, and narrower or wider sets.
// EXITS_OUT (2026-11-26): the boards whose new set admits a list exit, 16-byte records: u64 board, u32 visits, u8 live set, u8 new set, u8 exit moves of the new set, u8 0.
fn cmpmask(a: &[String]) {
    let t = Tables::new(); let (l, n) = (UMask::open(&a[2]), UMask::open(&a[3])); let ng: f64 = a[5].parse().unwrap();
    let raw = std::fs::read(&a[4]).unwrap(); let recs: Vec<(u64, u32)> = raw.chunks_exact(12).map(|c| (u64::from_le_bytes(c[..8].try_into().unwrap()), u32::from_le_bytes(c[8..].try_into().unwrap()))).collect();
    let r: Vec<([u64; 12], Vec<(u64, u32)>, Vec<u8>)> = recs.par_chunks(4096).map(|ch| { let mut c = [0u64; 12]; let mut dj: Vec<(u64, u32)> = Vec::new(); let mut ex: Vec<u8> = Vec::new();
        for &(b, v) in ch { let v = v as u64; c[0] += v; let ml = l.advise(b, |d| t.mv(b, d).0); let mn = n.advise(b, |d| t.mv(b, d).0);
            if ml.is_none() { c[6] += v; } if mn.is_none() { c[7] += v; }
            let (ml, mn) = (ml.unwrap_or([false; 4]), mn.unwrap_or([false; 4])); if ml == mn { continue; } c[1] += v; c[2] += 1;
            let s = tile_sum(b); let reg = n.t.reg_of(s);
            let em: u8 = (0..4).filter(|&d| mn[d] && { let y = t.mv(b, d).0; y != b && !hastile(y, n.t.target) && !(n.t.dup > 0 && doubled_t(y, n.t.dup, n.t.target)) && n.t.find(y, reg).is_none() }).fold(0u8, |m, d| m | 1 << d);
            if em != 0 { c[3] += v; let bits = |m: [bool; 4]| (0..4).fold(0u8, |q, d| if m[d] { q | 1 << d } else { q }); ex.extend(b.to_le_bytes()); ex.extend((v as u32).to_le_bytes()); ex.extend([bits(ml), bits(mn), em, 0]); }
            let (nl, nn) = (ml.iter().filter(|&&x| x).count(), mn.iter().filter(|&&x| x).count()); if nn < nl { c[4] += v; } else if nn > nl { c[5] += v; }
            let inter = (0..4).any(|d| ml[d] && mn[d]); let sup = (0..4).all(|d| !ml[d] || mn[d]); let sub = (0..4).all(|d| !mn[d] || ml[d]);
            let k = if !inter { 0 } else if sup { 1 } else if sub { 2 } else { 3 }; c[8 + k] += v; if k == 0 { dj.push((b, v as u32)); } }
        (c, dj, ex) }).collect();
    let mut c = [0u64; 12]; let mut dj: Vec<u8> = Vec::new(); let mut ex: Vec<u8> = Vec::new(); for (x, d, e) in &r { for i in 0..12 { c[i] += x[i]; } for (b, v) in d { dj.extend(b.to_le_bytes()); dj.extend(v.to_le_bytes()); } ex.extend_from_slice(e); }
    if let Some(f) = a.get(6) { std::fs::write(f, &dj).unwrap(); }
    if let Some(f) = a.get(7) { std::fs::write(f, &ex).unwrap(); println!("exits admitted: {} boards written to {f}", ex.len() / 16); }
    println!("changed sets by kind, visits a game: disjoint {:.3}, wider (contains the live set) {:.3}, narrower (inside it) {:.3}, overlapping {:.3}", c[8] as f64 / ng, c[9] as f64 / ng, c[10] as f64 / ng, c[11] as f64 / ng);
    println!("{} exit-adjacent visits ({:.2} a game, {} boards): the set changes on {:.3} a game ({:.2}%, {} boards); the new set admits an exit on {:.3} a game; narrower {:.3}, wider {:.3}, same size {:.3} a game; no advice: live {:.3}, new {:.3} a game",
        c[0], c[0] as f64 / ng, recs.len(), c[1] as f64 / ng, 100.0 * c[1] as f64 / c[0].max(1) as f64, c[2], c[3] as f64 / ng, c[4] as f64 / ng, c[5] as f64 / ng, (c[1] - c[4] - c[5]) as f64 / ng, c[6] as f64 / ng, c[7] as f64 / ng);
}
// exitconv TABLEDIR... -- TRACES: the real conversion of list exits. For each table on its own: an exit event is a played move from a
// listed board (in its window) to an afterstate off the list (no target, no dup). Final win rate of games with an exit event against
// all games that visit the list, overall and by band of 256 of the exit's tile sum; forced = no legal move stays on the list.
fn exitconv(a: &[String]) {
    let t = Tables::new(); let dirs: Vec<String> = a[2..].iter().take_while(|x| *x != "--").cloned().collect(); let trs: Vec<&String> = a.iter().skip_while(|x| *x != "--").skip(1).collect();
    let names: Vec<String> = dirs.iter().map(|d| d.trim_end_matches('/').rsplit('/').next().unwrap().to_string()).collect();
    let ums: Vec<UMask> = dirs.iter().map(|d| UMask::open(d)).collect(); let nt = ums.len();
    // per table: [games visiting, of them won, games with an exit, of them won, exit events, forced events, cap events]; bands: band -> [games visiting band, won, games exiting in band, won]
    let mut tot = vec![[0u64; 7]; nt]; let mut bands: Vec<HashMap<u64, [u64; 4]>> = vec![HashMap::new(); nt];
    for tr in &trs { let (gs, won) = games(tr);
        let r: Vec<(Vec<[u64; 7]>, Vec<HashMap<u64, [u64; 4]>>)> = gs.par_chunks(64).enumerate().map(|(ci, ch)| { let mut c = vec![[0u64; 7]; nt]; let mut bd: Vec<HashMap<u64, [u64; 4]>> = vec![HashMap::new(); nt];
            for (gj, w) in ch.iter().enumerate() { let wn = won[ci * 64 + gj] as u64; let n = w.len() / 2;
                for (i, u) in ums.iter().enumerate() { let (mut vis, mut ex) = (false, false); let mut vb: Vec<u64> = Vec::new(); let mut eb: Vec<u64> = Vec::new();
                    for k in 0..n { let (b, x) = (w[2 * k], w[2 * k + 1]); let s = tile_sum(b); let reg = u.t.reg_of(s);
                        let Some((f, _, _)) = u.t.find(b, reg) else { continue }; if u.t.layer(f, s).is_none() { continue; }
                        vis = true; let band = s / 256 * 256; if !vb.contains(&band) { vb.push(band); }
                        let off = |y: u64| -> u8 { if y == b { return 0; } if hastile(y, u.t.target) || (u.t.dup > 0 && doubled_t(y, u.t.dup, u.t.target)) { return 1; }
                            match u.t.find(y, reg) { None => 2, Some((f2, _, _)) => if u.t.layer(f2, s).is_none() { 3 } else { 1 } } };
                        let o = off(x); if o == 2 || o == 3 { if o == 2 { c[i][4] += 1; ex = true; if !eb.contains(&band) { eb.push(band); } } else { c[i][6] += 1; }
                            if (0..4).all(|d| off(t.mv(b, d).0) != 1) { c[i][5] += 1; } } }
                    if vis { c[i][0] += 1; c[i][1] += wn; } if ex { c[i][2] += 1; c[i][3] += wn; }
                    for &x in &vb { let e = bd[i].entry(x).or_default(); e[0] += 1; e[1] += wn; } for &x in &eb { let e = bd[i].entry(x).or_default(); e[2] += 1; e[3] += wn; } } }
            (c, bd) }).collect();
        for (c, bd) in r { for i in 0..nt { for j in 0..7 { tot[i][j] += c[i][j]; } for (k, v) in &bd[i] { let e = bands[i].entry(*k).or_default(); for j in 0..4 { e[j] += v[j]; } } } } }
    for i in 0..nt { let c = &tot[i]; let f = |a: u64, b: u64| a as f64 / b.max(1) as f64;
        println!("{}: {} games visit the list, win {:.4}; {} games play an exit ({} exit moves, {} forced, {} cap exits), win {:.4}", names[i], c[0], f(c[1], c[0]), c[2], c[4], c[5], c[6], f(c[3], c[2]));
        let mut ks: Vec<&u64> = bands[i].keys().collect(); ks.sort();
        println!("   by band (games visiting, win; games exiting there, win): {}", ks.iter().map(|k| { let v = bands[i][*k]; format!("{}: {} {:.3}; {} {:.3}", k, v[0], f(v[1], v[0]), v[2], f(v[3], v[2])) }).collect::<Vec<_>>().join(" | ")); }
}
// advise TABLEDIR... -- HEX...: the allowed moves of each table on each board (hex u64, nibble i = cell i), L R U D
fn advise(a: &[String]) {
    let t = Tables::new(); let dirs: Vec<String> = a[2..].iter().take_while(|x| *x != "--").cloned().collect(); let bs: Vec<&String> = a.iter().skip_while(|x| *x != "--").skip(1).collect();
    let ums: Vec<UMask> = dirs.iter().map(|d| UMask::open(d)).collect(); let nm = ['L', 'R', 'U', 'D'];
    for h in bs { let b = u64::from_str_radix(h, 16).unwrap(); let legal: String = (0..4).filter(|&d| t.mv(b, d).0 != b).map(|d| nm[d]).collect();
        let mut line = format!("{h} legal {legal:<4}"); let s = tile_sum(b);
        for (i, u) in ums.iter().enumerate() { let inl = u.t.find(b, u.t.reg_of(s)).map_or(false, |(f, _, _)| u.t.layer(f, s).is_some());
            let m = u.advise(b, |d| t.mv(b, d).0); let al: String = match m { None => if inl { "all".into() } else { "-".into() }, Some(m) => (0..4).filter(|&d| m[d]).map(|d| nm[d]).collect() };
            line += &format!(" | {}: {}", dirs[i].trim_end_matches('/').rsplit('/').next().unwrap(), al); }
        println!("{line}"); }
}
// bdconv BOARDS.bin -- TRACES: games that visit any listed board (u64 board, u32 weight): their final win rate and visits, and the move played there
fn bdconv(a: &[String]) {
    let raw = std::fs::read(&a[2]).unwrap(); let set: std::collections::HashSet<u64> = raw.chunks_exact(12).map(|c| u64::from_le_bytes(c[..8].try_into().unwrap())).collect();
    let trs: Vec<&String> = a.iter().skip_while(|x| *x != "--").skip(1).collect(); let (mut ng, mut nv, mut wg, mut all, mut allw) = (0u64, 0u64, 0u64, 0u64, 0u64);
    for tr in &trs { let (gs, won) = games(tr); for (gi, w) in gs.iter().enumerate() { all += 1; allw += won[gi] as u64; let k = (0..w.len() / 2).filter(|&k| set.contains(&w[2 * k])).count();
        if k > 0 { ng += 1; nv += k as u64; wg += won[gi] as u64; } } }
    println!("{} boards listed; {} of {} games visit one ({} visits), they win {:.4} +- {:.4}; all games win {:.4}", set.len(), ng, all, nv, wg as f64 / ng.max(1) as f64, ((wg as f64 / ng.max(1) as f64) * (1.0 - wg as f64 / ng.max(1) as f64) / ng.max(1) as f64).sqrt(), allw as f64 / all as f64);
}
// exitcount TABLEDIR S1,S2,...: at each total tile sum, every state of the table, its exit moves and its distinct exit afterstates (canonical)
fn exitcount(a: &[String]) {
    use std::arch::x86_64::_pdep_u64; let t = Tables::new(); let u = UMask::open(&a[2]); let sums: Vec<u64> = a[3].split(',').map(|x| x.parse().unwrap()).collect();
    for &s in &sums { let reg = u.t.reg_of(s); let (mut ns, mut nx) = (0u64, 0u64); let mut all: Vec<u64> = Vec::new();
        for (f, fam) in u.t.fams.iter().enumerate() { let Some(h) = u.t.layer(f, s) else { continue }; let len = fam.x.len(h);
            let r: Vec<(u64, u64, Vec<u64>)> = (0..len).into_par_iter().chunks(1 << 14).map(|ch| { let (mut a1, mut a2, mut v) = (0u64, 0u64, Vec::new());
                for q in ch { let c = fam.x.unrank(h, q); for j in 0..fam.nl { let b = unsafe { _pdep_u64(c, fam.x.fm[j]) } | fam.arr[j]; a1 += 1;
                    for d in 0..4 { let y = t.mv(b, d).0; if y == b || hastile(y, u.t.target) || (u.t.dup > 0 && doubled_t(y, u.t.dup, u.t.target)) { continue; }
                        if u.t.find(y, reg).is_none() { a2 += 1; v.push(canon(y)); } } } }
                v.sort_unstable(); v.dedup(); (a1, a2, v) }).collect();
            for (x1, x2, v) in r { ns += x1; nx += x2; all.extend(v); } }
        all.par_sort_unstable(); all.dedup();
        if let Ok(d) = std::env::var("EXITOUT") { let o: Vec<u8> = all.iter().flat_map(|x| x.to_le_bytes()).collect(); std::fs::write(format!("{d}/exits_{s}.u64"), o).unwrap(); }
        println!("sum {}: {} states, {} exit moves ({:.3} a state), {} distinct exit afterstates ({:.3} a state)", s, ns, nx, nx as f64 / ns.max(1) as f64, all.len(), all.len() as f64 / ns.max(1) as f64); }
}
// exitdump TABLEDIR SMIN SMAX OUTDIR -- TRACES: OUTDIR/exits.bin = every played move from a listed board (tile sum in [SMIN, SMAX]) to an
// afterstate off the list, as (u64 board, u64 afterstate, u8 game won); OUTDIR/offlist.bin = every visited board in the window whose
// arrangement is off the list, as (u64 board, u8 game won). Little-endian, nibble i = cell i.
fn exitdump(a: &[String]) {
    let t = Tables::new(); let u = UMask::open(&a[2]); let (lo, hi): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap()); let out = &a[5]; std::fs::create_dir_all(out).unwrap();
    let trs: Vec<&String> = a.iter().skip_while(|x| *x != "--").skip(1).collect(); let (mut ex, mut off): (Vec<u8>, Vec<u8>) = (Vec::new(), Vec::new()); let (mut ne, mut no) = (0u64, 0u64);
    for tr in &trs { let (gs, won) = games(tr);
        let r: Vec<(Vec<u8>, Vec<u8>)> = gs.par_iter().enumerate().map(|(gi, w)| { let wn = won[gi] as u8; let (mut e, mut o) = (Vec::new(), Vec::new());
            for k in 0..w.len() / 2 { let (b, x) = (w[2 * k], w[2 * k + 1]); let s = tile_sum(b); if s < lo || s > hi { continue; } let reg = u.t.reg_of(s);
                if hastile(b, u.t.target) || (u.t.dup > 0 && doubled_t(b, u.t.dup, u.t.target)) { continue; }
                match u.t.find(b, reg) { None => { o.extend(b.to_le_bytes()); o.push(wn); }
                    Some(_) => { if x == b || hastile(x, u.t.target) || (u.t.dup > 0 && doubled_t(x, u.t.dup, u.t.target)) { continue; }
                        if u.t.find(x, reg).is_none() { e.extend(b.to_le_bytes()); e.extend(x.to_le_bytes()); e.push(wn); } } } }
            (e, o) }).collect();
        for (e, o) in r { ne += (e.len() / 17) as u64; no += (o.len() / 9) as u64; ex.extend(e); off.extend(o); } }
    std::fs::write(format!("{out}/exits.bin"), &ex).unwrap(); std::fs::write(format!("{out}/offlist.bin"), &off).unwrap();
    let wr = |v: &[u8], st: usize| -> f64 { let n = v.len() / st; (0..n).filter(|&i| v[i * st + st - 1] == 1).count() as f64 / n.max(1) as f64 };
    println!("{} exit events (win {:.4}), {} off-list visits (win {:.4}) at tile sums {} to {}", ne, wr(&ex, 17), no, wr(&off, 9), lo, hi);
}
fn main() { let a: Vec<String> = std::env::args().collect(); match a[1].as_str() { "census" => census(&a), "ledger" => ledger(&a), "ledger2" => ledger2(&a), "cmpmask" => cmpmask(&a), "exitconv" => exitconv(&a), "advise" => advise(&a), "bdconv" => bdconv(&a), "exitcount" => exitcount(&a), "exitdump" => exitdump(&a), _ => panic!("census, ledger, ledger2 or cmpmask") } }
