# f4b.py (Lean 2026-11-27): what separates the feed-cell 4s at chain end 2 that kill from those that do not (rows of f4a.py).
# For the board after the 4: legal moves, merges, whether the hole touched a 4. Kill = drop of 0.5 or more.
import numpy as np, collections, pickle
L = '/mnt/steamlibrary/g2048math/lean_sq'; R = pickle.load(open(f'{L}/f4_rows.pkl', 'rb'))
def nb(i):
    r, k = divmod(i, 4); v = []
    if r > 0: v.append(i - 4)
    if r < 3: v.append(i + 4)
    if k > 0: v.append(i - 1)
    if k < 3: v.append(i + 1)
    return v
NB = [nb(i) for i in range(16)]
def nibs(x): return [(x >> (4 * i)) & 15 for i in range(16)]
def merges(c): return sum(1 for i in range(16) for j in NB[i] if j > i and c[i] and c[i] == c[j])
T = collections.defaultdict(lambda: [0.0, 0.0, 0.0, 0]); ex = collections.defaultdict(list)
for (x, g, k, j, feed, ee, n, v2, v4, rc, rv) in R:
    if not (feed and ee == 1): continue
    c = nibs(x); c4 = c[:]; c4[j] = 2; full = n == 1; m0 = merges(c); m4 = merges(c4) - m0   # merges the 4 itself brings
    t4 = any(c[i] == 2 for i in NB[j]); t2n = sum(1 for i in NB[j] if c[i] == 1)
    key = (n if n < 3 else 3, 'merge on board' if m0 else 'no merge on board', 'hole touches a 4' if t4 else 'no 4 at the hole')
    d = v2 - v4; a = T[key]; a[0] += 1 / n; a[1] += d / n; a[2] += (d >= 0.5) / n; a[3] += 1
    if len(ex[key]) < 3: ex[key].append((x, j, v2, v4))
W = sum(a[0] for a in T.values()); print("feed cell, chain end 2: empty cells | merges already on the afterstate | a 4 next to the hole: spawn share, mean drop, kill share (drop 0.5+), carried points")
for key in sorted(T): a = T[key]; print(f"  {key[0]} empty | {key[1]:17s} | {key[2]:16s}: share {a[0] / W:.4f}, drop {100 * a[1] / a[0]:+6.2f}, kills {a[2] / a[0]:.4f}, carries {100 * a[1] / W:+.3f} (n {a[3]})")
def show(x): c = nibs(x); return ' / '.join(' '.join(f"{(1 << c[4 * r + k]) if c[4 * r + k] else 0:5d}" for k in range(4)) for r in range(4))
for key in sorted(ex):
    for (x, j, v2, v4) in ex[key][:2]: print(f"  ex {key}: hole {j} V2 {v2:.3f} V4 {v4:.3f} | {show(x)}")
