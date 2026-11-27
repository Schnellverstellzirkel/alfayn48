import sys
p = sys.argv[1]; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, (a[:70], s.count(a)); s = s.replace(a, b)
# setup after topok
rep("    let topok = |b: u64| ureltop == 0 || (0..16).any(|i| (b >> (4 * i)) & 15 >= ureltop);\n",
"""    let topok = |b: u64| ureltop == 0 || (0..16).any(|i| (b >> (4 * i)) & 15 >= ureltop);
    // G2048_GAPSHIFT=1 (architecture agent, 2026-11-24, coordinator's order; Lean's gap shift at real scale): at a root that no
    // masked table, relabelled table or frame answered, the board is read one stage down: the highest level absent below the
    // largest tile is found and every tile above it is lowered one exponent. The map keeps equal tiles equal and distinct
    // tiles distinct, so a move is legal on the board exactly when it is legal on the image, and the image's mask is read as
    // the board's. Asked: the --umask tables named in G2048_GAPTABS (default st11k,st12i,st13c), in that order. The search
    // chooses among the allowed moves, as at the rel3 site. G2048_GAPSHIFT=2 also asks on boards a frame holds. Off: no change.
    let gapshift: u32 = std::env::var("G2048_GAPSHIFT").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let gapsel: Vec<usize> = { let want: Vec<String> = std::env::var("G2048_GAPTABS").unwrap_or_else(|_| "st11k,st12i,st13c".into()).split(',').map(|x| x.to_string()).collect();
        want.iter().filter_map(|w| umn.iter().position(|n| n == w)).collect() };
    if gapshift > 0 { assert!(!gapsel.is_empty(), "G2048_GAPSHIFT: none of the G2048_GAPTABS tables is given with --umask"); }
    let gshift = |b: u64| -> u64 { let mut pres = 0u32; let mut mx = 0u32; for i in 0..16 { let e = ((b >> (4 * i)) & 15) as u32; if e > 0 { pres |= 1 << e; mx = mx.max(e); } }
        let Some(h) = (1..mx).rev().find(|&h| pres >> h & 1 == 0) else { return b };
        let mut y = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; y |= (if e as u32 > h { e - 1 } else { e }) << (4 * i); } y };
    // hits by stage (tile sum bands 0..16384, ..24576, ..28672, ..30720, ..31744, 31744+) and table, and moves the search changed
    let gapc: Vec<AtomicU64> = (0..6 * 4).map(|_| AtomicU64::new(0)).collect(); let gapch = AtomicU64::new(0); let gaptry = AtomicU64::new(0);
""")
# site after rel3 site
rep("""                if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); urh = true; urcnt[li].0.fetch_add(1, Relaxed); if nd != bd { urcnt[li].1.fetch_add(1, Relaxed); } } } } }
""", """                if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); urh = true; urcnt[li].0.fetch_add(1, Relaxed); if nd != bd { urcnt[li].1.fetch_add(1, Relaxed); } } } } }
            if gapshift > 0 && pm.is_none() && !loff && (gapshift == 2 || !anyframe(b)) { let g2 = gshift(b); if g2 != b { gaptry.fetch_add(1, Relaxed);
                if let Some((k, adv)) = gapsel.iter().enumerate().filter(|(_, &li)| am.um >> li & 1 == 0).find_map(|(k, &li)| umasks[li].advise(g2, |d| t.mv(g2, d).0).map(|x| (k, x))) {
                    let sc = s.scores(b, ply); let (mut bd, mut bs, mut nd, mut ns) = (4usize, f32::MIN, 4usize, f32::MIN);
                    for d in 0..4 { if let Some(q) = sc[d] { if q > ns { ns = q; nd = d; } if adv[d] && q > bs { bs = q; bd = d; } } }
                    if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); let band = [16384u64, 24576, 28672, 30720, 31744].iter().filter(|&&x| sum as u64 >= x).count();
                        gapc[band * 4 + k.min(3)].fetch_add(1, Relaxed); if nd != bd { gapch.fetch_add(1, Relaxed); } } } } }
""")
rep("    for (i, c) in urcnt.iter().enumerate() {",
"""    if gapshift > 0 { let names: Vec<&str> = gapsel.iter().map(|&li| umn[li].as_str()).collect();
        println!("luck | G2048_GAPSHIFT={}: {} roots shifted and asked, {} moves from a shifted table ({} changed from the search's own move), {:.3} a game | by stage (tile sum from 0, 16384, 24576, 28672, 30720, 31744), per table {:?}: {}", gapshift, gaptry.load(Relaxed),
            gapc.iter().map(|x| x.load(Relaxed)).sum::<u64>(), gapch.load(Relaxed), gapc.iter().map(|x| x.load(Relaxed)).sum::<u64>() as f64 / (games * karms).max(1) as f64, names,
            (0..6).map(|bd| (0..names.len().min(4)).map(|k| gapc[bd * 4 + k].load(Relaxed).to_string()).collect::<Vec<_>>().join("/")).collect::<Vec<_>>().join(" ")); }
    for (i, c) in urcnt.iter().enumerate() {""")
open(p, "w").write(s); print("patched")
