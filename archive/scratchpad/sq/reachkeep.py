# write the chained 99.99% cut of a closure: one file per level L (threshold G = 8 - L), 16-byte records (u64 canonical board at that level,
# f32 value = NaN until a solve fills it, f32 reach mass at that level), sorted by key
import numpy as np, sys
exec(open(sys.argv[0].replace('reachkeep.py', 'reachoos.py')).read().split('A = chain(')[0])
f = float(sys.argv[3]); out = sys.argv[2]; levels = chain(sys.argv[1]); tot = 0
for L, (k, w) in enumerate(levels):
    if len(k) == 0: continue
    o = np.argsort(w)[::-1]; cs = np.cumsum(w[o]); n = int(np.searchsorted(cs, f * cs[-1])) + 1; sel = np.sort(o[:n])
    rec = np.zeros(n, dtype=[('k', '<u8'), ('v', '<f4'), ('m', '<f4')]); rec['k'] = k[sel]; rec['v'] = np.nan; rec['m'] = w[sel]
    rec.tofile(f'{out}_L{L}.bin'); tot += n; print(f'level {L} (G {8 - L}): {n} boards, mass {w[sel].sum():.4f} of {w.sum():.4f}, written to {out}_L{L}.bin')
print(f'total {tot} boards')
