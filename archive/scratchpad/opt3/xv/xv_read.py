# data agent 2026-11-27 14:20 (coordinator items 1 and 2): exact drop from a 2 to a 4 spawned on each empty cell of real afterstates,
# V(afterstate + 2 at c) - V(afterstate + 4 at c), from a probe of the children (sq8y: blku_mm text "board value l r u d turn";
# sqX: blkud text in the same format, nan outside the table). Each (visit, cell) weighs 1 / empty cells, so means are per spawn as in the trace slope.
# Classes: feed cell (empty cell next to the end of the chain) by the chain end's exponent, and elsewhere. Game-clustered se.
# Usage: xv_read.py AFT.txt[,AFT2.txt] VALS [VALS2]  (a second value file gives the paired difference VALS - VALS2 on common visits)
import numpy as np, sys, collections
def vals(f):
    if f.endswith('.bin'):
        r = np.fromfile(f, dtype=[('b', '<u8'), ('v', '<f8')]); return dict(zip(r['b'].tolist(), r['v'].tolist()))
    D = {int(l[:16], 16): float(l.split()[1]) for l in open(f)}; return {k: v for k, v in D.items() if v == v}  # nan = outside the table (blkud)
def cls(feed, e):
    if not feed: return 'elsewhere'
    return 'feed, end ' + ('2' if e == 1 else '4' if e == 2 else '8' if e == 3 else '16-32' if e <= 5 else '64+')
ORDER = ['feed, end 2', 'feed, end 4', 'feed, end 8', 'feed, end 16-32', 'feed, end 64+', 'feed, all', 'elsewhere', 'all']
def rows(aft, V):
    out = []
    for f in aft.split(','):
        for l in open(f):
            p = l.split(); x = int(p[0], 16); g = int(p[1]); e = int(p[6]); fm = int(p[7]); em = [j for j in range(16) if (x >> (4 * j)) & 15 == 0]
            for j in em:
                a, b = V.get(x | (1 << (4 * j))), V.get(x | (2 << (4 * j)))
                out.append((f, g, x, j, cls((fm >> j) & 1, e), 1.0 / len(em), a, b))
    return out
def table(R, name):
    print(f'== {name}: drop in points from a 2 to a 4 (100 (V2 - V4)), per spawn, game-clustered se')
    miss = sum(1 for r in R if r[6] is None or r[7] is None); print(f'  {len(R)} (visit, cell) pairs, {miss} with a child not in the table ({sum(1 for r in R if r[6] is None)} with the 2, {sum(1 for r in R if r[7] is None)} with the 4)')
    R = [r for r in R if r[6] is not None and r[7] is not None]; W = sum(r[5] for r in R)
    for c in ORDER:
        S_ = [r for r in R if c == 'all' or r[4] == c or (c == 'feed, all' and r[4].startswith('feed'))]
        if not S_: continue
        w = np.array([r[5] for r in S_]); d = np.array([100 * (r[6] - r[7]) for r in S_]); v2 = np.array([r[6] for r in S_]); m = (w * d).sum() / w.sum()
        gs = collections.defaultdict(float)
        for r, wi, di in zip(S_, w, d): gs[(r[0], r[1])] += wi * (di - m)
        se = np.sqrt(sum(v * v for v in gs.values())) / w.sum()
        print(f'  {c:16s}: share of spawns {w.sum() / W:.3f} | drop {m:+.3f} ({se:.3f}) | V with the 2 {(w * v2).sum() / w.sum():.4f} | 4 worse in {100 * (w * (d > 1e-9)).sum() / w.sum():.1f}% of the spawns')
    return R
aft = sys.argv[1]; V = vals(sys.argv[2]); R = table(rows(aft, V), sys.argv[2].split('/')[-1])
if len(sys.argv) > 3:
    V2 = vals(sys.argv[3]); R2 = table(rows(aft, V2), sys.argv[3].split('/')[-1])
    k2 = {(r[0], r[1], r[2], r[3]): r for r in R2}; P = [(r, k2[(r[0], r[1], r[2], r[3])]) for r in R if (r[0], r[1], r[2], r[3]) in k2]
    print(f'== paired on {len(P)} common (visit, cell) pairs: drop under {sys.argv[2].split("/")[-1]} minus drop under {sys.argv[3].split("/")[-1]}')
    for c in ORDER:
        S_ = [(a, b) for a, b in P if c == 'all' or a[4] == c or (c == 'feed, all' and a[4].startswith('feed'))]
        if not S_: continue
        w = np.array([a[5] for a, b in S_]); d = np.array([100 * ((a[6] - a[7]) - (b[6] - b[7])) for a, b in S_]); m = (w * d).sum() / w.sum()
        gs = collections.defaultdict(float)
        for (a, b), wi, di in zip(S_, w, d): gs[(a[0], a[1])] += wi * (di - m)
        print(f'  {c:16s}: {m:+.3f} ({np.sqrt(sum(v * v for v in gs.values())) / w.sum():.3f}) | V with the 2: {(w * np.array([a[6] for a, b in S_])).sum() / w.sum():.4f} against {(w * np.array([b[6] for a, b in S_])).sum() / w.sum():.4f}')
