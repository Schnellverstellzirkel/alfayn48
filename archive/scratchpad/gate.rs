    // gate mode (env GATE, Lean agent 2026-11-23): depth by the root's empty cells at equal total nodes. Depth-k player =
    // argbest of qs over vj[k-1]; nodes = leaves of the unpruned depth-k tree from the root (N_k). A targeted gate plays depth hi
    // where the root has the gated empty count and lo elsewhere; its control plays hi on a hashed share q of roots, with q set
    // by bisection so the total nodes match. Cost is against V*, by the root's empty cells (0, 1, 2, 3+).
    if std::env::var("GATE").is_ok() {
        let kmx = vj.len(); let emp = |s: u64| (0..n).filter(|&i| G::get(s, i) == 0).count();
        let term = |s: u64| g.maxe(s) >= t || (0..4).all(|d| g.mv(s, d) == s);
        let mut nks: Vec<Val> = vec![sp.ages.iter().map(|&ag| (ag, vec![1.0; sp.states[&ag].len()])).collect()];
        for _ in 1..=kmx { let prev = nks.last().unwrap();
            let cur: Val = sp.ages.iter().map(|&ag| (ag, sp.states[&ag].par_iter().map(|&s| { if term(s) { return 1.0; } let mut c = 0.0;
                for d in 0..4 { let x = g.mv(s, d); if x == s { continue; } for i in 0..n { if G::get(x, i) != 0 { continue; }
                    let (a2, a4) = (ag + 2, ag + 4); let s2 = g.sym(x | (1u64 << (4 * i))); let s4 = g.sym(x | (2u64 << (4 * i)));
                    c += prev.get(&a2).map_or(1.0, |v| v[sp.idx(a2, s2)]) + prev.get(&a4).map_or(1.0, |v| v[sp.idx(a4, s4)]); } } c }).collect())).collect();
            nks.push(cur); }
        eprintln!("leaf counts {:.1} s", t0.elapsed().as_secs_f64());
        let mix = |mut z: u64| -> u64 { z = z.wrapping_add(0x9E3779B97F4A7C15); z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) };
        let hsh = |s: u64| (mix(s) >> 11) as f64 / (1u64 << 53) as f64;
        // returns P, total nodes, per empty bin [visits, cost, nodes, visits at hi depth]
        let run = |kof: &(dyn Fn(u64) -> usize + Sync)| -> (f64, f64, [[f64; 4]; 4]) {
            let mut mass: HashMap<u64, Vec<f64>> = HashMap::new(); let (mut pw, mut nod) = (0.0, 0.0); let mut bins = [[0.0f64; 4]; 4];
            for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr; }
            for &ag in sp.ages.iter() { let Some(layer) = mass.remove(&ag) else { continue }; let st = &sp.states[&ag];
                let mvs: Vec<(Option<usize>, usize)> = layer.par_iter().enumerate().map(|(i, &m)| if m > 0.0 && g.maxe(st[i]) < t { let k = kof(st[i]); (argbest(&sp.qs(&vj[k - 1], ag, st[i]), &|_| true), k) } else { (None, 0) }).collect();
                for (i, &m) in layer.iter().enumerate() { if m <= 0.0 { continue; } let s = st[i]; if g.maxe(s) >= t { pw += m; continue; }
                    let (Some(d), k) = mvs[i] else { continue }; let e = emp(s).min(3); let qs = sp.qs(&vt, ag, s); let c = best(&qs).unwrap() - qs[d].unwrap();
                    let nn = nks[k][&ag][i]; nod += m * nn; let bb = &mut bins[e]; bb[0] += m; bb[1] += m * c; bb[2] += m * nn; if k > 0 { bb[3] += m * k as f64; }
                    let x = g.mv(s, d); let ne = emp(x);
                    for c2 in 0..n { if G::get(x, c2) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                        let s2 = g.sym(x | (tv << (4 * c2))); let a2 = ag + da; let j = sp.idx(a2, s2);
                        mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += m * pt / ne as f64; } } } }
            (pw, nod, bins) };
        let fmt = |b: &[[f64; 4]; 4]| -> String { (0..4).map(|e| format!("{}{}: visits {:.2} cost {:.2} pts mean depth {:.2} nodes {:.3e}", e, if e == 3 { "+" } else { "" }, b[e][0], 100.0 * b[e][1], b[e][3] / b[e][0].max(1e-12), b[e][2])).collect::<Vec<_>>().join(" | ") };
        for k in 1..=kmx { let (p, nd, b) = run(&|_| k); println!("gate uniform depth {}: P {:.4} nodes {:.4e} | {}", k, 100.0 * p, nd, fmt(&b)); }
        let pairs: Vec<(usize, usize)> = std::env::var("GPAIRS").map(|x| x.split(',').map(|y| { let mut it = y.split(':'); (it.next().unwrap().parse().unwrap(), it.next().unwrap().parse().unwrap()) }).collect()).unwrap_or(vec![(4, 6), (4, 8), (6, 8), (6, 10), (8, 10)]);
        let gates: Vec<(&str, usize, usize)> = vec![("empty 0", 0, 0), ("empty 1", 1, 1), ("empty 0-1", 0, 1), ("empty 0-2", 0, 2)];
        for &(lo, hi) in &pairs { if hi > kmx { continue; }
            for &(gn, e0, e1) in &gates {
                let (p, nd, b) = run(&|s| { let e = emp(s); if e >= e0 && e <= e1 { hi } else { lo } });
                let (mut qa, mut qb) = (0.0f64, 1.0f64); let mut ctl = (0.0, 0.0, [[0.0f64; 4]; 4]);
                for _ in 0..9 { let q = 0.5 * (qa + qb); ctl = run(&|s| if hsh(s) < q { hi } else { lo }); if ctl.1 < nd { qa = q; } else { qb = q; } }
                println!("gate {}:{} {}: P {:.4} nodes {:.4e} | control (hashed share {:.3}): P {:.4} nodes {:.4e} | gain {:+.4} points", lo, hi, gn, 100.0 * p, nd, 0.5 * (qa + qb), 100.0 * ctl.0, ctl.1, 100.0 * (p - ctl.0));
                println!("gate {}:{} {} bins: {}", lo, hi, gn, fmt(&b)); println!("gate {}:{} {} control bins: {}", lo, hi, gn, fmt(&ctl.2)); } }
        return; }
