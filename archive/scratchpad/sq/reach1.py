# the mass that data's closure (advised boards) sends one scale down through the gap shift: per gap board, j = the lowest of levels 1..7
# missing among the tiles under 256; every tile above j (free or chain) drops one exponent. Images are canonicalised (8 turns) and merged.
# Reports the images without a gap of their own at G 7 (levels 1..6 among tiles under 128) and the boards needed for 90 .. 99.999% of their mass.
import numpy as np, sys
d = np.memmap(sys.argv[1], dtype=[('b', '<u8'), ('w', '<f8')], mode='r'); N = len(d)
idx = np.arange(16).reshape(4, 4); perms = []
for t in range(4):
    m = np.rot90(idx, t); perms += [m.flatten(), m.T.flatten()]
def presence(E, top):
    p = np.zeros(len(E), np.int64)
    for i in range(16): e = E[:, i]; p |= np.where((e >= 1) & (e < top), np.int64(1) << np.maximum(e - 1, 0), 0)
    return p
K = []; W = []; m_gap = m_all = m_ng0 = m_ng1 = m_g1 = 0.0
for s in range(0, N, 1 << 23):
    c = np.array(d[s:s + (1 << 23)]); b = c['b']; w = c['w']; m_all += w.sum()
    E = np.stack([((b >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(16)], 1)
    p = presence(E, 8); gap = p != 127; m_ng0 += w[~gap].sum(); E = E[gap]; w = w[gap]; p = p[gap]; m_gap += w.sum()
    j = np.zeros(len(E), np.int64)
    for lv in range(7, 0, -1): j = np.where((p >> (lv - 1)) & 1 == 0, lv, j)
    E2 = np.where(E > j[:, None], E - 1, E)
    p2 = presence(E2, 7); ng = p2 == 63; m_ng1 += w[ng].sum(); m_g1 += w[~ng].sum(); E2 = E2[ng]; w = w[ng]
    key = np.full(len(E2), np.iinfo(np.uint64).max, np.uint64)
    for pm in perms:
        k = np.zeros(len(E2), np.uint64)
        for i in range(16): k |= E2[:, pm[i]].astype(np.uint64) << np.uint64(4 * i)
        key = np.minimum(key, k)
    K.append(key); W.append(w)
K = np.concatenate(K); W = np.concatenate(W); o = np.argsort(K, kind='stable'); K = K[o]; W = W[o]
st = np.flatnonzero(np.r_[True, K[1:] != K[:-1]]); WS = np.add.reduceat(W, st); nu = len(st)
WS = np.sort(WS)[::-1]; cs = np.cumsum(WS)
print(f'{N} advised boards, mass {m_all:.4f}: no gap {m_ng0:.4f}, with a gap {m_gap:.4f}; their images: no gap at G 7 {m_ng1:.4f}, a gap again {m_g1:.4f} (goes one more scale down)')
print(f'level-1 images without a gap: {nu} distinct canonical boards')
for f in (0.9, 0.99, 0.999, 0.9999, 0.99999):
    k = int(np.searchsorted(cs, f * cs[-1])) + 1; print(f'  {f}: {k} boards (mass >= {WS[k-1]:.3e})')
