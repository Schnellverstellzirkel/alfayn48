# data agent 2026-11-26 19:00: upper bounds on the visit-weighted spread of terminal W (groups with 20+ terminals, the rest merged by
# home/away), and W by the terminal's tile sum band (64 wide). Bound: tau2_up = (vb - vs) + 1.645 sd(vb | no spread), sd^2 = sum 2 w^2 v^2.
import numpy as np
W = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/wterm'
TABS = [('st11k', 11, 0xacde), ('st12i', 12, 0xbde), ('st13c', 13, 0xce)]
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def turn(c, t):
    o = [0] * 16
    for i in range(16):
        r, q = divmod(i, 4)
        if t & 4: r, q = q, r
        if t & 1: q = 3 - q
        if t & 2: r = 3 - r
        o[4 * r + q] = c[i]
    return o
def match(c, p): pp = [(i, (p >> (4 * i)) & 15) for i in range(16) if (p >> (4 * i)) & 15]; return any(all(turn(c, t)[i] == v for i, v in pp) for t in range(8))
def spread(key, w, nm, lab):
    u, inv = np.unique(key, return_inverse=True); n = np.bincount(inv).astype(float); k = np.bincount(inv, weights=w); N = n.sum(); p = k.sum() / N; r = k / n
    f = n / N; v = p * (1 - p) / n; vb = (f * (r - p) ** 2).sum(); vs = (f * v).sum(); sd0 = np.sqrt((2 * f ** 2 * v ** 2).sum()); t2 = max(vb - vs, 0); up = max(vb - vs + 1.645 * sd0, 0)
    print(f'   {lab}: {len(u)} groups, visit-weighted sd of W: raw {np.sqrt(vb):.4f}, sampling {np.sqrt(vs):.4f}, between-group {np.sqrt(t2):.4f} ({np.sqrt(t2) / p:.3f} relative), 95% upper bound {np.sqrt(up):.4f} ({np.sqrt(up) / p:.3f} relative)')
    return u, n, r
for nm, E, pd in TABS:
    t = np.load(f'{W}/{nm}_c3.npy'); t = t[t['pl'] == 1]; C = [cells(y) for y in t['y']]; w = t['w'].astype(float); s = t['s'].astype(np.int64)
    hm = np.array([match(c, pd) for c in C]); fr = np.array([sum(x == 0 for x in c) for c in C]); fb = np.clip(fr, 2, 7)
    print(f'== {nm}: {len(t)} terminals, W {w.mean():.4f}, tile sums {s.min()} to {s.max()}')
    key = np.where(hm, 10 + fb, 0)   # away merged into one group (it has under 20 terminals per free-cell bucket in st11k and st12i)
    if nm == 'st13c': key = 10 * hm + fb
    spread(key, w, nm, 'home/away x free cells (2 to 7, ends merged)')
    b = (s - s.min()) // 64; u, n, r = spread(b, w, nm, 'tile sum band (64) of the terminal')
    print('     ' + ' '.join(f'{s.min() + 64 * int(x)}:{int(m)}/{q:.3f}' for x, m, q in zip(u, n, r) if m >= 30))
    spread(np.where(hm, 100 + 10 * np.minimum(b, 9) + fb, 0), w, nm, 'home x tile sum band x free cells, away one group')
