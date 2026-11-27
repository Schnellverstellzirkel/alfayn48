/// e9b (Lean 2026-11-27): e9 weighted by the optimum's own visits below the squeeze region (the entry move included). By the
/// performance difference identity the keeper's one-step losses with the optimum's moves sum to what the keeper loses on the
/// optimum's entries. Classes: corner held before, after the optimum's move, after the keeper's; chain length after each move
/// (steps from the largest tile to the next smaller tiles through adjacent cells, 0 to 3); the largest tile each move shifts;
/// whether the optimum's move enters the region; sum band of 64. Also the first divergence along each game.
fn e9b(t0: Instant) {
    let ly = enumerate(seeds0(), 9);
    let opt = solve(&ly, 9, |_, _| true, None);
    let corner = |b: u64| { let m = maxe(b); [0usize, 2, 6, 8].iter().any(|&c| cell(b, c) == m) };
    let adj = |c0: u8, c1: u8| (c0 / 3 == c1 / 3 && (c0 as i32 - c1 as i32).abs() == 1) || (c0 % 3 == c1 % 3 && (c0 as i32 - c1 as i32).abs() == 3);
    let chain = |a: u64| -> u8 { let t = top(a); let mut n = 0u8; for i in 0..3 { if t[i + 1].0 == 0 || t[i + 1].0 >= t[i].0 || !adj(t[i].1, t[i + 1].1) { break; } n += 1; } n };
    let shifted = |b: u64, a: u64| -> u8 { (0..9).filter(|&i| cell(b, i) != cell(a, i)).map(|i| cell(b, i)).max().unwrap_or(0) };
    for k in [3usize, 4, 5] {
        let emin = (9 - k) as u8; let s0: usize = (emin..=8).map(|e| 1usize << e).sum();
        let inr = |b: u64| maxe(b) == 8 && tsum(b) >= s0;
        let kp = solve(&ly, 9, |b, a| !inr(b) || has_nib(a, 9) || corner(a), None);
        let kpol: Vec<Vec<u8>> = (0..ly.len()).map(|l| ly[l].iter().enumerate().map(|(i, _)| if kp.pi[l][i] != 4 { kp.pi[l][i] } else { opt.pi[l][i] }).collect()).collect();
        let (po, _, ent) = fwd(&ly, &opt.pi, 9, |l, i, _| !inr(ly[l][i]));
        let mut kc = 0.0; for l in 0..ly.len().min(po.len()) { for i in 0..ly[l].len() { if po[l][i] > 0.0 && inr(ly[l][i]) { kc += po[l][i] * kp.v[l][i]; } } }
        let (pf, _, _) = fwd(&ly, &opt.pi, 9, |l, i, _| !inr(ly[l][i]) && (opt.pi[l][i] == kpol[l][i] || opt.pi[l][i] == 4 || kpol[l][i] == 4));
        let vo = |l: usize, b: u64, m: u8| -> f64 { let a = mv(b, m); if has_nib(a, 9) { 1.0 } else { aval(a, &ly[l + 1], &opt.v[l + 1], &ly[l + 2], &opt.v[l + 2]) } };
        let vk = |l: usize, b: u64, m: u8| -> f64 { let a = mv(b, m); if has_nib(a, 9) { 1.0 } else { aval(a, &ly[l + 1], &kp.v[l + 1], &ly[l + 2], &kp.v[l + 2]) } };
        type K = (bool, bool, bool, u8, u8, u8, u8, bool, usize);
        let mut cls: std::collections::HashMap<K, (f64, f64, f64, f64)> = std::collections::HashMap::new(); let (mut dm, mut tm, mut fm) = (0.0, 0.0, 0.0);
        for l in 0..NL { for i in 0..ly[l].len() { let b = ly[l][i]; let q = po[l][i]; if q == 0.0 || inr(b) || maxe(b) >= 9 { continue; } tm += q;
            let (mo, mk) = (opt.pi[l][i], kpol[l][i]); if mo == mk || mo == 4 || mk == 4 { continue; } dm += q;
            let qf = if pf[l][i] > 0.0 { pf[l][i] } else { 0.0 }; fm += qf;
            let (ao, ak) = (mv(b, mo), mv(b, mk));
            let key: K = (corner(b), corner(ao), corner(ak), chain(ao), chain(ak), shifted(b, ao), shifted(b, ak), maxe(ao) == 8 && tsum(b) + 2 >= s0, (tsum(b) / 64).min(7));
            let e = cls.entry(key).or_insert((0.0, 0.0, 0.0, 0.0)); e.0 += q; e.1 += q * (vk(l, b, mk) - vk(l, b, mo)); e.2 += q * (vo(l, b, mo) - vo(l, b, mk)); e.3 += qf; } }
        let mut cv: Vec<_> = cls.into_iter().collect(); cv.sort_by(|x, y| (y.1).1.partial_cmp(&(x.1).1).unwrap());
        let (sk, so): (f64, f64) = cv.iter().fold((0.0, 0.0), |a, x| (a.0 + (x.1).1, a.1 + (x.1).2));
        println!("E9b k={k}: optimum's entries {ent:.6}, keeper's value on them {:.6} against the optimum's {:.6}; check: keeper's region loss on them {:.3} points of game value", kc / ent, 0.0, 100.0 * 0.0);
        println!("   divergence mass {dm:.4} of {tm:.4} visits below the region; first divergences {fm:.4} per game; keeper's summed loss with the optimum's moves {:.3} points, optimum's summed gain over the keeper's moves {:.4} points  [{:.1}s]", 100.0 * sk, 100.0 * so, t0.elapsed().as_secs_f64());
        println!("   classes by the keeper's loss (corner before, corner after opt, after keeper, chain after opt, after keeper, largest shifted by opt, by keeper, opt enters region, sum band): mass, first-divergence mass, keeper's loss, optimum's gain (points, summed)");
        for (key, (m, lk, lo, mf)) in cv.iter().take(16) { println!("   {:?}: mass {:.4}, first {:.4}, keeper loses {:.3}, optimum gains {:.4}", key, m, mf, 100.0 * lk, 100.0 * lo); }
        let mut agg: std::collections::HashMap<(bool, bool, bool), (f64, f64, f64)> = std::collections::HashMap::new();
        for (key, (m, lk, lo, _)) in &cv { let e = agg.entry((key.0, key.1, key.2)).or_insert((0.0, 0.0, 0.0)); e.0 += m; e.1 += lk; e.2 += lo; }
        let mut av: Vec<_> = agg.into_iter().collect(); av.sort_by(|x, y| (y.1).1.partial_cmp(&(x.1).1).unwrap());
        for (key, (m, lk, lo)) in av { println!("   corner (before, opt, keeper) {:?}: mass {:.4}, keeper loses {:.3}, optimum gains {:.4}", key, m, 100.0 * lk, 100.0 * lo); }
        let mut ag2: std::collections::HashMap<(u8, u8), (f64, f64, f64)> = std::collections::HashMap::new();
        for (key, (m, lk, lo, _)) in &cv { let e = ag2.entry((key.3, key.4)).or_insert((0.0, 0.0, 0.0)); e.0 += m; e.1 += lk; e.2 += lo; }
        let mut a2: Vec<_> = ag2.into_iter().collect(); a2.sort_by(|x, y| (y.1).1.partial_cmp(&(x.1).1).unwrap());
        for (key, (m, lk, lo)) in a2 { println!("   chain (opt, keeper) {:?}: mass {:.4}, keeper loses {:.3}, optimum gains {:.4}", key, m, 100.0 * lk, 100.0 * lo); }
    }
}
