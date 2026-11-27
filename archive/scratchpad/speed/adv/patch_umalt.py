import sys
p = "/home/amipo/workspace/Glass-of-water/g2048/src/bin/luck.rs"; s = open(p).read()
a = "    let umforced = std::env::var(\"G2048_UMFORCED\")"
assert s.count(a) == 1
decl = '''    // G2048_UMALT=I:DIR:MODE (architecture agent 2026-11-26): a second table DIR in the layout of --umask table I, asked with it.
    // MODE wide: DIR's set where it holds all of table I's set, else table I's. MODE rest: table I's set there, DIR's set everywhere
    // else (an entry of DIR where I has none, a set of DIR that leaves out a move of I's set, DIR empty where I has a set). MODE all:
    // DIR's set everywhere, as --umask DIR in place of table I. Off: the same bytes.
    let umalt: Option<(usize, g2048::blku::UMask, u8)> = std::env::var("G2048_UMALT").ok().filter(|v| !v.is_empty()).map(|v| { let p: Vec<&str> = v.splitn(3, ':').collect();
        assert!(p.len() == 3, "G2048_UMALT=I:DIR:wide|rest|all"); let i: usize = p[0].parse().expect("G2048_UMALT: I"); assert!(i < umasks.len(), "G2048_UMALT: no --umask table {i}");
        let md = match p[2] { "wide" => 0u8, "rest" => 1, "all" => 2, _ => panic!("G2048_UMALT: MODE is wide, rest or all") }; eprintln!("G2048_UMALT: table {i} with {} ({})", p[1], p[2]); (i, g2048::blku::UMask::open(p[1]), md) });
'''
s = s.replace(a, decl + a)
b = "                None => um.advise(b, |d| t.mv(b, d).0) } };"
assert s.count(b) == 1
s = s.replace(b, '''                None => { let ua = um.advise(b, |d| t.mv(b, d).0); match &umalt { Some((i, alt, md)) if *i == li => { let xa = alt.advise(b, |d| t.mv(b, d).0);
                    let wide = match (ua, xa) { (Some(l), Some(x)) => (0..4).all(|d| !l[d] || x[d]), _ => false };
                    match md { 0 => if wide { xa } else { ua }, 1 => if wide { ua } else { xa }, _ => xa } }, _ => ua } } } };''')
open(p, "w").write(s); print("patched")
