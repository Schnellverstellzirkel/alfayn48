# out-of-sample test of the chained reach cut: carry the reach of two closures (A, B) down the chained gap shift; cut each level of A at
# the share f of its own mass; report the end-to-end store and how much of B's mass (visits per game) falls outside A's kept sets
import numpy as np, sys
idx = np.arange(16).reshape(4, 4); perms = []
for t in range(4):
    m = np.rot90(idx, t); perms += [m.flatten(), m.T.flatten()]
LV = 6
def presence(E, G):
    p = np.zeros(len(E), np.int64)
    for i in range(16): e = E[:, i].astype(np.int64); p |= np.where((e >= 1) & (e < G), np.int64(1) << np.maximum(e - 1, 0), 0)
    return p
def canon(E):
    key = np.full(len(E), np.iinfo(np.uint64).max, np.uint64)
    for pm in perms:
        k = np.zeros(len(E), np.uint64)
        for i in range(16): k |= E[:, pm[i]].astype(np.uint64) << np.uint64(4 * i)
        key = np.minimum(key, k)
    return key
def merge(K, W):
    K = np.concatenate(K); W = np.concatenate(W); o = np.argsort(K, kind='stable'); K = K[o]; W = W[o]
    st = np.flatnonzero(np.r_[True, K[1:] != K[:-1]]); return K[st], np.add.reduceat(W, st)
def chain(f):
    d = np.memmap(f, dtype=[('b', '<u8'), ('w', '<f8')], mode='r'); K = [[] for _ in range(LV)]; W = [[] for _ in range(LV)]
    for s in range(0, len(d), 1 << 22):
        c = np.array(d[s:s + (1 << 22)]); b = c['b']; w = c['w']
        E = np.stack([((b >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8) for i in range(16)], 1)
        for L in range(LV):
            G = 8 - L; p = presence(E, G); ng = p == (1 << (G - 1)) - 1
            if ng.any(): K[L].append(canon(E[ng])); W[L].append(w[ng])
            E = E[~ng]; w = w[~ng]; p = p[~ng]
            if len(E) == 0 or L == LV - 1: break
            j = np.zeros(len(E), np.int64)
            for lv in range(G - 1, 0, -1): j = np.where((p >> (lv - 1)) & 1 == 0, lv, j)
            E = np.where(E > j[:, None], E - 1, E).astype(np.int8)
    return [merge(K[L], W[L]) if K[L] else (np.zeros(0, np.uint64), np.zeros(0)) for L in range(LV)]
A = chain(sys.argv[1]); B = chain(sys.argv[2]); tb = sum(w.sum() for _, w in B)
for f in (0.999, 0.9999, 0.99999):
    store = 0; out = 0.0; ins = 0.0; row = []
    for L in range(LV):
        ka, wa = A[L]; kb, wb = B[L]
        if len(ka) == 0: continue
        o = np.argsort(wa)[::-1]; cs = np.cumsum(wa[o]); n = int(np.searchsorted(cs, f * cs[-1])) + 1; keep = np.sort(ka[o[:n]]); store += n
        hit = np.isin(kb, keep, assume_unique=False); ob = wb[~hit].sum(); out += ob; ins += (wa.sum() - cs[n - 1]); row.append(f'L{L} {n} kept, {ob:.3f} out')
    print(f'cut {f}: store {store} boards; B mass outside A\'s kept sets {out:.4f} of {tb:.2f} visits per game ({100 * out / tb:.3f}%); in sample {ins:.4f}; ' + '; '.join(row))
