# techniques agent D: the 16384 edge phase. When does the 16384 leave its corner and come back, and does the timing matter
import sys, numpy as np
sys.path.insert(0, sys.path[0]); from forms import *
L = dict(np.load(sys.path[0] + '/lab.npz')); win = L['win']; G = L['G'].astype(np.int64); n = len(win)
S = L['sum'].astype(np.int64); mx = L['mx']; co = L['corner']; T = L['T']
starts = np.searchsorted(G, np.arange(n)); ends = np.searchsorted(G, np.arange(n), 'right')
R = []
for g in range(n):
    a, b = starts[g], ends[g]; m = mx[a:b]; c = co[a:b]; s = S[a:b]
    k = np.flatnonzero(m >= 14)
    if not len(k): continue
    k0 = k[0]
    off = np.flatnonzero(~c[k0:]) + k0
    if not len(off): R.append((g, 0, 0, 0, 0)); continue
    leave = off[0]
    # back: first board after leave from which the max stays in a corner for 256 boards
    back = None
    for j in np.flatnonzero(c[leave:]) + leave:
        if c[j:j + 256].all(): back = j; break
    if back is None: continue
    R.append((g, leave - k0, s[leave] - s[k0], s[back], back - leave))
R = np.array(R); w = win[R[:, 0]]
print(f"{len(R)} games with a 16384 that come back to the corner; left the corner: {np.mean(R[:,4] > 0)*100:.1f}%")
print(f"moves from the carry to leaving the corner: median {np.median(R[:,1]):.0f} (10% {np.quantile(R[:,1],.1):.0f}, 90% {np.quantile(R[:,1],.9):.0f})")
print(f"tile sum when back in the corner for good: median {np.median(R[:,3]):.0f} (10% {np.quantile(R[:,3],.1):.0f}, 90% {np.quantile(R[:,3],.9):.0f}); boards off the corner median {np.median(R[:,4]):.0f}")
q = np.quantile(R[:, 3], [0, 1/3, 2/3, 1])
for i in range(3):
    s = (R[:, 3] >= q[i]) & (R[:, 3] <= q[i + 1]); p = w[s].mean()
    print(f"   back at tile sum {q[i]:.0f}-{q[i+1]:.0f}: {s.sum()} games, win {100*p:.1f} +- {100*np.sqrt(p*(1-p)/s.sum()):.1f}")
# delay: boards and tile sum between the 4096 landing next to the 16384 and the 16384 back in a corner for good
x1 = ex(L, 1)
D = []
for g, lv, _, sb, _ in R:
    a, b = starts[g], ends[g]; j = np.flatnonzero((mx[a:b] == 14) & (x1[a:b] == 12))
    if not len(j): continue
    jb = np.flatnonzero(S[a:b] >= sb)[0]
    D.append((g, sb - S[a + j[0]], jb - j[0], S[a + j[0]] - 20480))
D = np.array(D); w = win[D[:, 0]]
print(f"\nboards from the 4096 landing to the 16384 back in a corner: median {np.median(D[:,2]):.0f}, 10% {np.quantile(D[:,2],.1):.0f}, 90% {np.quantile(D[:,2],.9):.0f}; negative (back before the 4096): {np.mean(D[:,2]<0)*100:.1f}%")
for lo, hi in ((-10**6, 0), (0, 0), (1, 2), (3, 10), (11, 10**6)):
    s = (D[:, 2] >= lo) & (D[:, 2] <= hi)
    if s.sum(): p = w[s].mean(); print(f"   {lo}..{hi} boards: {s.sum()} games, win {100*p:.1f} +- {100*np.sqrt(p*(1-p)/s.sum()):.1f}")
# the sum at the return split in two halves of the games, by game index, as a check of stability
for half in (0, 1):
    s = (R[:, 0] % 2) == half; v = R[s, 3]; ww = win[R[s, 0]]; m = np.median(R[:, 3])
    print(f"   games with {'even' if half == 0 else 'odd'} index: back at sum <= {m:.0f}: win {100*ww[v<=m].mean():.1f} (n {np.sum(v<=m)}), above: {100*ww[v>m].mean():.1f} (n {np.sum(v>m)})")
