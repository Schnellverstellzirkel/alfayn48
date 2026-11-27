"""leafread.py: THEORY 9.72's rule. Per a and sub-band: rms of V - R, with V = (C/a) ln(1 + (U/C)(e^a - 1)) the search value mapped back
and R the points the game made from the root; and the Brier score of W (won) against a logistic fit of W on V in that sub-band."""
import math, os
import numpy as np
N = os.path.dirname(os.path.abspath(__file__)); C = 239116.0
bands = [(32512, 32640), (32640, 32768), (32512, 32768)]
def logit_brier(v, w):
    x = (v - v.mean()) / (v.std() + 1e-9); b0, b1 = 0.0, 0.0
    for _ in range(50):
        p = 1 / (1 + np.exp(-(b0 + b1 * x))); g0 = (w - p).sum(); g1 = ((w - p) * x).sum()
        h00 = (p * (1 - p)).sum(); h01 = (p * (1 - p) * x).sum(); h11 = (p * (1 - p) * x * x).sum()
        det = h00 * h11 - h01 * h01
        if det <= 0: break
        b0 += (h11 * g0 - h01 * g1) / det; b1 += (h00 * g1 - h01 * g0) / det
    p = 1 / (1 + np.exp(-(b0 + b1 * x))); return float(((p - w) ** 2).mean())
print('a     ' + '  '.join(f'{lo}-{hi}: rms(V-R)  mean   Brier (n)' for lo, hi in bands))
for A in ('0', '-1', '-2', '-4', '-6', '-8'):
    f = f'{N}/lt_{A}.txt'
    if not os.path.exists(f): continue
    d = np.loadtxt(f); d = d[~np.isnan(d[:, 1])]
    a = float(A); s, u, r, w = d[:, 0], d[:, 1], d[:, 2], d[:, 3]
    v = u if a == 0 else (C / a) * np.log(np.maximum(1 + (u / C) * math.expm1(a), 1e-12))
    row = []
    for lo, hi in bands:
        m = (s >= lo) & (s < hi); e = v[m] - r[m]
        row.append(f'{math.sqrt((e * e).mean()):10.0f} {e.mean():8.0f} {logit_brier(v[m], w[m]):.4f} ({m.sum()})')
    print(f'{A:<5} ' + '  '.join(row))
