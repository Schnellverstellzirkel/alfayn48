# architecture agent 2026-11-25: G2048_MSTORE=PATH:I[,PATH:J...], several mask stores, each in the place of its own --umask table
import sys
p = f"{sys.argv[1]}/src/bin/luck.rs"; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""    let mstore: Option<(g2048::chainstore::ChainStore, usize)> = std::env::var("G2048_MSTORE").ok().map(|v| { let (p, i) = v.rsplit_once(':').expect("G2048_MSTORE=PATH:I");""",
    """    // several stores: G2048_MSTORE=PATH:I,PATH:J (each in the place of its own table; uni8q at 1 and uni6x at 3 in the live conf)
    let mstore: Vec<(g2048::chainstore::ChainStore, usize)> = std::env::var("G2048_MSTORE").ok().map_or(Vec::new(), |vs| vs.split(',').map(|v| { let (p, i) = v.rsplit_once(':').expect("G2048_MSTORE=PATH:I");""")
rep("""println!("luck | G2048_MSTORE {p}: {n} boards, {h} bytes, in the place of --umask {i}"); (ms, i) });""",
    """println!("luck | G2048_MSTORE {p}: {n} boards, {h} bytes, in the place of --umask {i}"); (ms, i) }).collect());
    assert!((0..mstore.len()).all(|a| (0..a).all(|c| mstore[a].1 != mstore[c].1)), "G2048_MSTORE: two stores for one table");""")
rep("""    let msc: Vec<AtomicU64> = (0..6).map(|_| AtomicU64::new(0)).collect();""",
    """    let msc: Vec<Vec<AtomicU64>> = (0..mstore.len()).map(|_| (0..6).map(|_| AtomicU64::new(0)).collect()).collect();""")
rep("""let msadv = |b: u64| -> (bool, Option<[bool; 4]>) { let ms = &mstore.as_ref().unwrap().0; let (mut k, mut s0) = (b, 0usize);""",
    """let msadv = |ms: &g2048::chainstore::ChainStore, b: u64| -> (bool, Option<[bool; 4]>) { let (mut k, mut s0) = (b, 0usize);""")
rep("""match &mstore { Some((_, mi)) if li == *mi => { let (held, sa) = msadv(b);""",
    """match mstore.iter().position(|x| x.1 == li) { Some(j) => { let (held, sa) = msadv(&mstore[j].0, b);""")
rep("""(None, None) => 5 }; msc[k].fetch_add(1, Relaxed);""", """(None, None) => 5 }; msc[j][k].fetch_add(1, Relaxed);""")
rep("""                _ => um.advise(b, |d| t.mv(b, d).0) } };""", """                None => um.advise(b, |d| t.mv(b, d).0) } };""")
rep("""    if mstore.is_some() { let m: Vec<u64> = msc.iter().map(|x| x.load(Relaxed)).collect();
        println!("luck | G2048_MSTORE{}: both""", """    for (j, (_, mi)) in mstore.iter().enumerate() { let m: Vec<u64> = msc[j].iter().map(|x| x.load(Relaxed)).collect();
        println!("luck | G2048_MSTORE table {mi}{}: both""")
open(p, "w").write(s); print("patched")
