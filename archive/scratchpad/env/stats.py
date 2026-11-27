# data agent: structure of the envelope table keep_env30656.pol (9-byte records: board u64, move u8; sorted by tile sum then board)
import numpy as np, sys, collections
p = '/mnt/steamlibrary/g2048math/tb/keep_env30656.pol'
r = np.memmap(p, dtype=np.dtype([('k', '<u8'), ('m', 'u1')]), mode='r')
n = len(r); print('records', n)
CH = 8_000_000
lay = collections.OrderedDict()   # tile sum -> [count, min, max]
dbits = np.zeros(65, np.int64); mv = np.zeros(4, np.int64)
prev_k = None; prev_s = None
ebits_gap = 0.0
for a in range(0, n, CH):
    c = np.array(r[a:a + CH]); k = c['k']; m = c['m']
    mv += np.bincount(m, minlength=4)[:4]
    s = np.zeros(len(k), np.int64)
    for i in range(16):
        e = ((k >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where(e > 0, 1 << e, 0)
    kk = k if prev_k is None else np.concatenate(([prev_k], k)); ss = s if prev_s is None else np.concatenate(([prev_s], s))
    d = (kk[1:] - kk[:-1]); same = ss[1:] == ss[:-1]
    dl = np.where(same, np.floor(np.log2(np.maximum(d, 1).astype(np.float64))).astype(np.int64) + 1, 64)
    dbits += np.bincount(dl, minlength=65)[:65]
    # Elias gamma on the gap: 2*floor(log2 d)+1 bits
    ebits_gap += float(np.sum(np.where(same, 2 * (dl - 1) + 1, 64)))
    for t in np.unique(s):
        sel = k[s == t]; e = lay.get(int(t))
        if e is None: lay[int(t)] = [len(sel), int(sel.min()), int(sel.max())]
        else: e[0] += len(sel); e[1] = min(e[1], int(sel.min())); e[2] = max(e[2], int(sel.max()))
    prev_k = k[-1]; prev_s = s[-1]
print('layers', len(lay), 'tile sums', min(lay), 'to', max(lay))
ef = sum(c * (2 + max(0, np.ceil(np.log2(max(hi - lo, 1) / c)))) for c, lo, hi in lay.values())
print('moves', mv.tolist(), 'entropy bits per move %.3f' % (-sum(x / n * np.log2(x / n) for x in mv if x)))
print('Elias-Fano keys: %.2f bits per board, %.3f GB with 2-bit moves' % (ef / n, (ef + 2 * n) / 8e9))
print('Elias gamma gaps: %.2f bits per board' % (ebits_gap / n))
cum = np.cumsum(dbits) / n
print('gap bit length quantiles: ' + ' '.join('%d:%.3f' % (b, cum[b]) for b in range(0, 65, 4)))
big = sorted(lay.items(), key=lambda x: -x[1][0])[:5]; print('largest layers', [(t, c) for t, (c, lo, hi) in big])
