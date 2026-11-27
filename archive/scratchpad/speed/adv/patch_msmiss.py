# architecture agent 2026-11-25: G2048_MSMISS=1 (with G2048_MSCHECK=1): a line "msmiss TABLE GAME MOVE BOARD KEY MASK" for each board of real play
# where the table advises and its mask store does not hold the board (KEY is the least of the 8 turns, the store's key; MASK is the table's set on BOARD)
import sys
p = f"{sys.argv[1]}/src/bin/luck.rs"; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""let msdump = std::env::var("G2048_MSDUMP").map_or(false, |v| v == "1");""",
    """let msdump = std::env::var("G2048_MSDUMP").map_or(false, |v| v == "1"); let msmiss = std::env::var("G2048_MSMISS").map_or(false, |v| v == "1");""")
rep("""(None, None) => 5 }; msc[j][k].fetch_add(1, Relaxed);""",
    """(None, None) => 5 }; msc[j][k].fetch_add(1, Relaxed);
                    if msmiss && k == 3 { let m = ua.unwrap(); let mut kk = b; for s in 1..8 { let x = g2048::blkt::fsym(b, s); if x < kk { kk = x; } }
                        println!("msmiss {} {} {} {:016x} {:016x} {}", mstore[j].1, g, moves, b, kk, (0..4).fold(0u32, |a, d| a | ((m[d] as u32) << d))); }""")
open(p, "w").write(s); print("patched")
