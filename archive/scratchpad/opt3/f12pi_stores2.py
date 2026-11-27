# data agent 2026-11-26: override stores and reach-weighted sizes from a repr_freesolve10 FREE_PI gain dump (27-byte records). arg: T.
# Stores (f12pol format: key u64, best u8, near u8 = best; rank naming) on live-move states only: T_cert.bin (Q_L alt > Q_U live) and
# T_loose2.bin (Q_L alt > Q_L live + 1e-2). Reach = policy weight from the 562 roots (sum 1 over the roots), so reach x margin is in
# win probability from the 30720 root; x100 = win points.
import numpy as np, sys
T = sys.argv[1]
g = np.fromfile(T + '_gain.bin', dtype=np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4'),('w','<f4')]))
lv = (g['f'] & 1) == 1; has = lv & (g['a'] != 0); wd = g['qu'] - g['ql']; w = g['w'].astype(np.float64); W = w.sum()
print(f'{len(g)} states with policy weight, reach mass {W:.2f} visits a root; on live moves {w[lv].sum() / W:.4f} of it, on f94 placeholders {w[~lv].sum() / W:.4f}')
for lo in [0.02]:
    print(f'reach share with a played-move width under {lo}: all {w[wd < lo].sum() / W:.4f}, live-move states {w[lv & (wd < lo)].sum() / max(w[lv].sum(), 1e-30):.4f} of their reach')
def store(sel, name):
    r = np.zeros(int(sel.sum()), dtype=np.dtype([('k','<u8'),('best','u1'),('near','u1')])); r['k'] = g['k'][sel]; r['best'] = g['a'][sel]; r['near'] = g['a'][sel]
    r = r[np.argsort(r['k'], kind='stable')]; assert len(r) < 2 or (r['k'][1:] > r['k'][:-1]).all(); r.tofile(f'{T}_{name}.bin'); return len(r)
c = has & (g['qa'] > g['qu']); l2 = has & (g['qa'] > g['ql'] + 1e-2)
print(f'certified overrides (Q_L alt > Q_U live): {store(c, "cert")}; loose 1e-2: {store(l2, "loose2")}')
m = (g['qa'] - g['qu']).astype(np.float64); gl = (g['qa'] - g['ql']).astype(np.float64)
if c.any():
    s = w[c] * m[c]; tot = s.sum(); o = np.argsort(-w[c]); k1 = max(1, len(o) // 100)
    print(f'certified, reach x proven margin (Q_L alt - Q_U live): {100 * tot:.4f} win points from the root; reach {w[c].sum():.5f}; top 1% of the certified states by reach ({k1} states) carry {100 * s[o[:k1]].sum():.4f} points ({s[o[:k1]].sum() / tot:.3f}); top 10 carry {100 * s[o[:10]].sum():.4f}')
    print(f'certified, reach x (Q_L alt - Q_L live): {100 * (w[c] * gl[c]).sum():.4f} points (not a bound: Q_L live is low)')
    q = np.argsort(-s)[:5]; print('  largest single terms (reach, margin):', [(float(w[c][i]), round(float(m[c][i]), 4)) for i in q])
if l2.any():
    print(f'loose 1e-2: reach {w[l2].sum():.5f}, reach x (Q_L alt - Q_L live) {100 * (w[l2] * gl[l2]).sum():.4f} points, reach x (Q_L alt - Q_U live) {100 * (w[l2] * m[l2]).sum():.4f} points')
