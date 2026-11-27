# networks agent 2026-11-25 23:00: --tiebreak MODE:M:LO:HI[:N:E] in src/bin/luck.rs (root tie-break toward the safest afterstate), also an arm option
import sys
p = '/home/amipo/workspace/Glass-of-water/g2048/src/bin/luck.rs'; s = open(p).read()
def rep(old, new, cnt=1):
    global s; n = s.count(old); assert n == cnt, (old[:80], n); s = s.replace(old, new)
# 1. helper functions before shield_surv
rep("fn shield_surv(t: &Tables,", '''// CUT / OFF (Lean agent 2026-11-23, THEORY 9.86, pred/cutref.rs, copied for --tiebreak): OFF = no image has the largest tile in
// cell 0; CUT = in the snake frame of the largest key, the chain of 64 and up ends at E, E/2 is on the board but not in the next slot
fn tb_transpose(x: u64) -> u64 { let a1 = x & 0xF0F00F0FF0F00F0F; let a2 = x & 0x0000F0F00000F0F0; let a3 = x & 0x0F0F00000F0F0000;
    let a = a1 | (a2 << 12) | (a3 >> 12); let b1 = a & 0xFF00FF0000FF00FF; let b2 = a & 0x00FF00FF00000000; let b3 = a & 0x00000000FF00FF00; b1 | (b2 >> 24) | (b3 << 24) }
fn tb_fliph(b: u64) -> u64 { ((b & 0x000F000F000F000F) << 12) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0xF000F000F000F000) >> 12) }
fn tb_flipv(b: u64) -> u64 { (b << 48) | ((b << 16) & 0x0000FFFF00000000) | ((b >> 16) & 0x00000000FFFF0000) | (b >> 48) }
fn cutoff_flag(b: u64) -> bool {
    const SNAKE: [usize; 16] = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12];
    let cell = |o: u64, i: usize| ((o >> (4 * i)) & 15) as u8; let mx = (0..16).map(|i| cell(b, i)).max().unwrap();
    let (t, v) = (tb_transpose(b), tb_flipv(b)); let tv = tb_flipv(t);
    let mut best: Option<[u8; 17]> = None;
    for o in [b, tb_fliph(b), v, tb_fliph(v), t, tb_fliph(t), tv, tb_fliph(tv)] { if cell(o, 0) != mx { continue; }
        let mut sn = [0u8; 16]; for k in 0..16 { sn[k] = cell(o, SNAKE[k]); }
        let mut lt = 1; while lt < 16 && sn[lt] >= 6 && sn[lt] < sn[lt - 1] { lt += 1; }
        let mut la = 1; while la < 16 && sn[la] > 0 && sn[la] < sn[la - 1] { la += 1; }
        let mut k = [0u8; 17]; k[0] = lt as u8; k[1] = la as u8; k[2..17].copy_from_slice(&sn[1..16]);
        if best.map_or(true, |bb| k > bb) { best = Some(k); } }
    let Some(k) = best else { return true };   // OFF
    let l = k[0] as usize; if l >= 16 { return false; }
    let end = if l == 1 { mx } else { k[l] }; let slot = k[l + 1]; let need = end - 1;
    (0..16).any(|i| cell(b, i) == need) && slot != need }
fn parse_tiebreak(x: &str) -> (u8, f32, u64, u64, u32, u32) { let p: Vec<&str> = x.split(':').collect();
    let m = match p[0] { "cut" => 0u8, "surv" => 1u8, _ => panic!("--tiebreak MODE: cut or surv") };
    assert!(p.len() == if m == 0 { 4 } else { 6 }, "--tiebreak cut:M:LO:HI or surv:M:LO:HI:N:E");
    (m, p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap(), if m == 1 { p[4].parse().unwrap() } else { 0 }, if m == 1 { p[5].parse().unwrap() } else { 0 }) }
fn shield_surv(t: &Tables,''')
# 2. option parse after the shield counters
rep("    let (shn, shc) = (AtomicU64::new(0), AtomicU64::new(0));\n", '''    let (shn, shc) = (AtomicU64::new(0), AtomicU64::new(0));
    // --tiebreak MODE:M:LO:HI[:N:E] (networks agent 2026-11-25, coordinator's order after net_221041: under about 700 points of 3-ply margin
    // the forced runner-up ties in wins): on a board where the search decided (no table, frame or other layer) with a tile sum in [LO, HI),
    // the legal moves whose search score is within M points of the best are candidates and the safest candidate is played (ties: the higher
    // score). MODE cut: safe = the afterstate is neither OFF nor CUT (Lean 9.86); the scores are asked only when the chosen afterstate is
    // flagged. MODE surv: safety = the exact chance to be alive after N new tiles (src/survive.rs), asked only when the chosen afterstate has
    // at most E empty cells and is below 1. srclog code 10. Also an arm option (--armopt NAME:tiebreak=...).
    let tiebreak: Option<(u8, f32, u64, u64, u32, u32)> = opt("--tiebreak").map(|x| parse_tiebreak(&x));
    let (tbrn, tbrc) = (AtomicU64::new(0), AtomicU64::new(0));
''')
# 3. ArmVals field, init, match, message
rep("aftershock: Option<(u64, u64, u64, u32)>, asprob: Option<f32> }", "aftershock: Option<(u64, u64, u64, u32)>, asprob: Option<f32>, tiebreak: Option<(u8, f32, u64, u64, u32, u32)> }")
rep("umloose, shield, tend, aftershock, asprob };", "umloose, shield, tend, aftershock, asprob, tiebreak };")
rep('''                _ => panic!("--armopt {nm}: {f} is not an arm option (allowed: cprob plyempty plysum cfull cdanger cdgate umloose shield tend aftershock)") }''',
'''                "tiebreak" => v.tiebreak = if off { None } else { Some(parse_tiebreak(x)) },
                _ => panic!("--armopt {nm}: {f} is not an arm option (allowed: cprob plyempty plysum cfull cdanger cdgate umloose shield tend aftershock tiebreak)") }''')
rep("let plyempty = &av.plyempty;\n", "let plyempty = &av.plyempty; let tiebreak = av.tiebreak;\n")
# 4. the tie-break after the shield
rep("            if let Some(m) = cschm { if (0..4).any(|d| m[d] && t.mv(b, d).0 == x) { csm[7].fetch_add(1, Relaxed); } }\n", '''            let mut tbd = false;
            if let Some((tm, tmg, tlo, thi, tn, te)) = tiebreak { if pm.is_none() && !shd && sum >= tlo && sum < thi {
                let sx: Option<f32> = if tm == 0 { if cutoff_flag(x) { Some(0.0) } else { None } }
                    else if count_empty(x) <= te { let v = g2048::survive::survival(&t, x, tn); if v < 1.0 { Some(v) } else { None } } else { None };
                if let Some(sx) = sx { tbrn.fetch_add(1, Relaxed); let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max);
                    let (mut bz, mut br, mut bs, mut bq) = (0u64, 0u32, sx, f32::MIN);
                    for d in 0..4 { let Some(qd) = sc[d] else { continue }; if qb - qd >= tmg { continue; } let (z, r) = t.mv(b, d); if z == b || z == x { continue; }
                        let sz = if tm == 0 { if cutoff_flag(z) { 0.0 } else { 1.0 } } else { g2048::survive::survival(&t, z, tn) };
                        if sz > bs + 1e-6 || (bz != 0 && (sz - bs).abs() <= 1e-6 && qd > bq) { bz = z; br = r; bs = sz; bq = qd; } }
                    if bz != 0 { x = bz; rr = br; q = f32::NAN; tbd = true; tbrc.fetch_add(1, Relaxed); } } } }
            if let Some(m) = cschm { if (0..4).any(|d| m[d] && t.mv(b, d).0 == x) { csm[7].fetch_add(1, Relaxed); } }
''')
i0 = s.index("tbrc.fetch_add(1, Relaxed); } } } }"); pat = "let c: u8 = if shd { 8 } else if ulz {"; i1 = s.index(pat, i0)
assert s.index("if srclog.is_some()", i0) < i1 + 5 and i1 - i0 < 1500, "srclog line not right after the tie-break"
s = s[:i1] + "let c: u8 = if shd { 8 } else if tbd { 10 } else if ulz {" + s[i1 + len(pat):]
# 5. summary after the shield summary
rep('''shc.load(Relaxed) as f64 / games as f64); }\n''', '''shc.load(Relaxed) as f64 / games as f64); }
    if avals.iter().any(|v| v.tiebreak.is_some()) { println!("luck | --tiebreak (all arms together): {:.2} boards per game with a flagged chosen move, {:.3} moves per game changed", tbrn.load(Relaxed) as f64 / games as f64, tbrc.load(Relaxed) as f64 / games as f64); }
''')
open(p, 'w').write(s); print("patched")
