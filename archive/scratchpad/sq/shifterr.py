# the gap shift's error on real union boards: a board kept at level L whose lowest missing free level j is set, its exact value at L,
# and the exact value of its image (tiles above j one lower, canonical) at level L + 1 where that image is kept. By distance G - j and
# the count at j - 1 (j = 1: empty cells), weighted by each variant's own reach mass. Usage: shifterr.py DIR L
import numpy as np, sys
exec(open(sys.argv[0].replace('shifterr.py', 'reachoos.py')).read().split('def chain(')[0])
D = sys.argv[1]; L = int(sys.argv[2]); G = 8 - L
dt = [('k', '<u8'), ('v', '<f4'), ('m', '<f4')]
a = np.fromfile(f'{D}/keep9999v_L{L}.bin', dt); b = np.fromfile(f'{D}/keep9999v_L{L + 1}.bin', dt)
print(f'level {L} (G = {G}): {len(a)} kept boards, {np.isnan(a["v"]).sum()} without a value; level {L + 1}: {len(b)}, {np.isnan(b["v"]).sum()} without a value')
E = np.stack([((a['k'] >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8) for i in range(16)], 1)
p = presence(E, G); j = np.zeros(len(E), np.int64)
for lv in range(G - 1, 0, -1): j = np.where((p >> (lv - 1)) & 1 == 0, lv, j)
gap = j > 0
Ei = np.where(E > j[:, None], E - 1, E).astype(np.int8)
ci = canon(Ei[gap]); pos = np.searchsorted(b['k'], ci); pos = np.minimum(pos, len(b) - 1); hit = b['k'][pos] == ci
vi = np.full(gap.sum(), np.nan); vi[hit] = b['v'][pos[hit]]
cnt = np.array([(E[gap] == (jj - 1)).sum() for jj in range(1, 1)]) if False else None
jg = j[gap]; Eg = E[gap]; c = np.minimum((Eg == (jg - 1)[:, None]).sum(1), 3); ve = a['v'][gap].astype(np.float64)
for k in (7, 6, 5):
    import os
    if not os.path.exists(f'{D}/keepv{k}_L{L}.bin'): continue
    kv = np.fromfile(f'{D}/keepv{k}_L{L}.bin', dt); w = np.zeros(len(a)); ps = np.searchsorted(a['k'], kv['k']); w[ps] = kv['m']; wg = w[gap]
    tot = wg.sum(); ok = hit & ~np.isnan(ve) & ~np.isnan(vi)
    print(f'  variant k = {k} (d = {8 - k}): gap boards stored at this level {(wg > 0).sum()} with mass {tot:.4f}; image found with values on {wg[ok].sum() / max(tot, 1e-30):.4f} of that mass')
    for dd in range(1, G):
        for cc in range(4):
            s = ok & (G - jg == dd) & (c == cc) & (wg > 0)
            if wg[s].sum() <= 0: continue
            dv = vi[s] - ve[s]; ww = wg[s]; mu = np.average(dv, weights=ww); sd = np.sqrt(np.average((dv - mu) ** 2, weights=ww)); pos_ = ww[dv > 1e-6].sum() / ww.sum()
            lr = np.log(np.maximum(1 - vi[s], 1e-6) / np.maximum(1 - ve[s], 1e-6))
            print(f'    distance {dd} (j = {G - dd}), {cc}{"+" if cc == 3 else ""} at level {G - dd - 1}: {s.sum()} boards, mass {ww.sum():.4f}, image minus exact: mean {mu:+.5f}, sd {sd:.5f}, mean abs {np.average(np.abs(dv), weights=ww):.5f}, after removing the mean {np.average(np.abs(dv - mu), weights=ww):.5f}, image above exact on {pos_:.3f} of the mass; exact mean {np.average(ve[s], weights=ww):.4f}; loss ratio (1 - image)/(1 - exact) median {np.exp(np.median(lr)):.1f}')
# the tail: how much of the shift's error sits on boards whose image is far below the exact value
print('  tail (variant mass of each distance, all counts):')
for k in (7, 6, 5):
    import os
    if not os.path.exists(f'{D}/keepv{k}_L{L}.bin'): continue
    kv = np.fromfile(f'{D}/keepv{k}_L{L}.bin', dt); w = np.zeros(len(a)); ps = np.searchsorted(a['k'], kv['k']); w[ps] = kv['m']; wg = w[gap]; ok = hit & ~np.isnan(ve) & ~np.isnan(vi) & (wg > 0)
    for dd in range(1, G):
        s = ok & (G - jg == dd)
        if s.sum() == 0: continue
        dv = vi[s] - ve[s]; ww = wg[s]; E1 = (ww * np.abs(dv)).sum()
        row = []
        for t in (0.01, 0.05, 0.1, 0.3, 0.5):
            q = np.abs(dv) > t; row.append(f'|err| > {t}: {q.mean():.4f} of boards, {ww[q].sum() / ww.sum():.4f} of mass, {(ww[q] * np.abs(dv[q])).sum() / max(E1, 1e-30):.3f} of the error')
        big = dv < -0.5
        print(f'    d = {8 - k} store, distance {dd}: {s.sum()} boards, error mass {E1:.4f}; ' + '; '.join(row) + f'; image value on boards with err < -0.5: mean {np.average(vi[s][big], weights=ww[big]) if big.any() else float("nan"):.3f}')
# can the read see its own failure? split by the image value alone (known at play time)
print('  by the image value (d = 1 store, all distances):')
kv = np.fromfile(f'{D}/keepv7_L{L}.bin', dt); w = np.zeros(len(a)); ps = np.searchsorted(a['k'], kv['k']); w[ps] = kv['m']; wg = w[gap]; ok = hit & ~np.isnan(ve) & ~np.isnan(vi) & (wg > 0)
dv = vi[ok] - ve[ok]; ww = wg[ok]; E1 = (ww * np.abs(dv)).sum(); im = vi[ok]; ex = ve[ok]
for t in (0.1, 0.3, 0.5, 0.7, 0.9, 0.95, 0.99):
    q = im < t
    print(f'    image < {t}: {q.mean():.4f} of boards, {ww[q].sum() / ww.sum():.4f} of mass, {(ww[q] * np.abs(dv[q])).sum() / E1:.3f} of the error; exact there: mean {np.average(ex[q], weights=ww[q]) if q.any() else float("nan"):.3f}, above 0.9 on {ww[q & (ex > 0.9)].sum() / max(ww[q].sum(), 1e-30):.3f} of that mass')
