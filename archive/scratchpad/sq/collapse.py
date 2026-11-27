# model 4, the collapse after 31744: at the first board whose tiles below 1024 sum to 1024 or more, the spawn-free
# collapse distance d (fewest moves, no spawns, to a board with a second 1024 or a merged one), the real delay, win by d
import numpy as np, glob, collections, sys
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
def slide(r):
    t = [x for x in r if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
L = {}; R = {}
for v in range(65536):
    r = [(v >> (4 * i)) & 15 for i in range(4)]
    a = slide(r); b = slide(r[::-1])[::-1]
    L[v] = sum(x << (4 * i) for i, x in enumerate(a)); R[v] = sum(x << (4 * i) for i, x in enumerate(b))
def rows(b): return [(b >> (16 * k)) & 0xFFFF for k in range(4)]
def tr(b):
    o = 0
    for i in range(16):
        r, c = divmod(i, 4); o |= ((b >> (4 * i)) & 15) << (4 * (4 * c + r))
    return o
def moves(b):
    out = []
    for T in (L, R):
        n = sum(T[r] << (16 * k) for k, r in enumerate(rows(b)))
        if n != b: out.append(n)
        t = tr(b); n = tr(sum(T[r] << (16 * k) for k, r in enumerate(rows(t))))
        if n != b: out.append(n)
    return out
def cnt(b, e): return sum(((b >> (4 * i)) & 15) == e for i in range(16))
def goal(b): return cnt(b, 10) >= 2 or cnt(b, 11) >= 2 or max((b >> (4 * i)) & 15 for i in range(16)) >= 15
def dist(b, dmax=16):
    fr = {b}; seen = {b}
    for d in range(dmax + 1):
        if any(goal(x) for x in fr): return d
        nx = set()
        for x in fr:
            for y in moves(x):
                if y not in seen: seen.add(y); nx.add(y)
        fr = nx
        if not fr: return 99
    return 99
for name, pat in (('ours', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    byd = collections.defaultdict(lambda: [0, 0]); delay = collections.defaultdict(list); ng = nreach = 0; lostpre = 0
    files = sorted(glob.glob(pat))[:int(sys.argv[1]) if len(sys.argv) > 1 else None]
    for f in files:
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 6: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int8); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
            alt = s[0] == s[1]; G = g[0::2] if alt else g; B = c[0::2] if alt else c
            ok = np.all([(B == k).any(1) for k in range(10, 15)], axis=0) & (B.max(1) < 15); i0 = np.flatnonzero(ok)
            if len(i0) == 0: continue
            ng += 1; won = bool(B.max() >= 15); S = B[i0[0]:]
            small = np.where((S > 0) & (S < 10), 1 << np.clip(S, 0, 9).astype(np.int64), 0).sum(1)
            k = np.flatnonzero(small >= 1024)
            if len(k) == 0: lostpre += (not won); continue
            nreach += 1; j = k[0]; b = int(G[i0[0] + j])
            dd = dist(b)
            col = [t for t in range(j, len(S)) if (S[t] == 10).sum() >= 2 or (S[t] == 11).sum() >= 2 or S[t].max() >= 15]
            dl = col[0] - j if col else -1
            q = byd[dd]; q[0] += 1; q[1] += won; delay[dd].append((dl, won))
    print(f'{name}: {ng} games reach 31744; {ng - nreach} never reach a small sum of 1024 ({lostpre} of them lost); {nreach} reach it')
    for dd in sorted(byd):
        q = byd[dd]; D = delay[dd]; c1 = [x for x, w in D if x >= 0]
        print(f'  collapse distance {dd if dd < 99 else ">16":>3}: {q[0]:5d} games, won {100*q[1]/q[0]:5.1f}%, real delay to the second 1024: median {np.median(c1) if c1 else -1:5.0f} moves, never collapsed {sum(x < 0 for x, w in D)}')
    sys.stdout.flush()
