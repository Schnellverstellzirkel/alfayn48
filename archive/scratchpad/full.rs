    // full-board mode (env FULL, Lean agent 2026-11-23): for V* and the depth-k players in KS, the visit mass by empty cells,
    // deaths per full-board visit, and on live full boards (0 empty cells after the spawn) the one-move death risk h1 of the
    // chosen move, V*, the player's own value and its decision cost, binned by board features. Groups: before the 256, after it.
    if std::env::var("FULL").is_ok() {
        let (w, h) = (g.w, g.h);
        let fl = |r: usize, c: usize, fr: bool, fc: bool| -> usize { (if fr { h - 1 - r } else { r }) * w + if fc { w - 1 - c } else { c } };
        let mut paths: Vec<Vec<usize>> = vec![];
        for (fr, fc) in [(false, false), (false, true), (true, false), (true, true)] {
            paths.push((0..h).flat_map(|r| { let cs: Vec<usize> = if r % 2 == 0 { (0..w).collect() } else { (0..w).rev().collect() }; cs.into_iter().map(move |c| (r, c)) }).map(|(r, c)| fl(r, c, fr, fc)).collect());
            paths.push((0..w).flat_map(|c| { let rs: Vec<usize> = if c % 2 == 0 { (0..h).collect() } else { (0..h).rev().collect() }; rs.into_iter().map(move |r| (r, c)) }).map(|(r, c)| fl(r, c, fr, fc)).collect()); }
        let chainlen = |s: u64| -> usize { let m = g.maxe(s); paths.iter().filter(|p| G::get(s, p[0]) == m).map(|p| { let mut l = 1;
            while l < p.len() && G::get(s, p[l]) != 0 && G::get(s, p[l]) < G::get(s, p[l - 1]) { l += 1; } l }).max().unwrap_or(0) };
        let dead = |s: u64| (0..4).all(|d| g.mv(s, d) == s);
        let emp = |s: u64| (0..n).filter(|&i| G::get(s, i) == 0).count();
        let pairs = |s: u64| -> (usize, usize) { let (mut a, mut b) = (0, 0); for r in 0..h { for c in 0..w { let v = G::get(s, r * w + c); if v == 0 { continue; }
            if c + 1 < w && G::get(s, r * w + c + 1) == v { a += 1; if v <= 2 { b += 1; } } if r + 1 < h && G::get(s, (r + 1) * w + c) == v { a += 1; if v <= 2 { b += 1; } } } } (a, b) };
        let h1 = |s: u64, d: usize| -> f64 { let x = g.mv(s, d); if g.maxe(x) >= t { return 0.0; } let ne = emp(x); let mut z = 0.0;
            for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt) in [(1u64, 0.9), (2, 0.1)] { if dead(x | (tv << (4 * c))) { z += pt; } } } z / ne as f64 };
        let fnames = ["legal moves", "equal pairs", "pairs of 2s and 4s", "chain length", "largest tile cornered", "repeated values", "merges of the chosen move"];
        let mut players: Vec<(String, &Val)> = vec![("V*".to_string(), &vt)]; for &k in &ks { players.push((format!("depth {}", k), &vj[k - 1])); }
        for (name, vq) in &players {
            let (vpi, _) = sp.pass(t, true, &|s, ag, val| { let q = sp.qs(vq, ag, s); match argbest(&q, &|_| true) { None => (0.0, 255), Some(d) => (sp.after(val, ag, g.mv(s, d)), d as u8) } });
            let p0: f64 = init.iter().map(|&(b, p)| p * vpi[&g.age(b)][sp.idx(g.age(b), b)]).sum();
            // per group: empties histogram, deaths, full live [mass, h1, V*, own, cost], cost elsewhere [mass, cost]; feature bins [mass, h1, V*, own, h1^2]
            let mut eh = [[0.0f64; 10]; 2]; let mut de = [0.0f64; 2]; let mut fu = [[0.0f64; 5]; 2]; let mut ot = [[0.0f64; 2]; 2];
            let mut fb = vec![vec![[0.0f64; 5]; 16]; 7 * 2];
            let mut mass: HashMap<u64, Vec<f64>> = HashMap::new();
            for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr; }
            for &ag in sp.ages.iter() { let Some(layer) = mass.remove(&ag) else { continue }; let st = &sp.states[&ag];
                let mvs: Vec<Option<usize>> = layer.par_iter().enumerate().map(|(i, &m)| if m > 0.0 && g.maxe(st[i]) < t { argbest(&sp.qs(vq, ag, st[i]), &|_| true) } else { None }).collect();
                for (i, &m) in layer.iter().enumerate() { if m <= 0.0 { continue; } let s = st[i]; if g.maxe(s) >= t { continue; } let gr = if g.maxe(s) < t - 1 { 0 } else { 1 };
                    let e = emp(s); eh[gr][e] += m;
                    let Some(d) = mvs[i] else { de[gr] += m; continue };
                    let qs = sp.qs(&vt, ag, s); let cost = best(&qs).unwrap() - qs[d].unwrap();
                    if e == 0 { let r = h1(s, d); let v = vt[&ag][i]; let o = vpi[&ag][i]; let f = &mut fu[gr]; f[0] += m; f[1] += m * r; f[2] += m * v; f[3] += m * o; f[4] += m * cost;
                        let (pa, pb) = pairs(s); let ml = g.maxe(s); let corn = g.cornered(s) as usize; let nd = { let mut v: Vec<u64> = (0..n).map(|c| G::get(s, c)).collect(); v.sort(); v.dedup(); n - v.len() };
                        let mg = n - (0..n).filter(|&c| G::get(g.mv(s, d), c) != 0).count(); let _ = ml;
                        let fv = [(0..4).filter(|&dd| g.mv(s, dd) != s).count(), pa, pb, chainlen(s), corn, nd, mg];
                        for (fi, &x) in fv.iter().enumerate() { let bb = &mut fb[fi * 2 + gr][x.min(15)]; bb[0] += m; bb[1] += m * r; bb[2] += m * v; bb[3] += m * o; bb[4] += m * r * r; }
                    } else { ot[gr][0] += m; ot[gr][1] += m * cost; }
                    let x = g.mv(s, d); let ne = emp(x);
                    for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                        let s2 = g.sym(x | (tv << (4 * c))); let a2 = ag + da; let j = sp.idx(a2, s2);
                        mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += m * pt / ne as f64; } } } }
            for gr in 0..2 { let gl = if gr == 0 { "before the 256" } else { "after the 256" }; let tot: f64 = eh[gr].iter().sum();
                let f = fu[gr]; let fm = f[0].max(1e-12);
                println!("full {} P {:.4} | {}: visits {:.3}, share by empty cells 0..8: {}; deaths {:.4} = {:.3e} per full-board visit; on live full boards: one-move death risk {:.5}, V* {:.4}, own value {:.4}, decision cost {:.3} points per visit ({:.3} points in all); elsewhere {:.4} points per visit ({:.3} in all)",
                    name, 100.0 * p0, gl, tot, eh[gr].iter().take(n).map(|x| format!("{:.3}", x / tot)).collect::<Vec<_>>().join(" "), de[gr], de[gr] / (f[0] + de[gr]).max(1e-12),
                    f[1] / fm, f[2] / fm, f[3] / fm, 100.0 * f[4] / fm, 100.0 * f[4], 100.0 * ot[gr][1] / ot[gr][0].max(1e-12), 100.0 * ot[gr][1]);
                for fi in 0..7 { let bins = &fb[fi * 2 + gr]; let (m0, r0): (f64, f64) = bins.iter().fold((0.0, 0.0), |a, b| (a.0 + b[0], a.1 + b[1])); let mr = r0 / m0.max(1e-12);
                    let tv: f64 = bins.iter().map(|b| b[4]).sum::<f64>() / m0.max(1e-12) - mr * mr; let bv: f64 = bins.iter().filter(|b| b[0] > 0.0).map(|b| b[0] * (b[1] / b[0] - mr).powi(2)).sum::<f64>() / m0.max(1e-12);
                    println!("full {} | {} | {}: share of the death-risk variance {:.3}; bins: {}", name, gl, fnames[fi], bv / tv.max(1e-18),
                        bins.iter().enumerate().filter(|b| b.1[0] > 1e-6 * m0).map(|(x, b)| format!("{}: {:.3} risk {:.4} V* {:.3} own {:.3}", x, b[0] / m0, b[1] / b[0], b[2] / b[0], b[3] / b[0])).collect::<Vec<_>>().join(" | ")); } }
        }
        return; }
