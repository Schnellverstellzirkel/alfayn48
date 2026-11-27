# architecture agent 2026-11-25 22:40: G2048_BLIST=I:live, the board-list mode with table I left active (the live player's own move,
# for data's policy iteration); the line still shows table I's mask and INSET. G2048_BLIST=I as before (table I gives no advice).
import sys
p = f"{sys.argv[1]}/src/bin/luck.rs"; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep('''let blist: Option<usize> = std::env::var("G2048_BLIST").ok().map(|v| v.parse().expect("G2048_BLIST=I (a --umask table)"));''',
    '''let blist: Option<usize> = std::env::var("G2048_BLIST").ok().map(|v| v.trim_end_matches(":live").parse().expect("G2048_BLIST=I or I:live (a --umask table)"));
    let blive = std::env::var("G2048_BLIST").map_or(false, |v| v.ends_with(":live"));   // I:live: table I stays active, its mask is only shown''')
rep("if blist == Some(li) { return None; }", "if blist == Some(li) && !blive { return None; }")
open(p, "w").write(s); print("patched")
