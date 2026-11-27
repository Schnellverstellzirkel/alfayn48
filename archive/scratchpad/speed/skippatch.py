import sys
p = sys.argv[1]; s = open(p).read()
def rep(a, b, n=1):
    global s
    assert s.count(a) == n, (a[:60], s.count(a)); s = s.replace(a, b)
# counters: 6 tile-sum bands x 10 fields
rep("    let umforced = std::env::var(\"G2048_UMFORCED\")",
    "    let skc: Vec<AtomicU64> = (0..60).map(|_| AtomicU64::new(0)).collect();   // G2048 skip census (architecture agent 2026-11-24, scratch only)\n    let umforced = std::env::var(\"G2048_UMFORCED\")")
rep("            let mut pm: Option<(u64, u32)> = None; let mut mflag = false;\n",
    "            let mut pm: Option<(u64, u32)> = None; let mut mflag = false;\n            let skb = 10 * [16384u64, 24576, 28672, 30720, 31744].iter().filter(|&&x| (sum as u64) >= x).count(); skc[skb].fetch_add(1, Relaxed);\n            let nlegal = (0..4).filter(|&d| t.mv(b, d).0 != b).count();\n")
# umask forced (already skipped) and umask searched
rep("let (z, r) = t.mv(b, fd); pm = Some((z, r)); fum = true; ufz = true;",
    "skc[skb + 1].fetch_add(1, Relaxed); let (z, r) = t.mv(b, fd); pm = Some((z, r)); fum = true; ufz = true;")
rep("                let una = (0..4).filter(|&d| adv[d] && t.mv(b, d).0 != b).count();\n",
    "                let una = (0..4).filter(|&d| adv[d] && t.mv(b, d).0 != b).count();\n                skc[skb + 2].fetch_add(1, Relaxed); if una == 1 { skc[skb + 3].fetch_add(1, Relaxed); } if una == nlegal { skc[skb + 4].fetch_add(1, Relaxed); }\n")
# rel3 site
rep("                if reldump && bd < 4 {",
    "                { let na = (0..4).filter(|&d| adv[d] && sc[d].is_some()).count(); skc[skb + 5].fetch_add(1, Relaxed); if na == 1 { skc[skb + 6].fetch_add(1, Relaxed); } if na == nlegal { skc[skb + 7].fetch_add(1, Relaxed); } }\n                if reldump && bd < 4 {")
# final search site
rep("            let (mut x, mut rr, mut q) = match pm { Some((z, r)) => (z, r, f32::NAN), None => {",
    "            if pm.is_none() { skc[skb + 8].fetch_add(1, Relaxed); if nlegal == 1 { skc[skb + 9].fetch_add(1, Relaxed); } }\n            let (mut x, mut rr, mut q) = match pm { Some((z, r)) => (z, r, f32::NAN), None => {")
rep("    for (i, c) in urcnt.iter().enumerate() {",
    "    for k in 0..6 { let v: Vec<u64> = (0..10).map(|j| skc[10 * k + j].load(Relaxed)).collect(); println!(\"skipcnt band {} moves {} umforced {} umsearch {} um1 {} umall {} rel3 {} rel3one {} rel3all {} search {} search1legal {}\", k, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]); }\n    for (i, c) in urcnt.iter().enumerate() {")
open(p, "w").write(s)
