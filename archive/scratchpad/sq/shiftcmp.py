# exponent shift test: G=4 state s against the G=5 state with every tile one exponent higher (no free 2s)
import numpy as np, sys
dt = np.dtype([('p', 'u1'), ('h', '<u2'), ('x', '<u4'), ('v', '<f4'), ('q', '<f4', (4,)), ('r', '<f4')])
A = np.fromfile(sys.argv[1], dt); B = np.fromfile(sys.argv[2], dt)
N = 4 ** 11
ia = A['p'].astype(np.int64) * N + A['x']; ib = B['p'].astype(np.int64) * N + B['x']
oa = np.argsort(ia); ob = np.argsort(ib); A = A[oa]; B = B[ob]
assert (np.sort(ia) == np.sort(ib)).all(), 'state sets differ'
qa, qb = A['q'].astype(float), B['q'].astype(float)
la, lb = qa >= 0, qb >= 0
print(f'{len(A)} pairs; legal sets equal on {(la == lb).all(1).mean()*100:.3f}%')
has = la.any(1)
ba = np.where(la, qa, -1).max(1); bb = np.where(lb, qb, -1).max(1)
OA = la & (qa >= ba[:, None] - 1e-6); OB = lb & (qb >= bb[:, None] - 1e-6)
da = np.where(la, qa, -9).argmax(1); db = np.where(lb, qb, -9).argmax(1)
same_arg = (da == db) & has
a_ok_in_b = OB[np.arange(len(A)), da] & has      # the G=4 exact move is exact at G=5
share_sets = (OA == OB).all(1) & has
rel = has & (la.sum(1) >= 2) & (OA.sum(1) < la.sum(1))
dv = np.abs(B['v'].astype(float) - A['v'].astype(float))
ra, rb = A['r'].astype(float), B['r'].astype(float)
def rep(name, m):
    print(f'{name:58s} all {100*m[has].mean():6.2f}%  decision-relevant {100*m[rel].mean():6.2f}%  G4-reach-weighted {100*(ra*m).sum()/ra[has].sum():6.2f}%  G5-reach-weighted {100*(rb*m).sum()/max(rb[has].sum(),1e-12):6.2f}%')
rep('same argmax', same_arg); rep('G=4 exact move is exact at G=5', a_ok_in_b); rep('same set of exact moves', share_sets)
for nm, w in [('uniform', np.ones(len(A))), ('G4 reach', ra), ('G5 reach', rb)]:
    w = w * has; print(f'value change |v5 - v4| ({nm}): mean {(w*dv).sum()/w.sum():.5f}, v4 mean {(w*A["v"]).sum()/w.sum():.5f}, v5 mean {(w*B["v"]).sum()/w.sum():.5f}')
print('quantiles of |v5 - v4| over states with a move:', np.quantile(dv[has], [0.5, 0.9, 0.99, 1.0]).round(5))
# where the move changes: by layer of G=4 and by the value gap
chg = has & ~a_ok_in_b
print(f'states where the G=4 move loses at G=5: {chg.sum()}; mean loss {np.mean(bb[chg] - qb[chg, da[chg]]):.5f}; reached at G4 {(chg & (ra > 0)).sum()}, at G5 {(chg & (rb > 0)).sum()}')
