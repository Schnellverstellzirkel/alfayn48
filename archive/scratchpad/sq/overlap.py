# overlap of the union's level-1 images (every chain tile one exponent lower: chain >= 128, G 7) with the st14 list (G 6), seen at G 7
# (st14's 64s count as free). By arrangement (canonical, 8 turns) and by states in the shared tile-sum window.
import numpy as np, sys
U = np.fromfile(sys.argv[1], '<u8'); T = np.fromfile(sys.argv[2], '<u8'); slack = int(sys.argv[3]) if len(sys.argv) > 3 else 0
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def pack(c): return sum(e << (4 * i) for i, e in enumerate(c))
idx = [[4 * r + c for c in range(4)] for r in range(4)]
perms = []
for t in range(4):
    m = np.rot90(np.array(idx), t); perms += [m.flatten().tolist(), m.T.flatten().tolist()]
def canon(c): return min(pack([c[p[i]] for i in range(16)]) for p in perms)
u1 = {}
for b in U:
    c = [e - 1 if e > 0 else 0 for e in cells(b)]; u1.setdefault(canon(c), 0); u1[canon(c)] += 1
hv = lambda e: 0 if e == 0 else 1 << (e - 1)
memo = {}
def tab(g, n, hc=80):
    if (g, n) in memo: return memo[(g, n)]
    c = {0: 1}
    for _ in range(n):
        d = {}
        for h, v in c.items():
            for e in range(g):
                h2 = h + hv(e)
                if h2 <= hc: d[h2] = d.get(h2, 0) + v
        c = d
    memo[(g, n)] = c; return c
lo, hi = 32512 // 2, 32848 // 2 + slack
proj = {}; shared_arr = 0; tot_st = 0; sh_st = 0; tot_win = 0
for b in T:
    c = cells(b); k = sum(1 for e in c if e > 0); cs = sum(1 << e for e in c if e > 0)
    c7 = [e if e >= 7 else 0 for e in c]; key = canon(c7); hit = key in u1; shared_arr += hit; proj[key] = proj.get(key, 0) + 1
    t = tab(6, 16 - k); n_all = sum(t.values()); n_win = sum(v for h, v in t.items() if lo <= cs + 2 * h <= hi)
    tot_st += n_all; tot_win += n_win; sh_st += n_win if hit else 0
print(f'union {len(U)} arrangements, {len(u1)} distinct level-1 images (chain one lower, G 7); st14 {len(T)} arrangements, {len(proj)} distinct at G 7')
print(f'st14 arrangements whose G 7 view is a union level-1 image: {shared_arr} of {len(T)}; distinct G 7 views shared {sum(1 for k in proj if k in u1)} of {len(proj)} (union side {sum(1 for k in u1 if k in proj)} of {len(u1)})')
print(f'shared tile-sum window {lo} to {hi}: st14 states there {tot_win:.3e} of {tot_st:.3e}; of them on shared arrangements {sh_st:.3e} ({100*sh_st/max(tot_win,1):.1f}%)')
