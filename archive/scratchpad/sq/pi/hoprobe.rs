/// hoprobe OUT.txt UM0..UM5 -- TRACE.tr... (Lean 2026-11-27, the coordinator's three exit probes): the exits of handoff.txt in the
/// uni6x stage (h 0, 30720 to 31744) and the uni8q stage (h 1, 31744 to 32640), with the boards. One line per exit after an in-list board:
/// game won h exit_sum exit_home pb y legal keep src adv_next adv_st11k nextkeep nextcorner back srcj advj playedj keepj deadp deadalt cornp cornalt
/// pb: the board before the exit, y: the afterstate played there (hex). legal, keep: bits of the legal moves and of those whose
/// afterstate (a 2 in its first empty cell) stays in the list. src: the first table in live order that advises on pb (6 none).
/// adv_next, adv_st11k: the advice bits of the stage's table and of st11k on pb (16 none). nextkeep, nextcorner: 1 if every move the
/// stage's table allows on pb stays in the list / keeps the largest tile in a corner (9 if it gives no advice).
/// For forced exits (keep 0): j is the latest board of the stage before pb with two or more list-keeping moves; back = pb's index
/// minus j's; srcj, advj: who advised at j and the stage table's bits; playedj, keepj: the move played and the keeping bits; deadp,
/// deadalt: the chance over the spawn that the board after the played move (the best other keeping move) has no list-keeping move;
/// cornp, cornalt: 1 if that afterstate keeps the largest tile in a corner. 99 / 9 when there is no such j.
fn hoprobe(a: &[String]) {
    use g2048::blku::tile_sum; use std::io::Write;
    let um: Vec<UMask> = (3..9).map(|i| UMask::open(&a[i])).collect(); let t = Tables::new();
    let src = |b: u64| -> usize { for i in 0..6 { if um[i].advise(b, |d| t.mv(b, d).0).is_some() { return i; } } 6 };
    let home = |b: u64| { let m = (0..16).map(|i| (b >> (4 * i)) & 15).max().unwrap(); [0usize, 3, 12, 15].iter().any(|&c| (b >> (4 * c)) & 15 == m) };
    let bits = |m: Option<[bool; 4]>| -> u32 { m.map_or(16, |m| (0..4).fold(0, |x, d| x | ((m[d] as u32) << d))) };
    let hs: [(u64, u64, usize); 2] = [(30720, 31744, 3), (31744, 32640, 1)];
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[2]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); drop(raw);
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().flat_map_iter(|(gi, g)| { let n = g.len() / 2; let mut out = Vec::new();
            for (h, &(s0, s1, nx)) in hs.iter().enumerate() { let nt = &um[nx].t;
                let term = |b: u64| (0..16).any(|c| (b >> (4 * c)) & 15 == nt.target) || (nt.dup > 0 && g2048::blku::doubled_t(b, nt.dup, nt.target));
                let inl = |b: u64| nt.locate(b).is_some();
                let sp2 = |y: u64| (0..16).find(|&c| (y >> (4 * c)) & 15 == 0).map_or(y, |c| y | 1 << (4 * c));
                let keepb = |b: u64| -> u32 { (0..4).fold(0, |x, d| { let y = t.mv(b, d).0; if y != b && inl(sp2(y)) { x | 1 << d } else { x } }) };
                let legalb = |b: u64| -> u32 { (0..4).fold(0, |x, d| if t.mv(b, d).0 != b { x | 1 << d } else { x }) };
                let dead = |y: u64| -> f64 { let e: Vec<usize> = (0..16).filter(|&c| (y >> (4 * c)) & 15 == 0).collect(); if e.is_empty() { return 1.0; } let mut p = 0.0;
                    for &c in &e { for (v, q) in [(1u64, 0.9), (2u64, 0.1)] { let b2 = y | v << (4 * c); if keepb(b2) == 0 { p += q / e.len() as f64; } } } p };
                let Some(e) = (0..n).find(|&k| tile_sum(g[2 * k]) >= s0) else { continue }; let b0 = g[2 * e]; if tile_sum(b0) >= s1 || term(b0) || !inl(b0) { continue; }
                let mut kx = None; for k in e..n { let b = g[2 * k]; if tile_sum(b) >= s1 || term(b) { break; } if !inl(b) { kx = Some(k); break; } }
                let Some(k) = kx else { continue }; if k == e { continue; }
                let (pb, y, xb) = (g[2 * (k - 1)], g[2 * (k - 1) + 1], g[2 * k]); let (lg, kp) = (legalb(pb), keepb(pb));
                let an = um[nx].advise(pb, |d| t.mv(pb, d).0); let a11 = um[2].advise(pb, |d| t.mv(pb, d).0);
                let (nk, nc) = match an { None => (9u8, 9u8), Some(m) => { let al: Vec<usize> = (0..4).filter(|&d| m[d]).collect();
                    ((al.iter().all(|&d| inl(sp2(t.mv(pb, d).0)))) as u8, (al.iter().all(|&d| home(t.mv(pb, d).0))) as u8) } };
                let mut tail = String::from("99 9 16 9 0 99 99 9 9");
                if kp == 0 { if let Some(j) = (e..k - 1).rev().find(|&j| keepb(g[2 * j]).count_ones() >= 2) { let bj = g[2 * j]; let yj = g[2 * j + 1];
                    let pd = (0..4).find(|&d| t.mv(bj, d).0 == yj).unwrap_or(9); let kj = keepb(bj); let dp = dead(yj);
                    let (mut da, mut ca) = (2.0f64, 0u8); for d in 0..4 { if kj >> d & 1 == 1 && d != pd { let ya = t.mv(bj, d).0; let x = dead(ya); if x < da { da = x; ca = home(ya) as u8; } } }
                    tail = format!("{} {} {} {} {} {:.4} {:.4} {} {}", k - 1 - j, src(bj), bits(um[nx].advise(bj, |d| t.mv(bj, d).0)), pd, kj, dp, da, home(yj) as u8, ca); } }
                out.push(format!("{} {} {} {} {} {:016x} {:016x} {} {} {} {} {} {} {} {}\n", g0 + gi as u32, won[gi] as u8, h, tile_sum(xb), home(xb) as u8, pb, y, lg, kp, src(pb), bits(an), bits(a11), nk, nc, tail)); }
            out.into_iter() }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; eprintln!("hoprobe: {tr}"); }
    eprintln!("hoprobe: {g0} games");
}
