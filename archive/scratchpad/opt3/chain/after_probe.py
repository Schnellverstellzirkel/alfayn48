# data agent 2026-11-27 09:55: checks and per-entry values after the sq8y probe re-solve (options 1 and 2).
import numpy as np, sys
S = sys.argv[1]; P = {}
for l in open(f'{S}/chain/sq8y_probe_vals.txt'):
    p = l.split()
    if len(p) >= 2: P[int(p[0], 16)] = float(p[1])
print(len(P), 'probe values')
old = [l.split() for l in open(f'{S}/../sq8y_vals.txt')]; d = [abs(P[int(x[0], 16)] - float(x[1])) for x in old if int(x[0], 16) in P]
print(f'regression on 11-17 first_32640p: {len(d)} of {len(old)} boards valued, max |diff| {max(d):.2e}, equal to 6 digits on {sum(x < 5e-7 for x in d)}')
tie = {int(l.split()[0], 16): float(l.split()[1]) for l in open(f'{S}/sqz/sq8y_tie_vals.txt')}; e = np.fromfile(f'{S}/sqz/entries.bin', '<u8')
dd = [abs(P[int(b)] - tie[int(b)]) for b in e if int(b) in P]; print(f'stack5 entries: probe against the tie closure: {len(dd)} of {len(e)}, mean probe {np.mean([P[int(b)] for b in e if int(b) in P]):.4f}, max |diff| {max(dd):.2e}')
L = np.fromfile('/mnt/steamlibrary/g2048math/lean_sq/entry32640.bin', '<u8'); v = np.array([P.get(int(b), np.nan) for b in L])
with open(f'{S}/chain/entry32640_sq8y.txt', 'w') as f:
    f.write('# data agent 2026-11-27: sq8y exact value of each board of lean_sq/entry32640.bin, in its order (nan: not in sq8y)\n')
    for b, x in zip(L, v): f.write(f'{int(b):016x} {x:.6f}\n')
ok = ~np.isnan(v); print(f'base-trace entries: {ok.sum()} of {len(L)} in sq8y, mean exact value {v[ok].mean():.4f}; quantiles 5 25 50 75 95: {np.round(np.percentile(v[ok], [5, 25, 50, 75, 95]), 4)}')
for lo, hi in [(0, .5), (.5, .7), (.7, .8), (.8, .85), (.85, .88), (.88, .9), (.9, 1.01)]:
    m = ok & (v >= lo) & (v < hi); print(f'  V {lo:.2f} to {hi:.2f}: {m.sum()} entries ({m.sum() / ok.sum():.3f}), mean {v[m].mean() if m.any() else float("nan"):.4f}')
