# architecture agent 2026-11-25: G2048_F12=STORE[:HI], data's free12 policy (repr_freesolve3) as an advisor before every other source
import sys
p = f"{sys.argv[1]}/src/bin/luck.rs"; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
a = """    let blist: Option<usize> = std::env::var("G2048_BLIST").ok().map(|v| v.parse().expect("G2048_BLIST=I (a --umask table)"));\n"""
rep(a, a + """    // G2048_F12=STORE[:HI] (architecture agent 2026-11-25, the coordinator's free12 test): data's free12 policy (repr_freesolve3, the
    // stage with the walls 16384 8192 4096 2048 and one 2048) as a mask store (chainstore maskbuild) keyed by the masked key: every cell
    // of 2048 and up set to 15, the least of the 8 turns. On a board with those walls and a tile sum under HI (default none) that the
    // store holds, the stored move is played before every other source (tablebases, envelope, frames, tables, search). The stored bits
    // name moves in the frame of that least turn (the real board turned the same way, so walls keep their values); G2048_F12RANK=1 reads
    // them as ranks of the legal moves sorted by (key of the afterstate, direction) instead. srclog code 1 (forced), table 7.
    let f12: Option<(g2048::chainstore::ChainStore, u64)> = std::env::var("G2048_F12").ok().filter(|v| !v.is_empty()).map(|v| {
        let (p, hi) = match v.rsplit_once(':') { Some((p, h)) if h.parse::<u64>().is_ok() => (p.to_string(), h.parse().unwrap()), _ => (v.clone(), u64::MAX) };
        let cs = g2048::chainstore::ChainStore::load(&p).unwrap(); eprintln!("G2048_F12: {p}, {} boards, tile sums under {hi}", cs.bytes().2); (cs, hi) });
    let f12rank = std::env::var("G2048_F12RANK").map_or(false, |v| v == "1"); let f12n = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
""")
a = "            let mut tbhit = false;\n"
rep(a, a + """            let mut f12h = false;
            if let Some((fs, hi)) = &f12 { if sum < *hi && { let mut v: Vec<u64> = (0..16).map(|i| (b >> (4 * i)) & 15).collect(); v.sort_unstable_by(|x, y| y.cmp(x)); v[0] == 14 && v[1] == 13 && v[2] == 12 && v[3] == 11 && v[4] < 11 } {
                f12n[0].fetch_add(1, Relaxed);
                let mk = |x: u64| { let mut m = x; for i in 0..16 { if (x >> (4 * i)) & 15 >= 11 { m |= 15 << (4 * i); } } m };
                let key = |x: u64| { let m = mk(x); (0..8).map(|s| g2048::blkt::fsym(m, s)).min().unwrap() };
                let mb = mk(b); let (mut k, mut s0) = (mb, 0usize); for s9 in 1..8 { let y = g2048::blkt::fsym(mb, s9); if y < k { k = y; s0 = s9; } }
                if let Some(r) = fs.sc[0].get(k) { let m = (r * 15.0).round() as u32; f12n[1].fetch_add(1, Relaxed);
                    let d = if f12rank { let mut rk: Vec<(u64, usize)> = (0..4).filter_map(|d| { let y = t.mv(b, d).0; if y == b { None } else { Some((key(y), d)) } }).collect(); rk.sort_unstable();
                            rk.iter().enumerate().find(|(i, _)| m >> i & 1 == 1).map(|(_, x)| x.1) }
                        else { let tb = g2048::blkt::fsym(b, s0); (0..4).filter(|&d2| m >> d2 & 1 == 1).find_map(|d2| { let ta = t.mv(tb, d2).0; if ta == tb { return None; }
                            (0..4).find(|&d| { let y = t.mv(b, d).0; y != b && g2048::blkt::fsym(y, s0) == ta }) }) };
                    if let Some(d) = d { let (z, r) = t.mv(b, d); pm = Some((z, r)); fum = true; ufz = true; uli = 7; f12h = true; f12n[2].fetch_add(1, Relaxed); } } } }
""")
a = "let eh = if infr || loff || tbhit || am.env { false }"
rep(a, "let eh = if infr || loff || tbhit || f12h || am.env { false }")
a = "    if umforced { println!("
rep(a, """    if f12.is_some() { println!("luck | G2048_F12: {} boards with the free12 walls, {} held by the store, {} moves played from it", f12n[0].load(Relaxed), f12n[1].load(Relaxed), f12n[2].load(Relaxed)); }
""" + a)
rep("if !eh && !spols.is_empty() {", "if !eh && !f12h && !spols.is_empty() {")
open(p, "w").write(s); print("patched")
