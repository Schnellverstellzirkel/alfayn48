/// handoff OUT.txt STORE UM0..UM5 -- TRACE.tr... (Lean 2026-11-27, coordinator's handoff study): for each game and each handoff
/// (0: st11k to uni6x at 30720, 1: uni6x to uni8q at 31744, 2: uni8q to sq8y at 32640, 3: the mask store STORE in uni8q's place at
/// 31744), the arrival board (the first board at the handoff's tile sum) and the stage after it (up to the next handoff's sum).
/// UM0..UM5 are the live UMASK tables in their order (sq8y uni8q st11k uni6x st13c st12i). In the list: the next table locates the
/// board (handoff 3: the store holds its canonical board). One line per game and handoff: game won h arrival_sum in_list home
/// in_later boards_outside src0..src6 (the first table in live order that advises on each board outside before the game enters the
/// list; 6 = no table: frames, envelope or search) adv_u8 held_adv adv_not_held held_noadv (handoff 3 only: over the stage, boards
/// where uni8q advises, of those held by the store, not held, and held boards where uni8q gives no advice). home: the largest tile in
/// a corner.
fn handoff(a: &[String]) {
    use g2048::blku::tile_sum; use std::io::{Read, Write};
    let out = &a[2]; let ms = g2048::chainstore::ChainStore::load(&a[3]).unwrap(); let um: Vec<UMask> = (4..10).map(|i| UMask::open(&a[i])).collect(); let t = Tables::new();
    let held = |b: u64| { let mut k = b; for s in 1..8 { let x = g2048::blkt::fsym(b, s); if x < k { k = x; } } ms.sc[0].get(k).is_some() };
    let src = |b: u64| -> usize { for i in 0..6 { if um[i].advise(b, |d| t.mv(b, d).0).is_some() { return i; } } 6 };
    let home = |b: u64| { let m = (0..16).map(|i| (b >> (4 * i)) & 15).max().unwrap(); [0usize, 3, 12, 15].iter().any(|&c| (b >> (4 * c)) & 15 == m) };
    let hs: [(u64, u64, usize); 4] = [(30720, 31744, 3), (31744, 32640, 1), (32640, u64::MAX, 0), (31744, 32640, 9)];
    let mut o = std::io::BufWriter::new(std::fs::File::create(out).unwrap()); let mut g0 = 0u32;
    let doit = |gs: &[Vec<u64>], won: &[bool], g0: u32| -> Vec<String> { gs.par_iter().enumerate().flat_map_iter(|(gi, g)| { let n = g.len() / 2; let mut lines = Vec::new();
        for (h, &(s0, s1, nx)) in hs.iter().enumerate() {
            let inl = |b: u64| if nx == 9 { held(b) } else { um[nx].t.locate(b).is_some() };
            let Some(e) = (0..n).find(|&k| tile_sum(g[2 * k]) >= s0) else { continue }; let b0 = g[2 * e]; if tile_sum(b0) >= s1 { continue; }
            let il = inl(b0); let mut later = false; let mut nout = 0; let mut sc = [0u32; 7]; let (mut adv, mut ha, mut an, mut hn) = (0u32, 0u32, 0u32, 0u32);
            let mut inside = il;
            for k in e..n { let b = g[2 * k]; if tile_sum(b) >= s1 { break; }
                if !inside { if inl(b) { inside = true; later = true; } else { nout += 1; sc[src(b)] += 1; } }
                if nx == 9 { let ad = um[1].advise(b, |d| t.mv(b, d).0).is_some(); let hd = held(b); if ad { adv += 1; if hd { ha += 1; } else { an += 1; } } else if hd { hn += 1; } } }
            lines.push(format!("{} {} {} {} {} {} {} {} {} {} {} {} {}\n", g0 + gi as u32, won[gi] as u8, h, tile_sum(b0), il as u8, home(b0) as u8, later as u8, nout,
                sc.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" "), adv, ha, an, hn)); }
        lines.into_iter() }).collect() };
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(tr).unwrap()); let mut buf = vec![0u8; 1 << 23];
        let (mut cur, mut gs, mut gw): (Vec<u64>, Vec<Vec<u64>>, Vec<bool>) = (Vec::new(), Vec::new(), Vec::new()); let mut gn = 0usize; let mut first = g0;
        loop { let mut got = 0; while got < buf.len() { let q = f.read(&mut buf[got..]).unwrap(); if q == 0 { break; } got += q; } if got == 0 { break; }
            for c in buf[..got].chunks_exact(8) { let x = u64::from_le_bytes(c.try_into().unwrap()); if x != 0 { cur.push(x); continue; }
                gs.push(std::mem::take(&mut cur)); gw.push(won[gn]); gn += 1;
                if gs.len() == 1024 { for l in doit(&gs, &gw, first) { o.write_all(l.as_bytes()).unwrap(); } first += gs.len() as u32; gs.clear(); gw.clear(); } } }
        if !gs.is_empty() { for l in doit(&gs, &gw, first) { o.write_all(l.as_bytes()).unwrap(); } }
        assert!(gn == won.len(), "{tr}: {gn} games in the trace, {} in the out file", won.len()); g0 += gn as u32; eprintln!("handoff: {tr} {gn} games"); }
    eprintln!("handoff: {g0} games");
}
