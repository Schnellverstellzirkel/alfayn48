# techniques agent: every 10th board to move of the 1024 build (tail 2048) with its played afterstate and the step outcome
import sys, numpy as np
d = np.fromfile(sys.argv[1], dtype='<u8'); z = np.nonzero(d == 0)[0]; st = np.concatenate([[0], z[:-1] + 1])
def ex(b): b = int(b); return [(b >> (4*i)) & 15 for i in range(16)]
out = open(sys.argv[2], 'w'); k = 0
for gi, (a, e) in enumerate(zip(st, z)):
    g = d[a:e]; bs = g[0:-1:2]; xs = g[1:-1:2]; won = max(ex(g[-1])) >= 15; rec = []; done = False
    for b, x in zip(bs, xs):
        c = ex(b)
        if max(c) != 14: continue
        v = 14
        while v > 1 and c.count(v) == 1: v -= 1
        if v + 1 == 11: rec.append((int(b), int(x)))
        elif v + 1 == 10 and rec: done = True; break
    o = 'completed' if done or won else 'died'
    for b, x in rec:
        k += 1
        if k % 10 == 0: out.write(f"{b:016x} {x:016x} {o} {gi}\n")
