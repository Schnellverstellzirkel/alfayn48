# data agent 2026-11-26 04:55: both guards on the overrides of iteration I (arg: I), joined by key. Q_L(alt) from SH (home-guarded exact
# leaf, stop boards without an exact value at 0), Q_U(live) from SB (dup-11 exact leaf, stop boards without an exact value at 1).
# A certificate stands where SH's best alternative has Q_L above SB's Q_U of the live move; the alternative is SH's own (the argmax of the
# lowest leaf). Writes itI_certs.bin (f12pol format: key u64, best u8, near u8 = best; rank naming), sorted by key.
import numpy as np, sys
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12pi'; I = sys.argv[1]
dt = np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4'),('w','<f4')])
L = {n: np.fromfile(f'{D}/it{I}{n}_gain.bin', dtype=dt) for n in ['B', 'H', 'SB', 'SH']}
for n in L: L[n] = L[n][np.argsort(L[n]['k'], kind='stable')]
for n in ['H', 'SB', 'SH']: assert (L[n]['k'] == L['B']['k']).all() and (L[n]['p'] == L['B']['p']).all(), f'closure of {n} differs'
b, h, sb, sh = L['B'], L['H'], L['SB'], L['SH']; w = b['w'].astype(np.float64)
lv = (b['f'] & 1) == 1; has = lv & (sh['a'] != 0)
c = lv & (b['a'] != 0) & (b['qa'] > b['qu']); st = has & (sh['qa'] > sb['qu'])
print(f'iteration {I}: certified under leaf B {int(c.sum())} ({100 * (w[c] * (b["qa"][c] - b["qu"][c])).sum():.4f} points); under both guards (home leaf and stop boards without an exact value at 0 and 1) {int(st.sum())}, {100 * (w[st] * (sh["qa"][st] - sb["qu"][st])).sum():.4f} points, reach {w[st].sum():.5f}')
print(f'  of them certified under B too {int((st & c).sum())}, with the same alternative as B {int((st & c & (sh["a"] == b["a"])).sum())}; B certificates that fall {int((c & ~st).sum())}')
if st.any():
    s = w[st] * (sh['qa'][st] - sb['qu'][st]); o = np.argsort(-w[st]); k1 = max(1, len(o) // 100); print(f'  top 1% by reach ({k1} states) carry {s[o[:k1]].sum() / s.sum():.3f} of the points')
lw = lv & (b['w'] > 0); print(f'  live-move width Q_U - Q_L of the played move, reach-weighted mean: B {np.average(b["qu"][lw] - b["ql"][lw], weights=w[lw]):.4f}, strict {np.average(sb["qu"][lw] - sh["ql"][lw], weights=w[lw]):.4f}')
r = np.zeros(int(st.sum()), dtype=np.dtype([('k','<u8'),('best','u1'),('near','u1')])); r['k'] = b['k'][st]; r['best'] = sh['a'][st]; r['near'] = sh['a'][st]
assert len(r) < 2 or (r['k'][1:] > r['k'][:-1]).all(); r.tofile(f'{D}/it{I}_certs.bin'); print(f'  store {D}/it{I}_certs.bin: {len(r)} records')
