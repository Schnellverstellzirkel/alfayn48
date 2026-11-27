# architecture agent 2026-11-25 (coordinator via data): G2048_MSTORE=PATH:I, a mask store (chainstore --code m4) in place of the I-th --umask table
import sys
root = sys.argv[1]
def sub(p, pairs):
    s = open(p).read()
    for a, b, n in pairs:
        assert s.count(a) == n, (p, a[:70], s.count(a)); s = s.replace(a, b)
    open(p, "w").write(s)
sub(f"{root}/src/chainstore.rs", [("b @ (14 | 16) => b", "b @ (4 | 14 | 16) => b", 1)])
sub(f"{root}/src/bin/chainstore.rs", [('"u16" => 16,', '"u16" => 16, "m4" => 4,', 1)])
L = f"{root}/src/bin/luck.rs"
sub(L, [("um.advise(b, |d| t.mv(b, d).0)", "uadv(li, um)", 3)])
sub(L, [("""    let cscheck = std::env::var("G2048_CSCHECK").map_or(false, |v| v == "1");""",
"""    // G2048_MSTORE=PATH:I (coordinator 2026-11-25, data's design): a mask store (chainstore build --code m4: a 4-bit mask stored as the value
    // mask/15, 28-bit fingerprint, one scale) in place of the I-th --umask table's advice. k = the least fsym(b, s) over s in 0..8; held: bit d2
    // allows move d2 on k, matched to b's moves by afterstate as UMask::advise does; not held: no advice. G2048_MSCHECK=1: the table's own advice
    // is played and compared with the store's; G2048_MSDUMP=1 (with the check): a line "msdump K MASK" for each board where the table advises
    // (the canonical board and the table's mask on it, in its own move frame), to build a test store.
    let mstore: Option<(g2048::chainstore::ChainStore, usize)> = std::env::var("G2048_MSTORE").ok().map(|v| { let (p, i) = v.rsplit_once(':').expect("G2048_MSTORE=PATH:I");
        let ms = g2048::chainstore::ChainStore::load(p).unwrap(); let i: usize = i.parse().expect("G2048_MSTORE: a table number"); assert!(i < umasks.len(), "G2048_MSTORE: no --umask table {i}");
        assert!(ms.code == 4, "G2048_MSTORE: {p} is not a mask store (--code m4)"); let (h, _, n) = ms.bytes(); println!("luck | G2048_MSTORE {p}: {n} boards, {h} bytes, in the place of --umask {i}"); (ms, i) });
    let mscheck = std::env::var("G2048_MSCHECK").map_or(false, |v| v == "1"); let msdump = std::env::var("G2048_MSDUMP").map_or(false, |v| v == "1");
    // mask store counters (check): 0 both advise, the same set; 1 both advise, another set; 2 the store advises, the table not; 3 the table advises,
    // the board not held; 4 the table advises, the board held without a set; 5 neither advises
    let msc: Vec<AtomicU64> = (0..6).map(|_| AtomicU64::new(0)).collect();
    let cscheck = std::env::var("G2048_CSCHECK").map_or(false, |v| v == "1");""", 1),
("""            let mut cschk: Option<(usize, bool)> = None;""",
"""            let msadv = |b: u64| -> (bool, Option<[bool; 4]>) { let ms = &mstore.as_ref().unwrap().0; let (mut k, mut s0) = (b, 0usize);
                for s in 1..8 { let x = g2048::blkt::fsym(b, s); if x < k { k = x; s0 = s; } }
                let Some(r) = ms.sc[0].get(k) else { return (false, None) }; let m = (r * 15.0).round() as u32; let (mut out, mut any) = ([false; 4], false);
                for d2 in 0..4 { if m >> d2 & 1 == 0 { continue; } let ta = t.mv(k, d2).0; if ta == k { continue; }
                    for d in 0..4 { let y = t.mv(b, d).0; if y != b && g2048::blkt::fsym(y, s0) == ta { out[d] = true; any = true; } } }
                (true, if any { Some(out) } else { None }) };
            let uadv = |li: usize, um: &g2048::blku::UMask| -> Option<[bool; 4]> { match &mstore { Some((_, mi)) if li == *mi => { let (held, sa) = msadv(b);
                    if !mscheck { return sa; } let ua = um.advise(b, |d| t.mv(b, d).0);
                    let k = match (sa, ua) { (Some(x), Some(y)) => if x == y { 0 } else { 1 }, (Some(_), None) => 2, (None, Some(_)) => if held { 4 } else { 3 }, (None, None) => 5 }; msc[k].fetch_add(1, Relaxed);
                    if msdump && ua.is_some() { let mut kk = b; for s in 1..8 { let x = g2048::blkt::fsym(b, s); if x < kk { kk = x; } }
                        let km = um.advise(kk, |d| t.mv(kk, d).0).map_or(0u32, |m| (0..4).fold(0, |a, d| a | ((m[d] as u32) << d))); if km != 0 { println!("msdump {:016x} {}", kk, km); } }
                    ua }
                _ => um.advise(b, |d| t.mv(b, d).0) } };
            let mut cschk: Option<(usize, bool)> = None;""", 1),
("""    if chainstore.is_some() && csmask {""",
"""    if mstore.is_some() { let m: Vec<u64> = msc.iter().map(|x| x.load(Relaxed)).collect();
        println!("luck | G2048_MSTORE{}: both advise, the same set {}, another set {}; the store advises and the table not {}; the table advises and the board is not held {}, held without a set {}; neither {}",
            if mscheck { " (check: the table's advice played)" } else { "" }, m[0], m[1], m[2], m[3], m[4], m[5]); }
    if chainstore.is_some() && csmask {""", 1)])
print("patched")
