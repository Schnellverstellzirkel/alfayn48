import os
def patch(path, reps):
    s = open(path).read()
    for old, new, cnt in reps:
        assert s.count(old) == cnt, (path, old[:80], s.count(old))
        s = s.replace(old, new)
    open(path + '.new', 'w').write(s); os.replace(path + '.new', path)
# ---- kernel
patch('kernels/td.cu', [
("""    if (mx < STAGE_EXP) return 0;
    if (mx > STAGE_EXP) return 1;
#if defined(SUMSPLIT)
    if (mx == STAGE_EXP) {
        const u32 spl[] = {SUMSPLIT}; int k = 0;
        for (int i = 0; i < (int)(sizeof(spl) / sizeof(u32)); i++) k += (ts >= spl[i]);
        if (k) return 1 + k;
    }
#endif
#if defined(TIGHT)
    if (ne <= TIGHT) return STAGES - 1;
#endif
    return 1;
""", """    if (mx < STAGE_EXP) return 0;
    if (mx > STAGE_EXP) return 1;
#if defined(TMAP)
    // TMAP=o_0,...,o_n,t_0,...,t_n (n = number of S_i): any layout of the late tables. The band k of a board is the
    // number of S_i at or below its tile sum. An open board of band k uses table o_k, a tight board (at most TIGHT
    // empty cells) table t_k. The rule above is TMAP=1,2,...,n+1,STAGES-1,2,...,n+1.
    {
        int k = 0;
#if defined(SUMSPLIT)
        const u32 spl[] = {SUMSPLIT};
        for (int i = 0; i < (int)(sizeof(spl) / sizeof(u32)); i++) k += (ts >= spl[i]);
#endif
        const unsigned char tm[] = {TMAP};
#if defined(TIGHT)
        if (ne <= TIGHT) return tm[sizeof(tm) / 2 + k];
#endif
        return tm[k];
    }
#else
#if defined(SUMSPLIT)
    if (mx == STAGE_EXP) {
        const u32 spl[] = {SUMSPLIT}; int k = 0;
        for (int i = 0; i < (int)(sizeof(spl) / sizeof(u32)); i++) k += (ts >= spl[i]);
        if (k) return 1 + k;
    }
#endif
#if defined(TIGHT)
    if (ne <= TIGHT) return STAGES - 1;
#endif
    return 1;
#endif
""", 1)])
# ---- net.rs
patch('src/net.rs', [
("pub sumsplits: Vec<u64>, pub tight: i32 }", "pub sumsplits: Vec<u64>, pub tight: i32, pub tmap: Vec<usize> }", 1),
("""        if stages >= 3 && (!sumsplits.is_empty() || tight >= 0) {
            assert_eq!(stages, 2 + sumsplits.len() + (tight >= 0) as usize, "the file must hold 2 tables, one per tile sum of G2048_SUMSPLIT and one for G2048_TIGHT");
        }
        Net { w, pats, stages, sh, downgrade: false, sumsplits, tight }""", """        // G2048_TMAP=o_0,...,o_n,t_0,...,t_n (n = number of sums): any layout of the late tables. An open board of band k
        // (k = number of sums at or below its tile sum) uses table o_k, a tight board table t_k (td.cu `TMAP`).
        let tmap: Vec<usize> = std::env::var("G2048_TMAP").ok().map(|s| s.split(',').map(|x| x.parse().expect("G2048_TMAP")).collect()).unwrap_or_default();
        if !tmap.is_empty() {
            assert_eq!(tmap.len(), 2 * (sumsplits.len() + 1), "G2048_TMAP needs two entries per band");
            assert!(tmap.iter().all(|&t| t >= 1 && t < stages) && tmap.iter().max() == Some(&(stages - 1)), "G2048_TMAP does not match the tables of the file");
        } else if stages >= 3 && (!sumsplits.is_empty() || tight >= 0) {
            assert_eq!(stages, 2 + sumsplits.len() + (tight >= 0) as usize, "the file must hold 2 tables, one per tile sum of G2048_SUMSPLIT and one for G2048_TIGHT");
        }
        Net { w, pats, stages, sh, downgrade: false, sumsplits, tight, tmap }""", 1),
("""                else if self.sumsplits.is_empty() && self.tight < 0 { if (0..16).any(|i| (b >> (4 * i)) & 0xF == 13) { 2 } else { 1 } }""",
 """                else if self.sumsplits.is_empty() && self.tight < 0 && self.tmap.is_empty() { if (0..16).any(|i| (b >> (4 * i)) & 0xF == 13) { 2 } else { 1 } }""", 1),
("""                    if mx > 14 { 1 }
                    else if k > 0 { 1 + k }""", """                    if mx > 14 { 1 }
                    else if !self.tmap.is_empty() {
                        let tb = self.tight >= 0 && (0..16).filter(|&i| (b >> (4 * i)) & 0xF == 0).count() as i32 <= self.tight;
                        self.tmap[if tb { self.tmap.len() / 2 + k } else { k }]
                    }
                    else if k > 0 { 1 + k }""", 1)])
patch('src/bin/eval.rs', [("sumsplits: net.sumsplits.clone(), tight: net.tight }", "sumsplits: net.sumsplits.clone(), tight: net.tight, tmap: net.tmap.clone() }", 1)])
# ---- splitcheck
patch('src/bin/splitcheck.rs', [
("""    let ns = if spl.is_empty() && tight < 0 { 3 } else { 2 + spl.len() + (tight >= 0) as usize };
    std::env::remove_var("G2048_SUMSPLIT"); std::env::remove_var("G2048_TIGHT");""",
 """    let tmap: Vec<usize> = std::env::var("G2048_TMAP").ok().map(|s| s.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or_default();
    let ns = if !tmap.is_empty() { tmap.iter().max().unwrap() + 1 } else if spl.is_empty() && tight < 0 { 3 } else { 2 + spl.len() + (tight >= 0) as usize };
    std::env::remove_var("G2048_SUMSPLIT"); std::env::remove_var("G2048_TIGHT"); std::env::remove_var("G2048_TMAP");""", 1),
("    nn.sumsplits = spl.clone(); nn.tight = tight;", "    nn.sumsplits = spl.clone(); nn.tight = tight; nn.tmap = tmap.clone();", 1),
("""            let want = if mx < 14 { 0 } else if spl.is_empty() && tight < 0 { if es.contains(&13) { 2 } else { 1 } }
                else if mx > 14 { 1 } else if band > 0""", """            let want = if mx < 14 { 0 } else if spl.is_empty() && tight < 0 && tmap.is_empty() { if es.contains(&13) { 2 } else { 1 } }
                else if mx > 14 { 1 } else if !tmap.is_empty() { let half = tmap.len() / 2; if tight >= 0 && ne <= tight { tmap[half..][band] } else { tmap[..half][band] } } else if band > 0""", 1),
("""    println!("splitcheck sumsplit {spl:?} tight {tight} |""", """    println!("splitcheck sumsplit {spl:?} tight {tight} tmap {tmap:?} |""", 1)])
# ---- GPU hosts
tm = """    // G2048_TMAP=o_0,...,o_n,t_0,...,t_n: any layout of the late tables (kernels/td.cu `TMAP`)
    let tmapv: Vec<usize> = std::env::var("G2048_TMAP").ok().map(|s| s.split(',').map(|x| x.parse().expect("G2048_TMAP")).collect()).unwrap_or_default();
    let tmapdef = format!("-DTMAP={}", tmapv.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
    if !tmapv.is_empty() {
        let n = std::env::var("G2048_SUMSPLIT").map_or(0, |s| s.split(',').count());
        assert_eq!(tmapv.len(), 2 * (n + 1), "G2048_TMAP needs two entries per band");
        assert!(tmapv.iter().all(|&t| t >= 1 && t < stages) && tmapv.iter().max() == Some(&(stages - 1)), "G2048_TMAP does not match the number of stages");
        opts.push(&tmapdef);
    }
"""
patch('src/bin/gpu_eval.rs', [
("""    if stages >= 3 && (tight.is_some() || sumsplit.is_some()) {
        let n = std::env::var("G2048_SUMSPLIT").map_or(0, |s| s.split(',').count());
        assert_eq!(stages, 2 + n + tight.is_some() as usize, "the number of stages does not match G2048_SUMSPLIT and G2048_TIGHT");""",
 tm + """    if tmapv.is_empty() && stages >= 3 && (tight.is_some() || sumsplit.is_some()) {
        let n = std::env::var("G2048_SUMSPLIT").map_or(0, |s| s.split(',').count());
        assert_eq!(stages, 2 + n + tight.is_some() as usize, "the number of stages does not match G2048_SUMSPLIT and G2048_TIGHT");""", 1)])
patch('src/bin/train_gpu.rs', [
("""    if stages >= 3 && (tight.is_some() || sumsplit.is_some()) {
        let n = std::env::var("G2048_SUMSPLIT").map_or(0, |s| s.split(',').count());
        assert_eq!(stages, 2 + n + tight.is_some() as usize, "G2048_STAGES does not match G2048_SUMSPLIT and G2048_TIGHT");""",
 tm + """    if tmapv.is_empty() && stages >= 3 && (tight.is_some() || sumsplit.is_some()) {
        let n = std::env::var("G2048_SUMSPLIT").map_or(0, |s| s.split(',').count());
        assert_eq!(stages, 2 + n + tight.is_some() as usize, "G2048_STAGES does not match G2048_SUMSPLIT and G2048_TIGHT");""", 1)])
print('patched')
