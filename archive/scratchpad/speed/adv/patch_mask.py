# architecture agent 2026-11-25 (coordinator 02:20): G2048_CSMASK=1, the chain store gives an allowed set by uni8q's own rule and the search picks
import sys
p = sys.argv[1]; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""    let cscheck = std::env::var("G2048_CSCHECK").map_or(false, |v| v == "1");""",
"""    // G2048_CSMASK=1 (coordinator 2026-11-25 02:20): the store gives an allowed set instead of a move, by the rule uni8q was built with
    // (blku::pass_v): best = the largest 2-ply value over the legal moves (0 if none is above 0); no advice unless best > vmin; the allowed
    // moves are the legal ones with a value >= best - eps (eps of the I-th table's meta.txt, in f32); no advice when that is every legal move.
    // A held board takes the store's answer in the I-th table's place (no advice: the tables after it are asked); a board it does not hold
    // asks the I-th table as without the store. Then the search picks inside the set as it does for a table.
    let csmask = std::env::var("G2048_CSMASK").map_or(false, |v| v == "1");
    // mask counters (check mode): 0 both advise, the same set; 1 both advise, another set; 2 held, uni8q advises, the store not; 3 held, the
    // store advises, uni8q not; 4 held, neither; 5 not held, uni8q advises; 6 not held, uni8q not; 7 held and the played move in the store's set
    let csm: Vec<AtomicU64> = (0..8).map(|_| AtomicU64::new(0)).collect();
    let cscheck = std::env::var("G2048_CSCHECK").map_or(false, |v| v == "1");""")
rep("""            let mut cschk: Option<(usize, bool)> = None;""", """            let mut cschk: Option<(usize, bool)> = None; let mut cschm: Option<[bool; 4]> = None;""")
rep("""                    if pre.is_some() || sum < *lo || sum > *hi { pre.or_else(|| ask(ci)) } else { csc[0].fetch_add(1, Relaxed);
                        let mut ans""", """                    if pre.is_some() || sum < *lo || sum > *hi { pre.or_else(|| ask(ci)) } else if csmask { csc[0].fetch_add(1, Relaxed);
                        let held = cs.held(b, 0); let (mut sm, mut lg): (Option<[bool; 4]>, [bool; 4]) = (None, [false; 4]);
                        if held { csc[1].fetch_add(1, Relaxed); let (q, _) = cs.moves2(b, 0, |x, d| t.mv(x, d).0); let e = umasks[ci].eps;
                            let v = [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32]; let mut best = 0f32; for d in 0..4 { if v[d] > best { best = v[d]; } }
                            let mut m = [false; 4]; for d in 0..4 { if v[d] >= 0.0 { lg[d] = true; if v[d] >= best - e { m[d] = true; } } }
                            if best > umasks[ci].t.vmin && m != lg { sm = Some(m); csc[2].fetch_add(1, Relaxed); } }
                        if cscheck { let rest = ask(ci); let ua = rest.filter(|x| x.0 == ci).map(|x| x.1);
                            let k = match (held, sm, ua) { (true, Some(m), Some(u)) => if m == u { 0 } else { 1 }, (true, None, Some(_)) => 2, (true, Some(_), None) => 3, (true, None, None) => 4, (false, _, Some(_)) => 5, (false, _, None) => 6 };
                            csm[k].fetch_add(1, Relaxed); if held { cschm = Some(sm.unwrap_or(lg)); }
                            if csdump && k <= 3 && k != 0 { println!("csmdump {} {} {:016x} k {} store {:?} uni8q {:?}", g, moves, b, k, sm, ua); } rest }
                        else if held { match sm { Some(m) => { csc[9].fetch_add(1, Relaxed); Some((ci, m)) }, None => { csc[10].fetch_add(1, Relaxed); ask(ci + 1) } } }
                        else { ask(ci) } } else { csc[0].fetch_add(1, Relaxed);
                        let mut ans""")
rep("""            if let Some((d, full)) = cschk {""", """            if let Some(m) = cschm { if (0..4).any(|d| m[d] && t.mv(b, d).0 == x) { csm[7].fetch_add(1, Relaxed); } }
            if let Some((d, full)) = cschk {""")
rep("""    if chainstore.is_some() { let c: Vec<u64> = csc.iter().map(|x| x.load(Relaxed)).collect();""",
"""    if chainstore.is_some() && csmask { let c: Vec<u64> = csc.iter().map(|x| x.load(Relaxed)).collect(); let m: Vec<u64> = csm.iter().map(|x| x.load(Relaxed)).collect();
        println!("luck | G2048_CHAINSTORE mask{}: asked on {} boards, held {}, the store advises on {}; store sets used {}, held without advice {}", if cscheck { " (check)" } else { "" }, c[0], c[1], c[2], c[9], c[10]);
        if cscheck { println!("luck | G2048_CSMASK check: both advise, the same set {}, another set {}; held: uni8q advises and the store not {}, the store advises and uni8q not {}, neither {}; not held: uni8q advises {}, not {}; held boards where the played move is in the store's set {}", m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7]); } }
    else if chainstore.is_some() { let c: Vec<u64> = csc.iter().map(|x| x.load(Relaxed)).collect();""")
open(p, "w").write(s); print("patched")
