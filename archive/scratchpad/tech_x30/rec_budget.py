# rec_budget.py (tech A 2026-11-24): the record from an empty board, loss budget by stage (THEORY 9.89 bands) and the layout at the 31744 arrival
import numpy as np, glob, sys, collections
def layout(c):   # as arr31.py
    pos = {v: int(np.flatnonzero(c == v)[0]) for v in (14, 13, 12, 11)}; rows = [p // 4 for p in pos.values()]; cols = [p % 4 for p in pos.values()]
    if len(set(rows)) == 1 or len(set(cols)) == 1: return 'line'
    if max(rows) - min(rows) == 1 and max(cols) - min(cols) == 1: return 'block'
    return 'other'
X = sys.argv[1]; rows = []
for w in range(4):
    out = [l.split() for l in open(f'{X}/reree_{w}.out')]; d = np.fromfile(f'{X}/reree_{w}.out.trace', dtype='<u8')
    ends = np.flatnonzero(d == 0); s0 = 0; games = []
    for e in ends: games.append(d[s0:e]); s0 = e + 1
    for o, g in zip(out, games): rows.append((int(o[1]), int(o[2]), g))
def tsum(b): return sum((1 << int((int(b) >> (4 * i)) & 15)) if (int(b) >> (4 * i)) & 15 else 0 for i in range(16))
def cells(b): return np.array([(int(b) >> (4 * i)) & 15 for i in range(16)])
n = len(rows); bands = [(0, 8192, 'empty to 8192'), (8192, 16384, '8192 to 16384'), (16384, 28672, '16384 to 28671'), (28672, 30720, '28672 to 30719'), (30720, 31744, '30720 to 31743'), (31744, 1 << 20, '31744 and after')]
won = sum(r[0] for r in rows); print(f"{n} games, won {won} ({100 * won / n:.1f}% +- {100 * (won / n * (1 - won / n) / n) ** 0.5:.1f})")
for lo, hi, nm in bands:
    k = sum(1 for w, s, g in rows if not w and lo <= s < hi); p = k / n; print(f"  lost in {nm}: {k} ({100 * p:.2f} +- {100 * (p * (1 - p) / n) ** 0.5:.2f} points)")
L = collections.defaultdict(lambda: [0, 0])
for w, s, g in rows:
    for b in g[0::2]:   # boards to move are even words (b0 x0 b1 ...)
        c = cells(b)
        if all((c == v).any() for v in (14, 13, 12, 11, 10)): L[layout(c)][0] += 1; L[layout(c)][1] += w; break
for k, (a, b) in sorted(L.items()): print(f"  31744 arrival layout {k}: {a} games, won {b} ({100 * b / max(a, 1):.1f}%)")
