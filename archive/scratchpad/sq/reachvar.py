# the chained reach cut when gap boards close to the chain are stored unshifted: at level L (threshold G = 8 - L) a board whose lowest
# missing level j is at least G - 1 - D is stored at that level (D = 0: j = G - 1 only; k = 7 - D at the union scale); others shift.
# Per variant: the 99.99% cut per level and the end-to-end store. Writes keepv{k}_L{L}.bin per variant (16-byte records, value NaN, own mass),
# and rewrites keep9999_L{L}.bin as the sorted union of the base cut (its mass) and every variant's cut (mass 0 for boards not in the base cut).
import numpy as np, sys
exec(open(sys.argv[0].replace('reachvar.py', 'reachoos.py')).read().split('def chain(')[0])
def chainv(f, D):
    d = np.memmap(f, dtype=[('b', '<u8'), ('w', '<f8')], mode='r'); K = [[] for _ in range(LV)]; W = [[] for _ in range(LV)]; NJ = [[0.0, 0.0] for _ in range(LV)]
    for s in range(0, len(d), 1 << 22):
        c = np.array(d[s:s + (1 << 22)]); b = c['b']; w = c['w']
        E = np.stack([((b >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8) for i in range(16)], 1)
        for L in range(LV):
            G = 8 - L; p = presence(E, G); ng = p == (1 << (G - 1)) - 1
            j = np.zeros(len(E), np.int64)
            for lv in range(G - 1, 0, -1): j = np.where((p >> (lv - 1)) & 1 == 0, lv, j)
            st = ng | ((D is not None) & (j >= G - 1 - (D if D is not None else 0)) & ~ng) | (L == LV - 1)
            NJ[L][0] += w[ng].sum(); NJ[L][1] += w[st & ~ng].sum()
            if st.any(): K[L].append(canon(E[st])); W[L].append(w[st])
            E = E[~st]; w = w[~st]; j = j[~st]
            if len(E) == 0 or L == LV - 1: break
            E = np.where(E > j[:, None], E - 1, E).astype(np.int8)
    return [merge(K[L], W[L]) if K[L] else (np.zeros(0, np.uint64), np.zeros(0)) for L in range(LV)], NJ
f = 0.9999; out = sys.argv[2]; cuts = {}
for D in (None, 0, 1, 2):
    lv, NJ = chainv(sys.argv[1], D); k = 'base' if D is None else 7 - D; tot = 0; row = []; cuts[k] = []
    for L in range(LV):
        kk, w = lv[L]
        if len(kk) == 0: cuts[k].append((kk, w)); row.append(f'L{L} 0'); continue
        o = np.argsort(w)[::-1]; cs = np.cumsum(w[o]); n = int(np.searchsorted(cs, f * cs[-1])) + 1; sel = np.sort(o[:n]); cuts[k].append((kk[sel], w[sel])); tot += n
        row.append(f'L{L} {n} (mass {w.sum():.3f}, of it unshifted gap {NJ[L][1]:.3f})')
        if D is not None:
            rec = np.zeros(n, dtype=[('k', '<u8'), ('v', '<f4'), ('m', '<f4')]); rec['k'] = kk[sel]; rec['v'] = np.nan; rec['m'] = w[sel]; rec.tofile(f'{out}v{k}_L{L}.bin')
    print(f'variant {"base (shift every gap)" if D is None else f"k = {k} (store j >= {k} at the union scale, j >= G-1-{D} below)"}: store {tot} boards at {f}; ' + '; '.join(row), flush=True)
for L in range(LV):
    bk, bw = cuts['base'][L]; allk = np.unique(np.concatenate([cuts[k][L][0] for k in cuts]))
    m = np.zeros(len(allk), np.float32); pos = np.searchsorted(allk, bk); m[pos] = bw
    rec = np.zeros(len(allk), dtype=[('k', '<u8'), ('v', '<f4'), ('m', '<f4')]); rec['k'] = allk; rec['v'] = np.nan; rec['m'] = m; rec.tofile(f'{out}9999_L{L}.bin')
    print(f'level {L}: {len(allk)} boards in the union of the cuts ({len(bk)} in the base cut, the rest with mass 0)', flush=True)
