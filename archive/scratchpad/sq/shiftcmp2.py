# exponent shift test, lean memory: G=4 state s against the G=5 state with every tile one exponent higher (no free 2s)
import numpy as np, sys
dt = np.dtype([('p', 'u1'), ('h', '<u2'), ('x', '<u4'), ('v', '<f4'), ('q', '<f4', (4,)), ('r', '<f4')])
N = 4 ** 11
A = np.fromfile(sys.argv[1], dt); pos = np.empty(4 * N, np.int32); pos[A['p'].astype(np.int64) * N + A['x']] = np.arange(len(A), dtype=np.int32)
B = np.fromfile(sys.argv[2], dt); idx = pos[B['p'].astype(np.int64) * N + B['x']]; del pos
qa = A['q'][idx]; va = A['v'][idx]; ra = A['r'][idx]; del A
qb = B['q']; vb = B['v']; rb = B['r']; del B
la, lb = qa >= 0, qb >= 0; has = la.any(1)
ba = np.where(la, qa, -1).max(1); bb = np.where(lb, qb, -1).max(1)
da = np.where(la, qa, -9).argmax(1); n = len(qa)
ok = (qb[np.arange(n), da] >= bb - 1e-6) & has
rel = has & (la.sum(1) >= 2) & ((la & (qa >= ba[:, None] - 1e-6)).sum(1) < la.sum(1))
dv = np.abs(vb.astype(np.float64) - va)
print(f'{n} pairs. G=4 exact move exact at G=5: all {100*ok[has].mean():.2f}%, decision-relevant {100*ok[rel].mean():.2f}%, '
      f'G4-reach-weighted {100*(ra*ok).sum()/ra[has].sum():.2f}%, G5-reach-weighted {100*(rb*ok).sum()/rb[has].sum():.2f}%')
for nm, w in [('uniform', np.ones(n, np.float32)), ('G4 reach', ra), ('G5 reach', rb)]:
    w = w * has; print(f'value change |v5 - v4| ({nm}): mean {(w*dv).sum()/w.sum():.6f}; v4 mean {(w*va).sum()/w.sum():.5f}, v5 mean {(w*vb).sum()/w.sum():.5f}')
print('quantiles of |v5 - v4| (0.5, 0.9, 0.99, max):', np.quantile(dv[has], [0.5, 0.9, 0.99, 1.0]).round(6))
chg = has & ~ok; loss = bb[chg] - qb[chg, da[chg]]
print(f'states where the G=4 move loses at G=5: {chg.sum()}; loss mean {loss.mean():.6f}, median {np.median(loss):.6f}, max {loss.max():.5f}; reached at G=4 {(chg & (ra > 0)).sum()}, reached at G=5 {(chg & (rb > 0)).sum()} of {(has & (rb > 0)).sum()} G=5-reached pairs')
