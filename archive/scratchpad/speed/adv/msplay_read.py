# architecture agent 2026-11-25: read msplay_cK.txt against the two arms' out lines: the first move of each game that leaves the table's set
import sys, collections
A = sys.argv[1]; chunks = [int(x) for x in sys.argv[2:]]
for k in chunks:
    ref = open(f"{A}/id_u_c{k}.out").read().split("\n"); st = open(f"{A}/fe_play_c{k}.out").read().split("\n")
    mv = collections.defaultdict(dict)
    for l in open(f"{A}/msplay_c{k}.txt"):
        f = l.split(); tb, g, m, s, b, mask, ins = int(f[1]), int(f[2]), int(f[3]), int(f[4]), f[5], int(f[6]), int(f[7]); mv[g][(m, tb)] = (s, b, mask, ins)
    first = {}
    for g, d in mv.items():
        for (m, tb) in sorted(d):
            s, b, mask, ins = d[(m, tb)]
            if tb == 3 and (m, 1) in d: continue   # the reference played table 1's set on this move
            if ins == 0: first[g] = (m, tb, s, b, mask); break
    for i in range(250):
        g = k + i; r, p = ref[i].split(), st[i].split()
        cls = "same" if ref[i] == st[i] else ("luck" if r[:4] == p[:4] else "play")
        fm = first.get(g)
        if cls != "same" or fm:
            nm = len(mv.get(g, {}))
            print(f"game {g} {cls:4s} result {r[0]}->{p[0]} moves {r[2]}->{p[2]} misses {nm} first out-of-set " + (f"move {fm[0]} table {fm[1]} sum {fm[2]} board {fm[3]} set {fm[4]}" if fm else "none"))
