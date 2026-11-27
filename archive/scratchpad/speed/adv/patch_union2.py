# architecture agent 2026-11-24 21:30 (Lean: the union covers uni8q's place from 32512 to 32848 with its own list of 24,643
# arrangements, sq8y stays first): the store is asked in the place of the I-th table, after the tables before it, on a tile sum
# in G2048_CSWIN; when it does not answer, the I-th table and the rest are asked as without the store. Applied after patch_union.py.
import sys
root = sys.argv[1]
def sub(path, pairs):
    s = open(path).read()
    for old, new in pairs:
        n = s.count(old); assert n == 1, (path, n, old[:80]); s = s.replace(old, new)
    open(path, 'w').write(s)
L = f'{root}/src/bin/luck.rs'
s = open(L).read()
a = s.index("    // G2048_CHAINSTORE=PATH:I[,J...] (architecture agent 2026-11-24, coordinator's order)")
b = s.index("    let csc: Vec<AtomicU64> = (0..11).map(|_| AtomicU64::new(0)).collect();\n")
setup = r'''    // G2048_CHAINSTORE=PATH:I (architecture agent 2026-11-24, coordinator's orders of 19:25 and 21:15): a chain store (src/chainstore.rs)
    // asked in the place of the I-th --umask table, after the tables before it (sq8y stays first). On a board with a tile sum in
    // G2048_CSWIN=LO:HI (default 32512:32848, the union's window at level 0, Lean) that the store holds (a stored value at the scale the
    // board resolves to through the gap shift; a bag read does not count), the move is the best 2-ply move over the store's values
    // (a child it does not hold reads its bag class or 0, as data's repr_store2ply), when that best value is above 0. Otherwise the
    // I-th table and the ones after it are asked as without the store, then the search.
    // G2048_CSCHECK=1: the store's move is found and compared with the move played without the store (the same bytes as no store).
    // G2048_CSDUMP=1: one line for each answered board where the I-th table advises and does not allow the store's move.
    let chainstore: Option<(g2048::chainstore::ChainStore, usize, u64, u64)> = std::env::var("G2048_CHAINSTORE").ok().map(|v| { let (p, i) = v.rsplit_once(':').expect("G2048_CHAINSTORE=PATH:I");
        let cs = g2048::chainstore::ChainStore::load(p).unwrap(); let i: usize = i.parse().expect("G2048_CHAINSTORE: a table number"); assert!(i < umasks.len(), "G2048_CHAINSTORE: no --umask table {i}");
        let (lo, hi) = std::env::var("G2048_CSWIN").ok().map_or((32512, 32848), |w| { let (x, y) = w.split_once(':').expect("G2048_CSWIN=LO:HI"); (x.parse().unwrap(), y.parse().unwrap()) });
        let (h, bg, n) = cs.bytes(); println!("luck | G2048_CHAINSTORE {p}: {n} boards in {} scales (d {}), {h} bytes of hash and values, {bg} of bags, asked in the place of --umask {i} on tile sums {lo} to {hi}", cs.sc.len(), cs.d); (cs, i, lo, hi) });
    let cscheck = std::env::var("G2048_CSCHECK").map_or(false, |v| v == "1"); let csdump = std::env::var("G2048_CSDUMP").map_or(false, |v| v == "1");
    // 0 asked (in the window, no table before advised), 1 held, 2 answered, 3 full (every legal move's children read), 4 answered,
    // the I-th table advises and allows the move, 5 the same on full boards, 6 answered and the move played (check), 7 the same on
    // full boards, 8 value given up on full boards where the I-th table does not allow the move (1e-9 units), 9 store moves played,
    // 10 asked and not answered (passed on), 11 answered where the I-th table advises (check)
    let csc: Vec<AtomicU64> = (0..12).map(|_| AtomicU64::new(0)).collect();
'''
s = s[:a] + setup + s[b + len("    let csc: Vec<AtomicU64> = (0..11).map(|_| AtomicU64::new(0)).collect();\n"):]
a = s.index("            let umadv = if pm.is_none() && !loff { umasks.iter()")
b = s.index("            if let Some((li, adv)) = umadv {\n")
block = r'''            let mut cschk: Option<(usize, bool)> = None;
            let umadv = if pm.is_none() && !loff { match &chainstore {
                None => umasks.iter().enumerate().filter(|(li, _)| am.um >> li & 1 == 0).find_map(|(li, um)| um.advise(b, |d| t.mv(b, d).0).map(|x| (li, x))),
                Some((cs, ci, lo, hi)) => { let ci = *ci;
                    let ask = |from: usize| umasks.iter().enumerate().skip(from).filter(|(li, _)| am.um >> li & 1 == 0).find_map(|(li, um)| um.advise(b, |d| t.mv(b, d).0).map(|x| (li, x)));
                    let pre = umasks.iter().enumerate().take(ci).filter(|(li, _)| am.um >> li & 1 == 0).find_map(|(li, um)| um.advise(b, |d| t.mv(b, d).0).map(|x| (li, x)));
                    if pre.is_some() || sum < *lo || sum > *hi { pre.or_else(|| ask(ci)) } else { csc[0].fetch_add(1, Relaxed);
                        let mut ans: Option<(usize, bool, [f64; 4])> = None;
                        if cs.held(b, 0) { csc[1].fetch_add(1, Relaxed); let (q, f) = cs.moves2(b, 0, |x, d| t.mv(x, d).0); let mut bd = 4usize;
                            for d in 0..4 { if q[d] >= 0.0 && (bd == 4 || q[d] > q[bd]) { bd = d; } }
                            if bd < 4 && q[bd] > 0.0 { let full = (0..4).all(|d| f[d] >= 1.0 - 1e-9); csc[2].fetch_add(1, Relaxed); if full { csc[3].fetch_add(1, Relaxed); } ans = Some((bd, full, q)); } }
                        let rest = if cscheck || ans.is_none() { ask(ci) } else { None };
                        if let (Some((bd, full, q)), Some((li, adv))) = (ans, rest) { if li == ci { csc[11].fetch_add(1, Relaxed); let al = adv[bd];
                            if al { csc[4].fetch_add(1, Relaxed); if full { csc[5].fetch_add(1, Relaxed); } }
                            if full && !al { let qa = (0..4).filter(|&d| adv[d] && q[d] >= 0.0).map(|d| q[d]).fold(f64::MIN, f64::max); if qa > f64::MIN { csc[8].fetch_add(((q[bd] - qa).max(0.0) * 1e9) as u64, Relaxed); } }
                            if csdump && !al { println!("csdump {} {} {:016x} {} {} q {:.6} {:.6} {:.6} {:.6}", g, moves, b, (0..4).fold(0, |m, d| m | ((adv[d] as u32) << d)), bd, q[0], q[1], q[2], q[3]); } } }
                        if cscheck { cschk = ans.map(|x| (x.0, x.1)); rest }
                        else if let Some((d, _, _)) = ans { let (z, r) = t.mv(b, d); pm = Some((z, r)); fum = true; uli = ci as u8; csc[9].fetch_add(1, Relaxed); None }
                        else { csc[10].fetch_add(1, Relaxed); rest } } } } } else { None };
'''
s = s[:a] + block + s[b:]
old_cmp = "            if let (Some((d, full)), Some((z, _))) = (cschk, pm) { if t.mv(b, d).0 == z { csc[6].fetch_add(1, Relaxed); if full { csc[7].fetch_add(1, Relaxed); } } }\n"
assert s.count(old_cmp) == 1; s = s.replace(old_cmp, "")
sl = "            if srclog.is_some() { let c: u8"
assert s.count(sl) == 1
s = s.replace(sl, "            if let Some((d, full)) = cschk { if t.mv(b, d).0 == x { csc[6].fetch_add(1, Relaxed); if full { csc[7].fetch_add(1, Relaxed); } } }   // G2048_CSCHECK: the store's move against the move played\n" + sl)
old_pr = s[s.index("    if let Some((_, ix)) = &chainstore { for &i in ix {"):]
old_pr = old_pr[:old_pr.index("\n") + 1]
s = s.replace(old_pr, "")
a = s.index("    if chainstore.is_some() { let c: Vec<u64> = csc.iter().map(|x| x.load(Relaxed)).collect();\n")
e = s.index("\n", s.index("c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8] as f64 * 1e-9, c[9], c[10]); }", a)) + 1
pr = r'''    if chainstore.is_some() { let c: Vec<u64> = csc.iter().map(|x| x.load(Relaxed)).collect();
        println!("luck | G2048_CHAINSTORE{}: asked on {} boards, held {}, answered {} ({} full); where the table advises ({} answered boards) it allows the move on {} ({} of the full), value given up on full boards {:.6}; the move played on {} ({} of the full); store moves played {}, boards passed on {}",
            if cscheck { " (check: the moves of the run without the store played)" } else { "" }, c[0], c[1], c[2], c[3], c[11], c[4], c[5], c[8] as f64 * 1e-9, c[6], c[7], c[9], c[10]); }
'''
s = s[:a] + pr + s[e:]
open(L, 'w').write(s)
print("patched")
