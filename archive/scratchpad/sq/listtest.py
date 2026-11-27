# where do unlisted chain reads come from? children of a kept board read through the chain: (a) the search runs on the IMAGE at its own
# level L (children made at level L, then shifted further); (b) the search runs on the REAL board (level 0) and each child is shifted on its own.
import numpy as np, sys, random
P = []
for t in range(4):
    m = np.rot90(np.arange(16).reshape(4, 4), t); P += [m.flatten().tolist(), m.T.flatten().tolist()]
def canon(c): return min(sum(c[pm[i]] << (4 * i) for i in range(16)) for pm in P)
def dec(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def row(r):
    t = [x for x in r if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
def mv(c, d):
    g = [c[4 * r:4 * r + 4] for r in range(4)]
    if d == 1: g = [row(x[::-1])[::-1] for x in g]
    elif d == 0: g = [row(x) for x in g]
    else:
        cols = [[g[r][k] for r in range(4)] for k in range(4)]
        cols = [row(x) if d == 2 else row(x[::-1])[::-1] for x in cols]
        g = [[cols[k][r] for k in range(4)] for r in range(4)]
    return [x for r in g for x in r]
A = {L: set(np.fromfile(f'arr_union{"" if L == 0 else f"_L{L}"}.bin', '<u8').tolist()) for L in range(6)}
def read_level(c, L):
    # chain-shift the board from level L until it has no gap; return (level, listed)
    while True:
        G = 8 - L; pres = {e for e in c if 1 <= e < G}; j = next((l for l in range(1, G) if l not in pres), 0)
        if j == 0 or L == 5: break
        c = [e - 1 if e > j else e for e in c]; L += 1
    G = 8 - L; return L, canon([e if e >= G else 0 for e in c]) in A[L]
def children(c):
    for d in range(4):
        a = mv(c, d)
        if a == c: continue
        for i in range(16):
            if a[i] == 0: b = list(a); b[i] = 1; yield b
random.seed(1)
for L in (0, 3, 4):
    k = np.fromfile(f'keep9999v_L{L}.bin', [('k', '<u8'), ('v', '<f4'), ('m', '<f4')])
    G = 8 - L; idx = random.sample(range(len(k)), 3000); tot = {}; 
    for t in idx:
        c = dec(int(k['k'][t]))
        if {e for e in c if 1 <= e < G} != set(range(1, G)): continue
        for b in children(c):
            lv, ok = read_level(b, L); z = tot.setdefault(lv, [0, 0]); z[0] += 1; z[1] += (not ok)
    print(f'search on kept no-gap boards of level {L}: children read at level: ' + ', '.join(f'L{lv} {z[0]} ({z[1] / z[0]:.3f} unlisted)' for lv, z in sorted(tot.items())))
