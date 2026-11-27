# data agent 2026-11-26 06:20: certified overrides of the late free11 window, iteration I (arg: I), joined by key: Q_L(alt) from SH
# (home-guarded exact leaf, stop boards without an exact value at 0), Q_U(live) from SB (dup-11 exact leaf, those boards at 1); the
# alternative is SH's own. Split by stage: free11 keys hold three masked walls (15), free12 keys four. Writes f11pi/itI_certs.bin
# (f12pol format: key u64, best u8, near u8 = best; rank naming), sorted by key, live-move states only.
import numpy as np, sys
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11pi'; I = sys.argv[1]
dt = np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4'),('w','<f4')])
sb, sh = [np.fromfile(f'{D}/it{I}{n}_gain.bin', dtype=dt) for n in ['SB', 'SH']]; sb = sb[np.argsort(sb['k'], kind='stable')]; sh = sh[np.argsort(sh['k'], kind='stable')]
assert (sb['k'] == sh['k']).all() and (sb['p'] == sh['p']).all(), 'closures differ'
w = sb['w'].astype(np.float64); lv = (sb['f'] & 1) == 1; st = lv & (sh['a'] != 0) & (sh['qa'] > sb['qu']); m = (sh['qa'] - sb['qu']).astype(np.float64)
k15 = sum(((sb['k'] >> np.uint64(4 * i)) & np.uint64(15)) == 15 for i in range(16)); W = w.sum()
print(f'iteration {I}: {len(sb)} states with policy weight, reach {W:.2f} visits a root, on live moves {w[lv].sum() / W:.4f}; free11 states {int((k15 == 3).sum())}, free12 {int((k15 == 4).sum())}')
for nm, s in [('all', st), ('free11', st & (k15 == 3)), ('free12', st & (k15 == 4))]:
    print(f'  certified under both guards, {nm}: {int(s.sum())}, {100 * (w[s] * m[s]).sum():.4f} proven win points from the root, reach {w[s].sum():.5f}')
lw = lv & (w > 0); print(f'  live-move width Q_U - Q_L (strict), reach-weighted mean: free11 {np.average((sb["qu"] - sh["ql"])[lw & (k15 == 3)], weights=w[lw & (k15 == 3)]):.4f}, free12 {np.average((sb["qu"] - sh["ql"])[lw & (k15 == 4)], weights=w[lw & (k15 == 4)]):.4f}')
r = np.zeros(int(st.sum()), dtype=np.dtype([('k','<u8'),('best','u1'),('near','u1')])); r['k'] = sb['k'][st]; r['best'] = sh['a'][st]; r['near'] = sh['a'][st]
assert len(r) < 2 or (r['k'][1:] > r['k'][:-1]).all(); r.tofile(f'{D}/it{I}_certs.bin'); print(f'  store {D}/it{I}_certs.bin: {len(r)} records')
