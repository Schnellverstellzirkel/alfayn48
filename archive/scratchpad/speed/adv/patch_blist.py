# architecture agent 2026-11-25: G2048_BLIST=I, the board-list mode (data's uni6x residual store). With --pool BOARDS every pool board is one
# game of one move: --umask table I gives no advice (as on a board off its mask), the rest of the live pipeline chooses the move (the same
# depth rule, cprob, tables, frames, envelope table, card flight), and a line "blist GAME BOARD MOVE MASK INSET SRC TABLE" is printed: MOVE
# the direction played (0 left, 1 right, 2 up, 3 down), MASK table I's own set on BOARD (0: no advice), INSET 1 when MOVE is in it, SRC
# the --srclog code of the move (0 search, 1 a forced table move, 2 a table changed the search's move, 3 a table agreed, 4 a relabelled
# table, 5 a frame, 6 the envelope table, 7 other, 8 shd, 9 umloose) and TABLE the --umask table of codes 1 to 3. The game ends there.
import sys
p = f"{sys.argv[1]}/src/bin/luck.rs"; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""let msmiss = std::env::var("G2048_MSMISS").map_or(false, |v| v == "1");""",
    """let msmiss = std::env::var("G2048_MSMISS").map_or(false, |v| v == "1");
    let blist: Option<usize> = std::env::var("G2048_BLIST").ok().map(|v| v.parse().expect("G2048_BLIST=I (a --umask table)"));
    if let Some(bi) = blist { assert!(bi < umasks.len() && pool.is_some(), "G2048_BLIST: needs --pool and a --umask table {bi}"); }""")
rep("""let uadv = |li: usize, um: &g2048::blku::UMask| -> Option<[bool; 4]> { match""",
    """let uadv = |li: usize, um: &g2048::blku::UMask| -> Option<[bool; 4]> { if blist == Some(li) { return None; } match""")
rep("""            if trace.is_some() { tr.push(b); if tracex { tr.push(x); } }
            score += rr as u64;""",
    """            if let Some(bi) = blist { if moves == 0 {
                let m = umasks[bi].advise(b, |d| t.mv(b, d).0).map_or(0u32, |m| (0..4).fold(0, |a, d| a | ((m[d] as u32) << d)));
                let d = (0..4).find(|&d| t.mv(b, d).0 == x).unwrap_or(9); let ins = d < 4 && m >> d & 1 == 1;
                let c: u8 = if shd { 8 } else if ulz { 9 } else if pm.is_none() { 0 } else if eh { 6 } else if ffr { 5 } else if fum { if ufz { 1 } else if uch { 2 } else { 3 } } else if urh { 4 } else { 7 };
                println!("blist {} {:016x} {} {} {} {} {}", g, b, d, m, ins as u8, c, uli); }
                break; }
            if trace.is_some() { tr.push(b); if tracex { tr.push(x); } }
            score += rr as u64;""")
open(p, "w").write(s); print("patched")
