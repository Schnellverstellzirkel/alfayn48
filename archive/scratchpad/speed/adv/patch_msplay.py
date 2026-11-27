# architecture agent 2026-11-25: G2048_MSMISS=1 in play (no G2048_MSCHECK): for each move where a mask store does not hold the board and its
# table would advise, a line "msplay TABLE GAME MOVE SUM BOARD MASK INSET" after the move is chosen (MASK the table's set, INSET 1 when the
# played move is in it). The first INSET 0 of a game is the first move that differs from the table's own play.
import sys
p = f"{sys.argv[1]}/src/bin/luck.rs"; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""        let mut won = false; let mut arrived: Option<u64> = None;""",
    """        let msmc = std::cell::Cell::new(0u32);   // G2048_MSMISS in play: the store misses of this move, 5 bits a store (1 | the table's mask << 1)
        let mut won = false; let mut arrived: Option<u64> = None;""")
rep("""if !mscheck { return sa; }""",
    """if !mscheck { if msmiss && !held { if let Some(m) = um.advise(b, |d| t.mv(b, d).0) {
                        let mm = (0..4).fold(0u32, |a, d| a | ((m[d] as u32) << d)); msmc.set(msmc.get() | ((1 | mm << 1) << (5 * j))); } } return sa; }""")
rep("""            if trace.is_some() { tr.push(b); if tracex { tr.push(x); } }
            score += rr as u64;""",
    """            if msmiss && !mscheck { let c = msmc.get(); if c != 0 { msmc.set(0); for j in 0..mstore.len() { let e = (c >> (5 * j)) & 31; if e & 1 == 0 { continue; }
                let m = e >> 1; let ins = (0..4).any(|d| m >> d & 1 == 1 && t.mv(b, d).0 == x);
                println!("msplay {} {} {} {} {:016x} {} {}", mstore[j].1, g, moves, tsum(b), b, m, ins as u8); } } }
            if trace.is_some() { tr.push(b); if tracex { tr.push(x); } }
            score += rr as u64;""")
open(p, "w").write(s); print("patched")
