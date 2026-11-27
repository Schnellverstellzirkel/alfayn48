/// cleave OUT.txt UM0..UM5 -- TRACE.tr... (Lean 2026-11-27, where the 16384 comes off its corner): per game with a 16384, the first
/// played move that takes the 16384 from a corner to a cell that is not a corner. One line per game: game won n_leaves sum src legal
/// keep returns board after alt (hex) where n_leaves counts every such move in the game, sum is the tile sum at the first one, src the
/// first live table that advises there (6 none), legal and keep the bits of the legal moves and of those that keep the 16384 in a
/// corner, returns 1 if the 16384 is in a corner again later in the game, board and after the board and the played afterstate, alt the
/// afterstates of the corner-keeping moves joined by commas (0 if none). Games without a leave: sum 0.
fn cleave(a: &[String]) {
    use g2048::blku::tile_sum; use std::io::Write;
    let um: Vec<UMask> = (3..9).map(|i| UMask::open(&a[i])).collect(); let t = Tables::new();
    let src = |b: u64| -> usize { for i in 0..6 { if um[i].advise(b, |d| t.mv(b, d).0).is_some() { return i; } } 6 };
    let cell14 = |b: u64| (0..16).find(|&c| (b >> (4 * c)) & 15 == 14);
    let corner = |b: u64| cell14(b).map_or(false, |c| [0usize, 3, 12, 15].contains(&c));
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[2]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); drop(raw);
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().filter_map(|(gi, g)| { let n = g.len() / 2;
            if !(0..n).any(|k| cell14(g[2 * k]).is_some()) { return None; }
            let lv: Vec<usize> = (0..n).filter(|&k| corner(g[2 * k]) && cell14(g[2 * k + 1]).is_some() && !corner(g[2 * k + 1])).collect();
            let Some(&k) = lv.first() else { return Some(format!("{} {} 0 0 9 0 0 0 0 0 0\n", g0 + gi as u32, won[gi] as u8)) };
            let (b, y) = (g[2 * k], g[2 * k + 1]); let (mut lg, mut kp) = (0u32, 0u32); let mut alt: Vec<String> = Vec::new();
            for d in 0..4 { let z = t.mv(b, d).0; if z == b { continue; } lg |= 1 << d; if corner(z) { kp |= 1 << d; alt.push(format!("{:016x}", z)); } }
            let ret = (k + 1..n).any(|j| corner(g[2 * j]));
            Some(format!("{} {} {} {} {} {} {} {} {:016x} {:016x} {}\n", g0 + gi as u32, won[gi] as u8, lv.len(), tile_sum(b), src(b), lg, kp, ret as u8, b, y, if alt.is_empty() { "0".to_string() } else { alt.join(",") })) }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; eprintln!("cleave: {tr}"); }
    eprintln!("cleave: {g0} games");
}
