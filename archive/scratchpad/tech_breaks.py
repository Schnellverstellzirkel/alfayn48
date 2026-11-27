# techniques agent: chain breaks during each build step from a tile sum of 29696 (trace with afterstates: b0 x0 b1 x1 ... b_last 0)
# chain = the largest tile and the ranks below it while each is present once; a break = a move that changes a chain cell other than
# by a merge into it. A build step = the boards with the same chain tail rank.
import sys, numpy as np, collections
d = np.fromfile(sys.argv[1], dtype='<u8'); z = np.nonzero(d == 0)[0]; st = np.concatenate([[0], z[:-1] + 1])
def ex(b): b = int(b); return [(b >> (4*i)) & 15 for i in range(16)]
steps = []   # (tail rank, moves, breaks, breaks in the last 20 moves of the step, died in this step, game won)
for a, e in zip(st, z):
    g = d[a:e]; bs = g[0:-1:2]; xs = g[1:-1:2]; last = ex(g[-1]); won = max(last) >= 15
    cur = None
    for b, x in zip(bs, xs):
        c = ex(b); s = sum(1 << v for v in c if v)
        if s < 29696 or max(c) != 14: continue
        v = 14
        while v > 1 and c.count(v) == 1: v -= 1
        tv = v + 1; cells = [i for i in range(16) if c[i] >= tv]
        y = ex(x); brk = any(y[i] != c[i] and not (y[i] > c[i]) for i in cells)
        if cur is None or cur[0] != tv:
            if cur: steps.append((cur[0], cur[1], sum(cur[2]), sum(cur[2][-20:]), False, won))
            cur = [tv, 0, []]
        cur[1] += 1; cur[2].append(brk)
    if cur: steps.append((cur[0], cur[1], sum(cur[2]), sum(cur[2][-20:]), not won, won))
T = collections.defaultdict(list)
for s in steps: T[(s[0], 'died here' if s[4] else 'completed, game won' if s[5] else 'completed, game lost later')].append(s)
print('tail rank | outcome | steps | moves per step | breaks per step | share of steps with a break | breaks in the last 20 moves')
for k in sorted(T):
    L = T[k]; n = len(L)
    print(f"{1<<k[0]:>6} | {k[1]:<27} | {n:4d} | {np.mean([s[1] for s in L]):6.0f} | {np.mean([s[2] for s in L]):5.2f} | {np.mean([s[2] > 0 for s in L]):.2f} | {np.mean([s[3] for s in L]):.2f}")
