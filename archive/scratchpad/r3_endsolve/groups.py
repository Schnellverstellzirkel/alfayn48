import numpy as np, collections, math
exec(open('stats.py').read().split("ng = 0")[0])
def canon(c):
    g = [c[4*r:4*r+4] for r in range(4)]; out = []
    for tr in (0, 1):
        m = [list(x) for x in zip(*g)] if tr else [list(x) for x in g]
        for h in (0, 1):
            m2 = [x[::-1] for x in m] if h else m
            for v in (0, 1):
                m3 = m2[::-1] if v else m2
                out.append(tuple(sum(m3, [])))
    return min(out)
G = collections.defaultdict(lambda: [0, 0])
for a, e in zip(st, z):
    if e <= a: continue
    k = win(w[e - 1])
    for i in range(a, e):
        c = cells(w[i])
        if tsum(c) >= 32760:
            r = G[canon(c)]; r[0] += 1; r[1] += k; break
print('distinct boards (up to symmetry) at the first board with tile sum >= 32760:', len(G), 'over', sum(r[0] for r in G.values()), 'games')
ref = canon(cells(0x12216532a987edcb))
for key, r in sorted(G.items(), key=lambda x: -x[1][0])[:6]:
    p = r[1] / r[0]
    print('  %4d games, won %4d = %.3f +- %.3f%s   rows: %s' % (r[0], r[1], p, math.sqrt(p * (1 - p) / r[0]), '  <- the board 12216532a987edcb' if key == ref else '', ' / '.join(' '.join(str(x) for x in key[4*q:4*q+4]) for q in range(4))))
