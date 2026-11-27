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
def compact(K, W, S):
    K = np.concatenate(K); W = np.concatenate(W); S = np.concatenate(S); z = (K << np.uint64(0)) ; o = np.lexsort((S, K)); K = K[o]; W = W[o]; S = S[o]
    st = np.flatnonzero(np.r_[True, (K[1:] != K[:-1]) | (S[1:] != S[:-1])]); return [K[st]], [np.add.reduceat(W, st)], [S[st]]
K = [[] for _ in range(LV)]; W = [[] for _ in range(LV)]; SS = [[] for _ in range(LV)]; mass = np.zeros(LV + 1); tot = 0.0
S0 = 32512; DEL = (0, 8, 28, 68)
for s in range(0, N, 1 << 22):
    c = np.array(d[s:s + (1 << 22)]); b = c['b']; w = c['w']; tot += w.sum()
    E = np.stack([((b >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8) for i in range(16)], 1)
    ts = np.zeros(len(b), np.int64)
    for i in range(16): e = ((b >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); ts += np.where(e > 0, np.int64(1) << e, 0)
    dl = np.minimum((ts - S0) // 4, 20).astype(np.int8)
    for L in range(LV):
        G = 8 - L; p = presence(E, G); full = (1 << (G - 1)) - 1; ng = p == full
        if ng.any(): K[L].append(canon(E[ng])); W[L].append(w[ng]); SS[L].append(dl[ng]); mass[L] += w[ng].sum()
        E = E[~ng]; w = w[~ng]; p = p[~ng]; dl = dl[~ng]
        if len(E) == 0: break
        if L == LV - 1: mass[LV] += w.sum(); break
        j = np.full(len(E), 0, np.int64)
        for lv in range(G - 1, 0, -1): j = np.where((p >> (lv - 1)) & 1 == 0, lv, j)
        E = np.where(E > j[:, None], E - 1, E).astype(np.int8)
    for L in range(LV):
        if sum(len(x) for x in K[L]) > 30_000_000: K[L], W[L], SS[L] = compact(K[L], W[L], SS[L])
print(f'{N} advised boards, mass {tot:.4f} per arrival')
cuts = (0.99, 0.999, 0.9999); KK = [compact(K[L], W[L], SS[L]) if K[L] else None for L in range(LV)]
for dd in DEL:
    q = dd // 4; store = {f: 0 for f in cuts}; mm = 0.0; parts = []
    for L in range(LV):
        if KK[L] is None: continue
        k, w, sv = KK[L][0][0], KK[L][1][0], KK[L][2][0]; m = sv >= q; k = k[m]; w = w[m]
        if len(k) == 0: continue
        st = np.flatnonzero(np.r_[True, k[1:] != k[:-1]]); ws = np.sort(np.add.reduceat(w, st))[::-1]; cs = np.cumsum(ws); mm += cs[-1]
        for f in cuts: store[f] += int(np.searchsorted(cs, f * cs[-1])) + 1
    print(f'tile sum {S0 + dd} and up (depth from the arrival {dd // 4} to {dd // 2} moves and more): mass {mm:.4f} ({100 * mm / tot:.1f}%); stored cut ' + ', '.join(f'{f}: {store[f]}' for f in cuts))
