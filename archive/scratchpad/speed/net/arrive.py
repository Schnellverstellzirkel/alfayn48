"""arrive.py TRACE OUT ARRIVALS [SUM]: from a --trace --tracex file (b0 x0 b1 x1 ... b_last 0 per game), the first afterstate of each
game with a tile sum of SUM (default 28672) or more, written as u64 to ARRIVALS (0 for a game that never got there), and features of
those boards: empty cells, the largest tile in a corner, the four largest tiles in one 2x2 corner block, the win of the game (--out column 0)."""
import sys, numpy as np
tr, out, dst = sys.argv[1], sys.argv[2], sys.argv[3]; S = int(sys.argv[4]) if len(sys.argv) > 4 else 28672
w = np.fromfile(tr, dtype=np.uint64); z = np.flatnonzero(w == 0); st = np.concatenate([[0], z[:-1] + 1])
win = [l.split()[0] == '1' for l in open(out)]; assert len(win) == len(z), (len(win), len(z))
cells = lambda b: [(int(b) >> (4 * i)) & 15 for i in range(16)]
arr = []
for a, e in zip(st, z):
    x = w[a + 1:e - 1:2]   # afterstates
    s = np.zeros(len(x), dtype=np.int64)
    for i in range(16): r = ((x >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where(r > 0, 1 << r, 0)
    k = np.flatnonzero(s >= S); arr.append(int(x[k[0]]) if len(k) else 0)
np.array(arr, dtype=np.uint64).tofile(dst)
corners = [0, 3, 12, 15]; blocks = [(0, 1, 4, 5), (2, 3, 6, 7), (8, 9, 12, 13), (10, 11, 14, 15)]
f = []
for b, wn in zip(arr, win):
    if not b: continue
    c = cells(b); top = sorted(range(16), key=lambda i: -c[i])[:4]
    f.append((c.count(0), int(int(np.argmax(c)) in corners or max(c) in [c[q] for q in corners]), int(any(set(top) == set(bl) for bl in blocks)), int(wn)))
f = np.array(f)
print(f"{dst.rsplit('/',1)[-1]}: {len(f)} of {len(arr)} games reach {S}; at arrival: {f[:,0].mean():.3f} empty cells, largest tile in a corner {100*f[:,1].mean():.1f}%, "
      f"four largest in one corner block {100*f[:,2].mean():.1f}%; win after arrival {100*f[:,3].mean():.2f}%, with the block {100*f[f[:,2]==1,3].mean():.2f}%, without {100*f[f[:,2]==0,3].mean():.2f}%")
