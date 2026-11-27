# networks agent 2026-11-26: exit afterstates and off-list boards (Lean's dumps, seeds 1 to 3) as netv inputs
import sys, numpy as np
C = sys.argv[1]
src = open(f'{C}/extract.py').read(); i = src.index('def row_left'); j = src.index('xv, bi, ev, sb'); exec(src[i:j])
xe, ye, xo, bo, yo = [], [], [], [], []
for s in (1, 2, 3):
    d = np.fromfile(f'{C}/seed{s}/exits.bin', np.uint8).reshape(-1, 17)
    xe += list(d[:, 8:16].copy().view(np.uint64).ravel()); ye += list(d[:, 16])
    d = np.fromfile(f'{C}/seed{s}/offlist.bin', np.uint8).reshape(-1, 9)
    for b, y in zip(d[:, :8].copy().view(np.uint64).ravel(), d[:, 8]):
        n = len(yo); yo.append(y); b = int(b)
        for m in range(4):
            a = mv(b, m)
            if a != b: xo.append(a); bo.append(n)
np.array(xe, np.uint64).tofile(f'{C}/xe.bin'); np.array(ye, np.uint8).tofile(f'{C}/ye.bin')
np.array(xo, np.uint64).tofile(f'{C}/xo.bin'); np.array(bo, np.int32).tofile(f'{C}/bo.bin'); np.array(yo, np.uint8).tofile(f'{C}/yo.bin')
print(f'exits {len(xe)} (win {np.mean(ye):.3f}), off-list visits {len(yo)} (win {np.mean(yo):.3f}), their legal afterstates {len(xo)}')
