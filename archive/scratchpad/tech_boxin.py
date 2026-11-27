# techniques agent: boards of the final box from a trace (sum >= 32640, chain 16384..128 filling two lines, its 128 at (1,3)
# after a symmetry). Writes "box played_move game t won" lines for tech_box/box.
import sys, numpy as np
exec(open(sys.argv[0].replace('tech_boxin.py','tech_view.py')).read().split("gi = int")[0])
def slide(row):
    t = [v for v in row if v]; out = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i+1]: out.append(t[i] + 1); i += 2
        else: out.append(t[i]); i += 1
    return out + [0] * (4 - len(out))
def move(c, d):  # 0 left 1 right 2 up 3 down
    n = [0] * 16
    for r in range(4):
        idx = [r*4+k for k in range(4)] if d < 2 else [k*4+r for k in range(4)]
        if d in (1, 3): idx = idx[::-1]
        for i, v in zip(idx, slide([c[i] for i in idx])): n[i] = v
    return n
def sym(c, o):
    n = [0] * 16
    for r in range(4):
        for k in range(4):
            rr, kk = r, k
            if o & 4: rr, kk = kk, rr
            if o & 1: kk = 3 - kk
            if o & 2: rr = 3 - rr
            n[rr*4+kk] = c[r*4+k]
    return n
def nb(i): r, k = divmod(i, 4); return [x for x in (i-4 if r else -1, i+4 if r < 3 else -1, i-1 if k else -1, i+1 if k < 3 else -1) if x >= 0]
def norm(c):
    for o in range(8):
        n = sym(c, o)
        if sorted(n[:8]) != list(range(7, 15)) or n[7] != 7: continue
        pos = {n[i]: i for i in range(8)}
        r0, r1 = n[:4], n[4:8]
        mono = lambda r: r == sorted(r) or r == sorted(r, reverse=True)
        if mono(r0) and mono(r1) and r1[3] == 7: return o, n
    return None
won = [alive(g[-1]) for g in games]
out = open(sys.argv[2], 'w'); first = {}
for gi, g in enumerate(games):
    bs = g[0:-1:2]; xs = g[1:-1:2]
    for t in range(len(xs)):
        c = cells(bs[t])
        if tsum(bs[t]) < 32640 or max(c) != 14: continue
        r = norm(c)
        if r is None: continue
        o, n = r; nx = sym(cells(xs[t]), o)
        d = [dd for dd in range(4) if move(n, dd) == nx]
        box = sum(n[8+i] << (4*i) for i in range(8))
        out.write(f"{box:08x} {d[0] if d else -1} {gi} {t} {int(won[gi])}\n")
