import numpy as np
w = np.fromfile('/mnt/steamlibrary/g2048math/pools/trace_all55_31744.bin', dtype=np.uint64)
z = np.flatnonzero(w == 0); st = np.concatenate(([0], z[:-1] + 1))
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def tsum(c): return sum((1 << e) for e in c if e)
def slide(line):
    t = [x for x in line if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
L = [[[4*r+q for q in range(4)] for r in range(4)], [[4*r+3-q for q in range(4)] for r in range(4)], [[4*r+q for r in range(4)] for q in range(4)], [[4*(3-r)+q for r in range(4)] for q in range(4)]]
def win(b):
    c = cells(b)
    for d in range(4):
        n = list(c)
        for ln in L[d]:
            for i, v in zip(ln, slide([c[i] for i in ln])): n[i] = v
        if n != c and max(n) >= 15: return True
    return False
ng = 0; nw = 0; late = 0; res = {}
for a, e in zip(st, z):
    if e <= a: continue
    ng += 1; last = w[e - 1]; k = win(last); nw += k; ls = tsum(cells(last))
    if not k and ls >= 32736: late += 1
    for S in (32736, 32760):
        if ls >= S:
            r = res.setdefault(S, [0, 0]); r[0] += 1; r[1] += k
print('games', ng, 'wins', nw, 'deaths', ng - nw, 'deaths with last board at tile sum >= 32736:', late, '(%.1f%% of games)' % (100 * late / ng))
for S, r in res.items(): print('games with a board at tile sum >=', S, ':', r[0], 'won', r[1], '(%.2f%%)' % (100 * r[1] / r[0]), 'lost', r[0] - r[1])
