# architecture agent 2026-11-25 22:15: free12 advisor, data's final rank rule (ranks over the DISTINCT afterstate keys of the legal moves,
# sorted ascending; bit r allows every legal move whose afterstate key is the r-th), the tile-sum floor 30742, G2048_F12DUMP=1 prints
# "f12 BOARD KEY MASK" (the stored bits as a mask over the real directions) on every held board
import sys
p = f"{sys.argv[1]}/src/bin/luck.rs"; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""    // store holds, the stored move is played before every other source (tablebases, envelope, frames, tables, search). The stored bits
    // name moves in the frame of that least turn (the real board turned the same way, so walls keep their values); G2048_F12RANK=1 reads
    // them as ranks of the legal moves sorted by (key of the afterstate, direction) instead. srclog code 1 (forced), table 7.""",
"""    // store holds (tile sum 30742 and up), the stored move is played before every other source (tablebases, envelope, frames, tables,
    // search). The stored bits are ranks over the distinct keys of the afterstates of the legal moves, sorted ascending (data's rule):
    // bit r allows every legal move whose afterstate key is the r-th; the first such direction is played (moves that share a key are the
    // same masked afterstate up to a turn). srclog code 1 (forced), table 7. G2048_F12DUMP=1 prints "f12 BOARD KEY MASK" on held boards.""")
rep("""    let f12rank = std::env::var("G2048_F12RANK").map_or(false, |v| v == "1");""", """    let f12dump = std::env::var("G2048_F12DUMP").map_or(false, |v| v == "1");""")
rep("if let Some((fs, hi)) = &f12 { if sum < *hi && {", "if let Some((fs, hi)) = &f12 { if sum >= 30742 && sum < *hi && {")
a0 = s.index("                    let d = if f12rank {"); a1 = s.index("                    if let Some(d) = d { let (z, r) = t.mv(b, d); pm = Some((z, r)); fum = true; ufz = true; uli = 7;")
s = s[:a0] + """                    let lk: Vec<(usize, u64)> = (0..4).filter_map(|d| { let y = t.mv(b, d).0; if y == b { None } else { Some((d, key(y))) } }).collect();
                    let mut ks: Vec<u64> = lk.iter().map(|x| x.1).collect(); ks.sort_unstable(); ks.dedup();
                    let al: Vec<usize> = lk.iter().filter(|(_, y)| ks.iter().position(|z| z == y).map_or(false, |r| m >> r & 1 == 1)).map(|x| x.0).collect();
                    if f12dump { println!("f12 {:016x} {:016x} {}", b, k, al.iter().fold(0u32, |a, &d| a | 1 << d)); }
                    let d = al.first().copied();
""" + s[a1:]
open(p, "w").write(s); print("patched")
