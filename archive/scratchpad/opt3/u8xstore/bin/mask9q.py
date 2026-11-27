# data agent 2026-11-27 16:10: mask9.py in bounded memory. (u64 board, f64 visit, u8 mask) dump -> 9-byte records (u64 canonical board,
# u8 mask) sorted by board, for the boards with visit >= 2^-x. One scan writes K bucket files cut at quantiles of a sample of the boards,
# then each bucket is sorted and appended. Same bytes as mask9.py (the dump has each board once). args: DUMP X OUT [K]
import numpy as np, sys, os
dt = np.dtype([('b', '<u8'), ('w', '<f8'), ('m', 'u1')]); r9 = np.dtype([('b', '<u8'), ('m', 'u1')])
d = np.memmap(sys.argv[1], dtype=dt, mode='r'); th = 2.0 ** -float(sys.argv[2]); out = sys.argv[3]; K = int(sys.argv[4]) if len(sys.argv) > 4 else 32
n = len(d); C = 10_000_000
smp = np.sort(np.array(d['b'][np.linspace(0, n - 1, min(n, 1_000_000)).astype(np.int64)]))
cuts = np.unique(smp[(len(smp) * np.arange(1, K)) // K]); nb = len(cuts) + 1
fs = [open(f'{out}.part{j}', 'wb') for j in range(nb)]; mass = 0.0; kept = 0
for i in range(0, n, C):
    c = np.array(d[i:i + C]); c = c[c['w'] >= th]; mass += float(c['w'].sum()); kept += len(c)
    sid = np.searchsorted(cuts, c['b'], side='right'); o = np.argsort(sid, kind='stable'); c = c[o]; sid = sid[o]
    st = np.searchsorted(sid, np.arange(nb + 1))
    for j in range(nb):
        if st[j + 1] > st[j]:
            x = c[st[j]:st[j + 1]]; r = np.empty(len(x), dtype=r9); r['b'] = x['b']; r['m'] = x['m']; fs[j].write(r.tobytes())
for f in fs: f.close()
o = open(out, 'wb'); n9 = 0; last = -1
for j in range(nb):
    p = f'{out}.part{j}'; x = np.fromfile(p, dtype=r9); os.remove(p)
    if len(x) == 0: continue
    x = x[np.argsort(x['b'], kind='stable')]
    assert (np.diff(x['b']) > 0).all() and x['m'].min() >= 1 and x['m'].max() <= 14 and int(x['b'][0]) > last; last = int(x['b'][-1])
    o.write(x.tobytes()); n9 += len(x)
o.close(); assert n9 == kept; print(out, n9, 'boards,', round(n9 * 4.48e-6, 1), 'MB at 4.48 bytes a board; visit mass', mass)
