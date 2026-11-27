import os
def patch(path, pairs):
    s = open(path).read()
    for old, new in pairs:
        assert s.count(old) == 1, (path, s.count(old), old[:70])
        s = s.replace(old, new)
    open(path + ".new", "w").write(s); os.replace(path + ".new", path)

# ---- kernel
patch("kernels/td.cu", [
("""#if STAGES == 3
#if defined(SUMSPLIT)
    // split of the late stage by the tile sum (MATH.md Measurement 103): a board whose largest tile is the 2^STAGE_EXP and
    // whose tile sum is SUMSPLIT or more uses the third table. A move keeps the tile sum, so the afterstates of one
    // board read the same table and a level difference between the tables changes no 1-ply decision (Lemma 104).
    return mx >= STAGE_EXP ? ((mx == STAGE_EXP && ts >= SUMSPLIT) ? 2 : 1) : 0;
#elif defined(TIGHT)
    // split of the late stage by empty cells (MATH.md Measurement 63): a board with a 16384 and at most TIGHT empty
    // cells uses the third table. The number of empty cells is a fact about the whole board that no 6-cell pattern sees.
    return mx >= STAGE_EXP ? (ne <= TIGHT ? 2 : 1) : 0;
#else
""",
"""#if STAGES >= 3
#if defined(SUMSPLIT) || defined(TIGHT)
    // Late tables. Table 1 is the open late table. It also takes every board with a tile above the 2^STAGE_EXP.
    // SUMSPLIT=S1[,S2,...] (rising): split by the tile sum (MATH.md Measurement 103). A board whose largest tile is the
    // 2^STAGE_EXP and whose tile sum is S1 or more uses table 1 + k, where k is the number of S_i at or below the sum.
    // A move keeps the tile sum, so the afterstates of one board read the same table and a level difference between
    // the tables changes no 1-ply decision (Lemma 104).
    // TIGHT=K: split by empty cells (MATH.md Measurement 63). A board outside those bands with at most K empty cells
    // uses the last table. The number of empty cells is a fact about the whole board that no 6-cell pattern sees.
    // STAGES must be 2 + the number of S_i + 1 if TIGHT is set (checked by the host programs).
    if (mx < STAGE_EXP) return 0;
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
#else
"""),
("""// the late part of the game for the modes that act there: with TIGHT or SUMSPLIT it is both late tables""",
 """// the late part of the game for the modes that act there: with TIGHT or SUMSPLIT it is every late table"""),
("""    if (st == STAGES - 1 && st > 0) d *= alpha2_mult;   // G2048_ALPHA2 sets the rate of the last stage""",
 """    if (st > 0 && ((A2MASK >> st) & 1)) d *= alpha2_mult;   // G2048_ALPHA2 sets the rate of the tables of A2MASK (default: the last)"""),
("""__device__ __forceinline__ void update(WT *W0, u64 b, float d, float alpha2_mult) {""",
 """#ifndef A2MASK
#define A2MASK (1 << (STAGES - 1))
#endif
__device__ __forceinline__ void update(WT *W0, u64 b, float d, float alpha2_mult) {"""),
("""    // gpu_eval loaded only the two late tables of a 3-stage file: every board of the run holds a 2^STAGE_EXP or more""",
 """    // gpu_eval loaded only the late tables of a multi-stage file: every board of the run holds a 2^STAGE_EXP or more"""),
])

# ---- CPU network
patch("src/net.rs", [
("""/// `sumsplit` and `tight` choose the rule of the third table of a 3-stage file, as -DSUMSPLIT and -DTIGHT do in td.cu.
/// They are read from G2048_SUMSPLIT and G2048_TIGHT when the network is loaded (0 and -1 = off: the published rule).
pub struct Net { pub w: Vec<f32>, pub pats: Vec<Vec<u32>>, pub stages: usize, pub sh: usize, pub downgrade: bool, pub sumsplit: u64, pub tight: i32 }""",
"""/// `sumsplits` and `tight` choose the rule of the late tables of a file with 3 or more stages, as -DSUMSPLIT and -DTIGHT
/// do in td.cu. They are read from G2048_SUMSPLIT (one tile sum or a rising list "S1,S2,...") and G2048_TIGHT when the
/// network is loaded (empty and -1 = off: the published rule).
pub struct Net { pub w: Vec<f32>, pub pats: Vec<Vec<u32>>, pub stages: usize, pub sh: usize, pub downgrade: bool, pub sumsplits: Vec<u64>, pub tight: i32 }"""),
("""        let sumsplit = std::env::var("G2048_SUMSPLIT").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        let tight = std::env::var("G2048_TIGHT").ok().and_then(|s| s.parse().ok()).unwrap_or(-1);
        Net { w, pats, stages, sh, downgrade: false, sumsplit, tight }""",
"""        let sumsplits: Vec<u64> = std::env::var("G2048_SUMSPLIT").ok().map(|s| s.split(',').map(|x| x.parse().expect("G2048_SUMSPLIT")).collect()).unwrap_or_default();
        let tight: i32 = std::env::var("G2048_TIGHT").ok().and_then(|s| s.parse().ok()).unwrap_or(-1);
        assert!(sumsplits.windows(2).all(|p| p[0] < p[1]), "G2048_SUMSPLIT must rise");
        if stages >= 3 && (!sumsplits.is_empty() || tight >= 0) {
            assert_eq!(stages, 2 + sumsplits.len() + (tight >= 0) as usize, "the file must hold 2 tables, one per tile sum of G2048_SUMSPLIT and one for G2048_TIGHT");
        }
        Net { w, pats, stages, sh, downgrade: false, sumsplits, tight }"""),
("""            // the same three rules as stage_of() in td.cu: tile sum (Lemma 104), empty cells, or the published 16384 + 8192
            let third = self.stages == 3 && if self.sumsplit > 0 { mx == 14 && (0..16).map(|i| (b >> (4 * i)) & 0xF).filter(|&e| e > 0).map(|e| 1u64 << e).sum::<u64>() >= self.sumsplit }
                else if self.tight >= 0 { (0..16).filter(|&i| (b >> (4 * i)) & 0xF == 0).count() as i32 <= self.tight }
                else { (0..16).any(|i| (b >> (4 * i)) & 0xF == 13) };
            let st = if third { 2 } else { 1 };""",
"""            // the same rules as stage_of() in td.cu: tile-sum bands (Lemma 104) and empty cells, or the published 16384 + 8192
            let st = if self.stages < 3 { 1 }
                else if self.sumsplits.is_empty() && self.tight < 0 { if (0..16).any(|i| (b >> (4 * i)) & 0xF == 13) { 2 } else { 1 } }
                else {
                    let k = if mx == 14 && !self.sumsplits.is_empty() {
                        let ts: u64 = (0..16).map(|i| (b >> (4 * i)) & 0xF).filter(|&e| e > 0).map(|e| 1u64 << e).sum();
                        self.sumsplits.iter().filter(|&&s| ts >= s).count() } else { 0 };
                    if k > 0 { 1 + k }
                    else if self.tight >= 0 && (0..16).filter(|&i| (b >> (4 * i)) & 0xF == 0).count() as i32 <= self.tight { self.stages - 1 }
                    else { 1 }
                };"""),
])
patch("src/bin/eval.rs", [("sumsplit: net.sumsplit, tight: net.tight", "sumsplits: net.sumsplits.clone(), tight: net.tight")])

# ---- option parsing in the GPU programs
LIST = """.map(|k| format!("-DSUMSPLIT={}", k.split(',').map(|x| x.parse::<u32>().unwrap().to_string()).collect::<Vec<_>>().join(",")))"""
OLD = """.map(|k| format!("-DSUMSPLIT={}", k.parse::<u32>().unwrap()))"""
patch("src/bin/train_gpu.rs", [
(OLD, LIST),
("""    let poolsum = std::env::var("G2048_POOLSUM").ok().map(|k| format!("-DPOOLSUM={}", k.parse::<u32>().unwrap()));
    if let Some(t) = &poolsum { opts.push(t); }""",
"""    let poolsum = std::env::var("G2048_POOLSUM").ok().map(|k| format!("-DPOOLSUM={}", k.parse::<u32>().unwrap()));
    if let Some(t) = &poolsum { opts.push(t); }
    // The file must hold 2 tables, one per tile sum of G2048_SUMSPLIT (a rising list is allowed) and one for G2048_TIGHT.
    if stages >= 3 && (tight.is_some() || sumsplit.is_some()) {
        let n = std::env::var("G2048_SUMSPLIT").map_or(0, |s| s.split(',').count());
        assert_eq!(stages, 2 + n + tight.is_some() as usize, "G2048_STAGES does not match G2048_SUMSPLIT and G2048_TIGHT");
    }
    // G2048_A2MASK=m: the tables whose bit is set in m learn at the rate G2048_ALPHA2 (default: the last table only)
    let a2mask = std::env::var("G2048_A2MASK").ok().map(|k| format!("-DA2MASK={}", k.parse::<u32>().unwrap()));
    if let Some(t) = &a2mask { opts.push(t); }"""),
])
patch("src/bin/gpu_eval.rs", [
(OLD, LIST),
("""    let lateonly = stages == 3 && pool_out.is_none()""",
 """    if stages >= 3 && (tight.is_some() || sumsplit.is_some()) {
        let n = std::env::var("G2048_SUMSPLIT").map_or(0, |s| s.split(',').count());
        assert_eq!(stages, 2 + n + tight.is_some() as usize, "the number of stages does not match G2048_SUMSPLIT and G2048_TIGHT");
    }
    let lateonly = stages >= 3 && pool_out.is_none()"""),
("""    if lateonly { w.drain(..wlen / 3); }""", """    if lateonly { w.drain(..wlen / stages); }"""),
])
patch("src/bin/rollplay.rs", [(OLD, LIST)])
print("patched")
