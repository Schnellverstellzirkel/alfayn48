/// decs LIST LO HI OUT UM0..UM5 -- TRACE.tr... (Lean 2026-11-27): every move of the listed games (LIST: one game id per line, ids
/// counted over the traces in the order given) with board tile sum in [LO, HI). Line "game won k sum src legal board after", where src
/// is the first of the six tables that advises the board (6 = none, the search) and legal the bit set of legal moves.
fn decs(a: &[String]) {
    use g2048::blku::tile_sum; use std::io::Write;
    let want: std::collections::HashSet<u32> = std::fs::read_to_string(&a[2]).unwrap().lines().filter_map(|l| l.trim().parse().ok()).collect();
    let (lo, hi): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let um: Vec<UMask> = (6..12).map(|i| UMask::open(&a[i])).collect(); let t = Tables::new();
    let src = |b: u64| -> usize { for i in 0..6 { if um[i].advise(b, |d| t.mv(b, d).0).is_some() { return i; } } 6 };
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[5]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); drop(raw);
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().filter(|(gi, _)| want.contains(&(g0 + *gi as u32))).map(|(gi, g)| { let n = g.len() / 2; let mut out = String::new();
            for k in 0..n { let (b, y) = (g[2 * k], g[2 * k + 1]); let s = tile_sum(b); if s < lo || s >= hi { continue; }
                let mut lg = 0u32; for d in 0..4 { if t.mv(b, d).0 != b { lg |= 1 << d; } }
                out += &format!("{} {} {k} {s} {} {lg} {:016x} {:016x}\n", g0 + gi as u32, won[gi] as u8, src(b), b, y); }
            out }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; eprintln!("decs: {tr}"); }
    eprintln!("decs: {g0} games");
}
