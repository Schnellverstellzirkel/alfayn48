    // frame mode (env FRAME = list of k, Lean agent 2026-11-23): V* restricted to moves that keep the chain frame. The frame is
    // a snake path from a corner holding the largest tile; its chain is the longest strictly decreasing nonzero prefix, capped at k.
    // A move keeps the frame if every chain tile ends on the path at an index no larger than its own (it stays, merges or slides
    // toward the corner). If the largest tile is not in a corner there is no frame. With no keeping move the player breaks the
    // frame (any move; counted). FRAMEROW = 1 uses only the two straight-row paths (the corner's row, then nothing): k <= w.
    // The restriction applies in all segments, then in each segment alone with V* play outside it.
    if let Ok(fk) = std::env::var("FRAME") {
        let kl: Vec<usize> = fk.split(',').map(|x| x.parse().unwrap()).collect(); let (w, h) = (g.w, g.h);
        let fl = |r: usize, c: usize, fr: bool, fc: bool| -> usize { (if fr { h - 1 - r } else { r }) * w + if fc { w - 1 - c } else { c } };
        let mut paths: Vec<Vec<usize>> = vec![];
        for (fr, fc) in [(false, false), (false, true), (true, false), (true, true)] {
            paths.push((0..h).flat_map(|r| { let cs: Vec<usize> = if r % 2 == 0 { (0..w).collect() } else { (0..w).rev().collect() }; cs.into_iter().map(move |c| (r, c)) }).map(|(r, c)| fl(r, c, fr, fc)).collect());
            paths.push((0..w).flat_map(|c| { let rs: Vec<usize> = if c % 2 == 0 { (0..h).collect() } else { (0..h).rev().collect() }; rs.into_iter().map(move |r| (r, c)) }).map(|(r, c)| fl(r, c, fr, fc)).collect()); }
        let dst = |s: u64, d: usize| -> [usize; 16] { let mut o = [usize::MAX; 16];
            for cells in &g.lines[d] { let src: Vec<usize> = cells.iter().cloned().filter(|&i| G::get(s, i) != 0).collect(); let (mut i, mut j) = (0, 0);
                while i < src.len() { if i + 1 < src.len() && G::get(s, src[i]) == G::get(s, src[i + 1]) { o[src[i]] = cells[j]; o[src[i + 1]] = cells[j]; i += 2; } else { o[src[i]] = cells[j]; i += 1; } j += 1; } } o };
        let keep = |s: u64, d: usize, k: usize| -> bool { let m = g.maxe(s); let ds = dst(s, d); let mut any = false;
            for p in &paths { if G::get(s, p[0]) != m { continue; } any = true;
                let mut l = 1; while l < k && l < p.len() && G::get(s, p[l]) != 0 && G::get(s, p[l]) < G::get(s, p[l - 1]) { l += 1; }
                if (0..l).all(|a| p.iter().position(|&c| c == ds[p[a]]).map_or(false, |b| b <= a)) { return true; } }
            !any };
        // forward pass of a policy: per segment, arrival mass (entering from another segment) with sums of two value tables,
        // visit mass, and forced-break mass
        let fwdp = |pol: &(dyn Fn(u64, u64, &[Option<f64>; 4]) -> (Option<usize>, bool) + Sync), vq: &Val, va: &Val, vb: &Val| -> HashMap<u64, [f64; 5]> {
            let mut acc: HashMap<u64, [f64; 5]> = HashMap::new(); let mut mass: HashMap<u64, Vec<f64>> = HashMap::new();
            for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr;
                let e = acc.entry(seg(b, ag)).or_default(); e[0] += pr; e[1] += pr * va[&ag][i]; e[2] += pr * vb[&ag][i]; }
            for &ag in sp.ages.iter() { let Some(layer) = mass.remove(&ag) else { continue }; let st = &sp.states[&ag];
                let mvs: Vec<(Option<usize>, bool)> = layer.par_iter().enumerate().map(|(i, &m)| if m > 0.0 && g.maxe(st[i]) < t { pol(st[i], ag, &sp.qs(vq, ag, st[i])) } else { (None, false) }).collect();
                for (i, &m) in layer.iter().enumerate() { let (Some(d), br) = mvs[i] else { continue }; let s = st[i]; let k0 = seg(s, ag);
                    { let e = acc.entry(k0).or_default(); e[3] += m; if br { e[4] += m; } }
                    let x = g.mv(s, d); let ne = (0..n).filter(|&c| G::get(x, c) == 0).count();
                    for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                        let s2 = g.sym(x | (tv << (4 * c))); let a2 = ag + da; let j = sp.idx(a2, s2); let pm = m * pt / ne as f64;
                        mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += pm;
                        let k2 = seg(s2, a2); if k2 != k0 { let e = acc.entry(k2).or_default(); e[0] += pm; e[1] += pm * va[&a2][j]; e[2] += pm * vb[&a2][j]; } } } } }
            acc };
        let mut sl: Vec<u64> = (1..t - 1).map(|m| 100 + m).collect(); sl.extend((0..=t - 2).rev());
        let lab = |k: u64| -> String { if k >= 100 { format!("stage {}", 1u64 << (k - 100)) } else if k == 0 { "end".to_string() } else { format!("build {}", 1u64 << k) } };
        let pst: f64 = init.iter().map(|&(b, p)| p * vt[&g.age(b)][sp.idx(g.age(b), b)]).sum();
        let optp = |_s: u64, _ag: u64, q: &[Option<f64>; 4]| -> (Option<usize>, bool) { (argbest(q, &|_| true), false) };
        println!("frame: V* P {:.4}", 100.0 * pst);
        for &k in &kl {
            let rp = |inr: &(dyn Fn(u64) -> bool + Sync)| -> Val { sp.pass(t, true, &|s, ag, val| { let q = sp.qs(val, ag, s); let Some(b) = best(&q) else { return (0.0, 255) };
                if !inr(seg(s, ag)) { return (b, 0); } let mut r: Option<f64> = None; for d in 0..4 { if let Some(v) = q[d] { if keep(s, d, k) { r = Some(r.map_or(v, |x: f64| x.max(v))); } } }
                match r { Some(v) => (v, 1), None => (b, 2) } }).0 };
            let va = rp(&|_| true); let pa: f64 = init.iter().map(|&(b, p)| p * va[&g.age(b)][sp.idx(g.age(b), b)]).sum();
            // the restricted player's own path: arrivals, V* and V_F there, forced breaks
            let rpol = |s: u64, ag: u64, q: &[Option<f64>; 4]| -> (Option<usize>, bool) { let _ = ag; match argbest(q, &|d| keep(s, d, k)) { Some(d) => (Some(d), false), None => (argbest(q, &|_| true), true) } };
            let own = fwdp(&rpol, &va, &vt, &va);
            println!("frame k {}: restricted everywhere P {:.4} (loss {:.4} points)", k, 100.0 * pa, 100.0 * (pst - pa));
            for &sg in &sl { let e = own.get(&sg).cloned().unwrap_or_default(); if e[0] < 1e-9 { continue; }
                println!("frame k {} own {:9}: arrivals {:.4}, V* there {:.4}, V_F there {:.4}, gap {:.2} points per arrival; visits {:.3}, forced breaks {:.4} ({:.2}%)",
                    k, lab(sg), e[0], e[1] / e[0], e[2] / e[0], 100.0 * (e[1] - e[2]) / e[0], e[3], e[4], 100.0 * e[4] / e[3].max(1e-12)); }
            for &sg in &sl { let vs = rp(&|x| x == sg); let ps: f64 = init.iter().map(|&(b, p)| p * vs[&g.age(b)][sp.idx(g.age(b), b)]).sum();
                let e = fwdp(&optp, &vt, &vt, &vs); let a = e.get(&sg).cloned().unwrap_or_default();
                println!("frame k {} only {:9}: P {:.4} (loss {:.4} points from the start); at V*'s arrivals (mass {:.4}): V* {:.4}, restricted {:.4}, gap {:.2} points per arrival",
                    k, lab(sg), 100.0 * ps, 100.0 * (pst - ps), a[0], a[1] / a[0].max(1e-12), a[2] / a[0].max(1e-12), 100.0 * (a[1] - a[2]) / a[0].max(1e-12)); }
        }
        return; }
