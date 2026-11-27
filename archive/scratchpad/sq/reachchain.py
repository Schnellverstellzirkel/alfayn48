# the reach mass of data's closure (advised boards) carried down the chained gap shift. At level L (threshold G = 8 - L) a board has no gap
# when every level 1 .. G-1 is present among its tiles under 2^G; it is stored there. Otherwise j = the lowest missing level, every tile
# above j drops one exponent, and the image goes to level L + 1. Per level: the distinct canonical no-gap boards and how many carry
# 90 .. 99.999% of that level's mass; the end-to-end pruned store is the sum over levels at one cut.
import numpy as np, sys
d = np.memmap(sys.argv[1], dtype=[('b', '<u8'), ('w', '<f8')], mode='r'); N = len(d); LV = 6
idx = np.arange(16).reshape(4, 4); perms = []
for t in range(4):
    m = np.rot90(idx, t); perms += [m.flatten(), m.T.flatten()]
def presence(E, G):
    p = np.zeros(len(E), np.int64)
    for i in range(16): e = E[:, i]; p |= np.where((e >= 1) & (e < G), np.int64(1) << np.maximum(e - 1, 0), 0)
    return p
def canon(E):
    key = np.full(len(E), np.iinfo(np.uint64).max, np.uint64)
    for pm in perms:
        k = np.zeros(len(E), np.uint64)
        for i in range(16): k |= E[:, pm[i]].astype(np.uint64) << np.uint64(4 * i)
        key = np.minimum(key, k)
    return key
def compact(K, W):
    K = np.concatenate(K); W = np.concatenate(W); o = np.argsort(K, kind='stable'); K = K[o]; W = W[o]
    st = np.flatnonzero(np.r_[True, K[1:] != K[:-1]]); return [K[st]], [np.add.reduceat(W, st)]
K = [[] for _ in range(LV)]; W = [[] for _ in range(LV)]; mass = np.zeros(LV + 1); tot = 0.0
for s in range(0, N, 1 << 22):
    c = np.array(d[s:s + (1 << 22)]); b = c['b']; w = c['w']; tot += w.sum()
    E = np.stack([((b >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8) for i in range(16)], 1)
    for L in range(LV):
        G = 8 - L; p = presence(E, G); full = (1 << (G - 1)) - 1; ng = p == full
        if ng.any(): K[L].append(canon(E[ng])); W[L].append(w[ng]); mass[L] += w[ng].sum()
        E = E[~ng]; w = w[~ng]; p = p[~ng]
        if len(E) == 0: break
        if L == LV - 1: mass[LV] += w.sum(); break
        j = np.full(len(E), 0, np.int64)
        for lv in range(G - 1, 0, -1): j = np.where((p >> (lv - 1)) & 1 == 0, lv, j)
        E = np.where(E > j[:, None], E - 1, E).astype(np.int8)
    for L in range(LV):
        if sum(len(x) for x in K[L]) > 30_000_000: K[L], W[L] = compact(K[L], W[L])
print(f'{N} advised boards, mass {tot:.4f} per arrival')
cuts = (0.9, 0.99, 0.999, 0.9999, 0.99999); store = {f: 0 for f in cuts}
for L in range(LV):
    if not K[L]: print(f'level {L}: nothing'); continue
    k, w = compact(K[L], W[L]); ws = np.sort(w[0])[::-1]; cs = np.cumsum(ws); row = []
    for f in cuts: n = int(np.searchsorted(cs, f * cs[-1])) + 1; store[f] += n; row.append(f'{f}: {n}')
    print(f'level {L} (G {8 - L}): mass {mass[L]:.4f} ({100 * mass[L] / tot:.2f}%), {len(ws)} distinct no-gap boards; ' + ', '.join(row))
print(f'mass left with a gap below level {LV - 1}: {mass[LV]:.4f}')
print('end-to-end pruned store (sum over levels, each level cut at the same share of its own mass): ' + ', '.join(f'{f}: {store[f]}' for f in cuts))
