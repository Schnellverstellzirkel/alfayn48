# exact union clear minus keep on tech A's stray-band boards. Usage: band.py KEEP.bin band_empty.txt
# lines: shape game won k sum board clear keep played stepout. A move is the mean over its spawn boards (keep9999v_L0, canonical), a 32768 counts 1.
import sys, numpy as np
exec(open(sys.argv[0].replace('band.py', 'stray.py')).read().split('rows = []')[0].replace('sys.argv[1]', 'sys.argv[1]'))
R = []
for l in open(sys.argv[2]):
    f = l.split(); sh, g, won, kk, S = (int(x) for x in f[:5]); ca, ka = int(f[6], 16), int(f[7], 16); pl, so = int(f[8]), int(f[9])
    (vc, mc), (vk, mk) = aval(ca), aval(ka)
    R.append((sh, won, pl, so, -1 if vc is None else vc, -1 if vk is None else vk, mc, mk))
R = np.array(R)
import os; TOL = float(os.environ.get('TOL', '0'))
print(f'missing share allowed per afterstate {TOL}; {len(R)} lines; both afterstates fully valued on {((R[:, 6] == 0) & (R[:, 7] == 0)).sum()}')
for sh in (1, 2):
    for name, sel in [('all', np.ones(len(R), bool)), ('won', R[:, 1] == 1), ('lost', R[:, 1] == 0), ('clear moves the top tile', R[:, 3] == 1), ('clear keeps the top tile', R[:, 3] == 0),
                      ('played clear', R[:, 2] == 0), ('played keep', R[:, 2] == 1), ('played a third move', R[:, 2] == 2)]:
        s = sel & (R[:, 0] == sh); ok = s & (R[:, 6] <= TOL) & (R[:, 7] <= TOL) & (R[:, 4] >= 0) & (R[:, 5] >= 0)
        if s.sum() == 0: continue
        d = R[ok, 4] - R[ok, 5]
        print(f'shape {sh}, {name}: {s.sum()} boards, {ok.sum()} fully valued; exact clear minus keep mean {d.mean() if len(d) else float("nan"):+.4f}, clear better on {(d > 1e-4).sum()}, keep better on {(d < -1e-4).sum()}, equal {(np.abs(d) <= 1e-4).sum()}; mean clear {R[ok, 4].mean() if len(d) else float("nan"):.4f}, keep {R[ok, 5].mean() if len(d) else float("nan"):.4f}')
