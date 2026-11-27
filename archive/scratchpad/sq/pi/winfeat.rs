/// winfeat LO HI STEP OUT -- TRACE.tr... (Lean 2026-11-27, upstream separation of the rank 1-2 games): per game, at each tile sum
/// S = LO, LO+STEP, .. HI, features of the first board at sum S or more; and every merge making 512 or more between LO and HI.
/// Lines "b game won S empty c16 chain chainx p8 p4 row breaks bigoff small smallsum" and "m game won sum exp empty_before".
/// c16: the 16384 in a corner. chain: links from the largest tile through adjacent cells to each next-largest tile (strictly smaller),
/// chainx: the links where the exponent drops by exactly 1. p8: the 8192 next to the 16384 on the 16384's edge (0), next to it off the
/// edge or with the 16384 off its corner (1), not next to it (2), no 8192 (3). p4: the 4096 next to the 8192 on the 16384-8192 line (0),
/// next to it off that line (1), not next to it (2), no 4096 or no line (3). row: 16384 8192 4096 2048 fill an edge in order from a
/// corner. breaks: rows and columns with more than two tiles that are not monotone. bigoff: tiles of 256 or more outside the chain.
/// small: tiles under 64; smallsum: their sum.
fn winfeat(a: &[String]) {
    use g2048::blku::tile_sum; use std::io::Write;
    let (lo, hi, st): (u64, u64, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].parse().unwrap());
    let nib = |b: u64, i: usize| ((b >> (4 * i)) & 15) as u8;
    let adj = |x: usize, y: usize| (x / 4 == y / 4 && (x as i32 - y as i32).abs() == 1) || (x % 4 == y % 4 && (x as i32 - y as i32).abs() == 4);
    let corner = |x: usize| x == 0 || x == 3 || x == 12 || x == 15;
    let edge_line = |x: usize, y: usize| (x / 4 == y / 4 && (x / 4 == 0 || x / 4 == 3)) || (x % 4 == y % 4 && (x % 4 == 0 || x % 4 == 3));
    let feat = |b: u64| -> String {
        let mut t: Vec<(u8, usize)> = (0..16).map(|i| (nib(b, i), i)).filter(|x| x.0 > 0).collect(); t.sort_by(|x, y| y.0.cmp(&x.0));
        let empty = 16 - t.len(); let c16 = corner(t[0].1) as u8;
        let mut chain = 0; let mut chainx = 0; for i in 0..t.len() - 1 { if t[i + 1].0 >= t[i].0 || !adj(t[i].1, t[i + 1].1) { break; } chain += 1; if t[i + 1].0 + 1 == t[i].0 { chainx += 1; } }
        let f = |e: u8| (0..16).find(|&i| nib(b, i) == e);
        let (c14, c13, c12, c11) = (f(14), f(13), f(12), f(11));
        let p8 = match (c14, c13) { (Some(x), Some(y)) => if adj(x, y) { if corner(x) && edge_line(x, y) { 0 } else { 1 } } else { 2 }, _ => 3 };
        let p4 = match (c14, c13, c12) { (Some(x), Some(y), Some(z)) if adj(x, y) => if adj(y, z) && z != x { if (x / 4 == y / 4 && y / 4 == z / 4) || (x % 4 == y % 4 && y % 4 == z % 4) { 0 } else { 1 } } else { 2 }, _ => 3 };
        let row = match (c14, c13, c12, c11) { (Some(x), Some(y), Some(z), Some(w)) => (corner(x) && corner(w) && adj(x, y) && adj(y, z) && adj(z, w) && edge_line(x, w) && edge_line(x, y)) as u8, _ => 0 };
        let mut breaks = 0; for k in 0..4 { for line in [[4 * k, 4 * k + 1, 4 * k + 2, 4 * k + 3], [k, k + 4, k + 8, k + 12]] {
            let v: Vec<i32> = line.iter().map(|&i| nib(b, i) as i32).filter(|&x| x > 0).collect(); if v.len() > 2 && v.windows(2).any(|w| w[1] > w[0]) && v.windows(2).any(|w| w[1] < w[0]) { breaks += 1; } } }
        let bigoff = t.iter().skip(chain + 1).filter(|x| x.0 >= 8).count(); let small: Vec<u64> = t.iter().filter(|x| x.0 < 6).map(|x| 1u64 << x.0).collect();
        format!("{empty} {c16} {chain} {chainx} {p8} {p4} {row} {breaks} {bigoff} {} {}", small.len(), small.iter().sum::<u64>()) };
    let mexp = |b: u64, y: u64| -> u8 { let mut c = [0i32; 16]; for i in 0..16 { c[nib(b, i) as usize] += 1; c[nib(y, i) as usize] -= 1; }
        for e in (1..16).rev() { if c[e] != 0 { return if c[e] < 0 { e as u8 } else { 0 }; } } 0 };
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[5]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); drop(raw);
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().map(|(gi, g)| { let n = g.len() / 2; let gid = g0 + gi as u32; let wn = won[gi] as u8; let mut out = String::new();
            let mut k = 0; let mut s = lo; while s <= hi { while k < n && tile_sum(g[2 * k]) < s { k += 1; } if k >= n { break; } out += &format!("b {gid} {wn} {s} {}\n", feat(g[2 * k])); s += st; }
            for k in 0..n { let (b, y) = (g[2 * k], g[2 * k + 1]); let sb = tile_sum(b); if sb < lo || sb >= hi { continue; } let e = mexp(b, y); if e >= 9 { out += &format!("m {gid} {wn} {sb} {e} {}\n", (0..16).filter(|&i| nib(b, i) == 0).count()); } }
            out }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; eprintln!("winfeat: {tr}"); }
    eprintln!("winfeat: {g0} games");
}
