# techniques agent: chain breaks during each build step from a tile sum of 29696 (trace with afterstates: b0 x0 b1 x1 ... b_last 0)
# chain = the largest tile and the ranks below it while each is present once; a break = a move that changes a chain cell other than
# by a merge into it. A build step = the boards with the same chain tail rank.
import sys, numpy as np, collections
d = np.fromfile(sys.argv[1], dtype='<u8'); z = np.nonzero(d == 0)[0]; st = np.concatenate([[0], z[:-1] + 1])
def ex(b): b = int(b); return [(b >> (4*i)) & 15 for i in range(16)]
def slide(v):
    t = [e for e in v if e]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i+1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
L = [[r*4+k for k in range(4)] for r in range(4)]
IDX = [L, [l[::-1] for l in L], [[k*4+r for k in range(4)] for r in range(4)], [[k*4+r for k in range(4)][::-1] for r in range(4)]]
def mv(c, d):
    y = [0] * 16
    for idx in IDX[d]:
        o = slide([c[i] for i in idx])
        for k, i in enumerate(idx): y[i] = o[k]
    return y

# dump: every chosen break (a non-breaking legal move existed) at the chosen tail rank, with its step outcome
TAIL = int(sys.argv[3]); out = open(sys.argv[2], 'w')
out.write("# game move board afterstate step_outcome (died_here / completed_won / completed_lost_later) moves_into_step\n")
for gi, (a, e) in enumerate(zip(st, z)):
    g = d[a:e]; bs = g[0:-1:2]; xs = g[1:-1:2]; last = ex(g[-1]); won = max(last) >= 15
    cur = None; rec = []; pend = []
    for t, (b, x) in enumerate(zip(bs, xs)):
        c = ex(b); s = sum(1 << v for v in c if v)
        if s < 29696 or max(c) != 14: continue
        v = 14
        while v > 1 and c.count(v) == 1: v -= 1
        tv = v + 1
        if cur != tv:
            for p in pend: rec.append(p + ('completed_won' if won else 'completed_lost_later',))
            pend = []; cur = tv; k0 = t
        if tv != TAIL: continue
        cells = [i for i in range(16) if c[i] >= tv]; y = ex(x)
        if any(y[i] != c[i] and not (y[i] > c[i]) for i in cells):
            alt = [w for w in (mv(c, dd) for dd in range(4)) if w != c]
            if not all(any(w[i] != c[i] and not (w[i] > c[i]) for i in cells) for w in alt):
                pend.append((gi, t, int(b), int(x), t - k0))
    for p in pend: rec.append(p + ('died_here' if not won else 'completed_won',))
    for (gg, t, b, x, k, o) in rec: out.write(f"{gg} {t} {b:016x} {x:016x} {o} {k}\n")
out.close()
