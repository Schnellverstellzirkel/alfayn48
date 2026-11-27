# techniques agent: rollout pool. For boards of lost games (last LAST moves, every STEP-th), every legal afterstate R times.
import sys, numpy as np, struct
exec(open(sys.argv[0].replace('tech_rpool2.py','tech_view.py')).read().split("gi = int")[0])
exec(open(sys.argv[0].replace('tech_rpool2.py','tech_loss.py')).read().split("def slide")[1].join(["def slide", ""]).split("def legal")[0]) if False else None
def slide(row):
    t = [v for v in row if v]; out = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i+1]: out.append(t[i] + 1); i += 2
        else: out.append(t[i]); i += 1
    return out + [0] * (4 - len(out))
def move(c, d):
    n = [0] * 16
    for r in range(4):
        idx = [r*4+k for k in range(4)] if d < 2 else [k*4+r for k in range(4)]
        if d in (1, 3): idx = idx[::-1]
        for i, v in zip(idx, slide([c[i] for i in idx])): n[i] = v
    return n
def enc(c): return sum(v << (4*i) for i, v in enumerate(c))
LAST, STEP, R, MINSUM = int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])
lost = [g for g in games if not alive(g[-1]) and int(sys.argv[8]) <= tsum(g[-1]) < int(sys.argv[9])]
recs = []; pool = []
for gi, g in enumerate(lost):
    bs = g[0:-1:2]; xs = g[1:-1:2]
    for t in range(len(bs) - 1, max(-1, len(bs) - 1 - LAST), -STEP):
        b = bs[t]
        if tsum(b) < MINSUM: continue
        c = cells(b); afts = []
        for d in range(4):
            n = move(c, d)
            if n != c and enc(n) not in [a for _, a in afts]: afts.append((d, enc(n)))
        assert xs[t] in [a for _, a in afts], "played afterstate not found"
        if len(afts) < 2: continue
        for d, a in afts:
            recs.append((gi, t, len(bs) - t, b, d, a, a == xs[t])); pool += [a] * R
open(sys.argv[6], 'wb').write(struct.pack(f'<{len(pool)}Q', *pool))
with open(sys.argv[7], 'w') as f:
    for r in recs: f.write(' '.join(str(int(x)) for x in r) + '\n')
print(len(recs), "afterstates,", len(set((r[0], r[1]) for r in recs)), "boards,", len(pool), "games")
