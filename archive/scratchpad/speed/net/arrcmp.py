"""arrcmp.py SEED...: base against ul at the 28672 arrival (N/ar_ARM_SEED.arr, .out, and .v from arrval with f94). Per arm: games that
arrive, empty cells, the 2x2 corner block of the four largest, the snake (largest tile in a corner and its edge row or column falling
from that corner), the f94 value, and the win after arrival; then the win after arrival in five f94 value bins (bounds from both arms)."""
import sys, os, numpy as np
N = os.path.dirname(os.path.abspath(__file__)); seeds = sys.argv[1:]
cells = lambda b: [(b >> (4 * i)) & 15 for i in range(16)]
blocks = [(0, 1, 4, 5), (2, 3, 6, 7), (8, 9, 12, 13), (10, 11, 14, 15)]
lines = {0: [(0, 1, 2, 3), (0, 4, 8, 12)], 3: [(3, 2, 1, 0), (3, 7, 11, 15)], 12: [(12, 13, 14, 15), (12, 8, 4, 0)], 15: [(15, 14, 13, 12), (15, 11, 7, 3)]}
def feats(b):
    c = cells(b); top = sorted(range(16), key=lambda i: -c[i])[:4]; m = max(c)
    blk = int(any(set(top) == set(q) for q in blocks))
    snake = int(any(c[k] == m and any(all(c[l[j]] >= c[l[j + 1]] > 0 for j in range(3)) for l in ls) for k, ls in lines.items()))
    return c.count(0), blk, snake
R = {}
for arm in ('base', 'ul'):
    rows = []
    for s in seeds:
        arr = np.fromfile(f'{N}/ar_{arm}_{s}.arr', dtype=np.uint64); v = np.fromfile(f'{N}/ar_{arm}_{s}.v', dtype=np.float32)
        win = [l.split()[0] == '1' for l in open(f'{N}/ar_{arm}_{s}.out')]
        for b, x, w in zip(arr, v, win):
            if b: rows.append((*feats(int(b)), float(x), int(w)))
    R[arm] = np.array(rows); r = R[arm]
    print(f"{arm}: {len(r)} arrivals; empty {r[:,0].mean():.3f}, block {100*r[:,1].mean():.1f}%, snake {100*r[:,2].mean():.1f}%, f94 V {r[:,3].mean():.0f}, win after arrival {100*r[:,4].mean():.2f}%"
          f" | with block {100*r[r[:,1]==1,4].mean():.2f}%, with snake {100*r[r[:,2]==1,4].mean():.2f}%")
q = np.quantile(np.concatenate([R['base'][:,3], R['ul'][:,3]]), [0.2, 0.4, 0.6, 0.8])
for arm in ('base', 'ul'):
    r = R[arm]; k = np.searchsorted(q, r[:,3])
    print(f"{arm} win after arrival by f94 value bin (bounds {', '.join(f'{x:.0f}' for x in q)}): " + ', '.join(f"{100*r[k==i,4].mean():.1f}% of {(k==i).sum()}" for i in range(5)))
