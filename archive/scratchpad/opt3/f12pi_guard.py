# data agent 2026-11-26 03:40: cascade guard on the certified overrides of iteration I (arg: I). Q_L(alt) is recomputed with the
# home-guarded exact leaf (itIH: the --dup 11 win counts only in the 16 two-2048 formations real play converts at 99.5% or more, other
# doubled boards 0); a certificate stands only if that Q_L(alt) still beats Q_U(live) under the plain dup-11 leaf (itIB). Writes
# itIB_certg.bin (f12pol format) and prints the dropped count and the reach-weighted size of what stands.
import numpy as np, sys
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12pi'; I = sys.argv[1]
dt = np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4'),('w','<f4')])
b = np.fromfile(f'{D}/it{I}B_gain.bin', dtype=dt); h = np.fromfile(f'{D}/it{I}H_gain.bin', dtype=dt)
b = b[np.argsort(b['k'], kind='stable')]; h = h[np.argsort(h['k'], kind='stable')]; assert (b['k'] == h['k']).all() and (b['p'] == h['p']).all(), 'closures differ'
# the best alternative by Q_L can change with the leaf: the guard needs Q_L,home of B's alternative, so a state whose H alternative differs is dropped
same = b['a'] == h['a']; print(f'states where the best alternative differs between the leaves: {int((~same).sum())}')
h = h.copy(); h['qa'] = np.where(same, h['qa'], -1.0)
lv = (b['f'] & 1) == 1; has = lv & (b['a'] != 0); w = b['w'].astype(np.float64)
c = has & (b['qa'] > b['qu']); g = c & (h['qa'] > b['qu']); l2 = has & (b['qa'] > b['ql'] + 1e-2); l2g = l2 & (h['qa'] > b['ql'] + 1e-2)
print(f'iteration {I}: certified {int(c.sum())}, standing under the home cascade guard {int(g.sum())}, dropped {int((c & ~g).sum())}')
print(f'  reach x proven margin: all certified {100 * (w[c] * (b["qa"][c] - b["qu"][c])).sum():.4f} points, standing (guarded margin Q_L,home alt - Q_U live) {100 * (w[g] * (h["qa"][g] - b["qu"][g])).sum():.4f} points')
print(f'  loose 1e-2: {int(l2.sum())}, standing with the home leaf for the alternative {int(l2g.sum())}')
print(f'  home leaf against dup-11 leaf on live-move states: mean Q_L(live) {h["ql"][lv].mean():.4f} against {b["ql"][lv].mean():.4f}')
r = np.zeros(int(g.sum()), dtype=np.dtype([('k','<u8'),('best','u1'),('near','u1')])); r['k'] = b['k'][g]; r['best'] = b['a'][g]; r['near'] = b['a'][g]; r.tofile(f'{D}/it{I}B_certg.bin')
print(f'  store {D}/it{I}B_certg.bin: {len(r)} records')
