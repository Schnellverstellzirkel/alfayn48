# data agent 2026-11-25: override stores from a repr_freesolve9 FREE_PI gain dump. args: T D I ('-' = no pool files). Stores in the f12pol
# format (key u64, best u8, near u8 = best; rank naming), live-move states only: certified (Q_L alt > Q_U live), loose (Q_L alt > Q_L live + 1e-2).
import numpy as np, sys
T, D, I = sys.argv[1:4]
if I != '-':
    b = np.fromfile(T + '_unk.bin', dtype='<u8'); print(len(b), 'boards without a live move')
    for i in range(0, len(b), 2000000): b[i:i + 2000000].tofile(f'{D}/pool{I}_%03d.bin' % (i // 2000000))
    print('written as', (len(b) + 1999999) // 2000000, f'pool files pool{I}_NNN.bin')
g = np.fromfile(T + '_gain.bin', dtype=np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4')]))
lv = (g['f'] & 1) == 1; has = lv & (g['a'] != 0); w = g['qu'] - g['ql']
print(len(g), 'states with policy weight,', int(lv.sum()), 'with a live move; live width quantiles 10/50/90 %:', np.percentile(w[lv], [10, 50, 90]).round(4) if lv.any() else '-')
def store(sel, name):
    r = np.zeros(int(sel.sum()), dtype=np.dtype([('k','<u8'),('best','u1'),('near','u1')])); r['k'] = g['k'][sel]; r['best'] = g['a'][sel]; r['near'] = g['a'][sel]
    r = r[np.argsort(r['k'], kind='stable')]; assert len(r) < 2 or (r['k'][1:] > r['k'][:-1]).all(); r.tofile(f'{T}_{name}.bin'); return len(r)
c = has & (g['qa'] > g['qu']); l2 = has & (g['qa'] > g['ql'] + 1e-2); l3 = has & (g['qa'] > g['ql'] + 1e-3)
print(f'certified overrides (Q_L alt > Q_U live): {store(c, "cert")}; loose 1e-2 (Q_L alt > Q_L live + 1e-2): {store(l2, "loose2")}; loose 1e-3: {int(l3.sum())}')
for nm, s in [('certified', c), ('loose 1e-2', l2)]:
    if s.any(): print(f'  {nm}: mean Q_L alt - Q_U live {(g["qa"][s] - g["qu"][s]).mean():+.4f}, mean Q_L alt - Q_L live {(g["qa"][s] - g["ql"][s]).mean():+.4f}')
