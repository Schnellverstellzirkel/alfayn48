# data agent 2026-11-25: architecture's 92 narrower sets. Hypothesis: uni8q's mask compares afterstate values on blku's u16 grid
# (pass_a stores T::of(mean over spawns)), while the store compares the unrounded mean. Recompute the four afterstate values of the
# sample boards from solve A's values (cut + fringe), unrounded and rounded to u16, and print both margins.
import sys, numpy as np
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3'
dt = [('b', '<u8'), ('v', '<f8')]
tabs = [np.fromfile(f'{S}/cut32512_eps9999_A.bin', dtype=dt), np.fromfile(f'{S}/cut32512_epsfringe_A.bin', dtype=dt)]
for t in tabs: assert np.all(t['b'][1:] > t['b'][:-1])
M = (1 << 64) - 1
def fsym(b, k):
    if k & 4:
        a = (b & 0xF0F00F0FF0F00F0F) | ((b & 0x0000F0F00000F0F0) << 12) | ((b & 0x0F0F00000F0F0000) >> 12)
        b = (a & 0xFF00FF0000FF00FF) | ((a & 0x00FF00FF00000000) >> 24) | ((a & 0x00000000FF00FF00) << 24)
    if k & 1: b = ((b & 0xF000F000F000F000) >> 12) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x000F000F000F000F) << 12)
    if k & 2: b = (b >> 48) | ((b >> 16) & 0xFFFF0000) | ((b << 16) & 0xFFFF00000000) | ((b << 48) & M)
    return b & M
def canon(b): return min(fsym(b, k) for k in range(8))
def V(b):
    k = canon(b)
    for t in tabs:
        i = np.searchsorted(t['b'], np.uint64(k))
        if i < len(t) and int(t['b'][i]) == k: return np.float32(t['v'][i])
    return np.float32(0.0)
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def pack(c): return sum(int(x) << (4 * i) for i, x in enumerate(c))
def slide(line):  # toward index 0
    t = [x for x in line if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
def mv(b, d):  # 4 directions: rows toward low nibble, rows toward high, columns toward low, columns toward high
    c = cells(b); o = [0] * 16
    for r in range(4):
        idx = [4 * r + j for j in range(4)] if d < 2 else [r + 4 * j for j in range(4)]
        if d % 2: idx = idx[::-1]
        for p, x in zip(idx, slide([c[p] for p in idx])): o[p] = x
    return pack(o)
p2, p4 = np.float32(0.9), np.float32(0.1)
eps = np.float32(0.0002)
for line in open(sys.argv[1]):
    if 'board' not in line: continue
    w = line.split(); b = int(w[w.index('board') + 1], 16); arch = float(w[1])
    av, ar = [], []
    for d in range(4):
        af = mv(b, d)
        if af == b: av.append(None); ar.append(None); continue
        if any(x == 15 for x in cells(af)): av.append(np.float32(1)); ar.append(np.float32(1)); continue
        acc = np.float32(0); ne = 0
        for i in range(16):
            if (af >> (4 * i)) & 15: continue
            ne += 1; acc = np.float32(acc + p2 * V(af | 1 << (4 * i))); acc = np.float32(acc + p4 * V(af | 2 << (4 * i)))
        x = np.float32(acc * np.float32(1.0 / ne)); av.append(x)
        ar.append(np.float32(np.uint16(np.float32(x * np.float32(65535.0) + np.float32(0.5))) * np.float32(1.0 / 65535.0)))
    legal = [d for d in range(4) if av[d] is not None]
    bu = max(av[d] for d in legal); br = max(ar[d] for d in legal)
    mu = sorted((float(bu - av[d]) for d in legal if bu - av[d] > 0))
    mr = {d: float(br - ar[d]) for d in legal}
    near = [m for m in mu if abs(m - arch) < 2e-6]
    print(f'{b:016x} arch margin {arch:.6f} | unrounded margins {[round(m, 6) for m in mu]} match {len(near) > 0}'
          f' | u16 margins {[round(mr[d], 6) for d in legal]} allowed on u16 {sum(ar[d] >= br - eps for d in legal)} of {len(legal)}, unrounded {sum(av[d] >= bu - eps for d in legal)}')
