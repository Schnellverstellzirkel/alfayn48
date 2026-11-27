# data agent 2026-11-26 13:30: boundary split of a certified store (args: DIR I [STRICT_PREFIX]). Joins by key the gain dumps SB, SH
# (strict exact leaves) and A (layout leaf: the logistic fit on the live player's real outcomes at 31744, 5,567 rung-4 arrivals). Prints
# the certified gain by tile sum band (the key fixes the sum: walls masked to 15, 30720 with four of them, 28672 with three) and writes
# itI_certs_far.bin (certificates under 31714 only) and itI_certs_both.bin (certified under the exact leaves and under the layout leaf,
# with the same alternative). f12pol format, sorted by key, live-move states only.
import numpy as np, sys
D, I = sys.argv[1], sys.argv[2]
dt = np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4'),('w','<f4')])
L = {}
for n in ['SB', 'SH', 'A']:
    g = np.fromfile(f'{D}/it{I}{n}_gain.bin', dtype=dt); L[n] = g[np.argsort(g['k'], kind='stable')]; del g
sb, sh, la = L['SB'], L['SH'], L['A']; assert (sb['k'] == sh['k']).all() and (sb['k'] == la['k']).all() and (sb['p'] == la['p']).all(), 'closures differ'
w = sb['w'].astype(np.float64); lv = (sb['f'] & 1) == 1; c = lv & (sh['a'] != 0) & (sh['qa'] > sb['qu']); m = (sh['qa'] - sb['qu']).astype(np.float64)
k15 = np.zeros(len(sb), np.int8); small = np.zeros(len(sb), np.int32)
for i in range(16):
    x = ((sb['k'] >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int32); k15 += (x == 15); small += np.where((x > 0) & (x < 15), np.left_shift(1, np.minimum(x, 14)), 0); del x
ts = small + np.where(k15 == 4, 30720, 28672); del small
both = c & (la['a'] == sh['a']) & (la['qa'] > la['qu']); far = c & (ts < 31714); tot = (w[c] * m[c]).sum()
print(f'iteration {I} ({D}): certified {int(c.sum())}, {100 * tot:.4f} points')
for lo, hi in [(0, 30720), (30720, 31232), (31232, 31616), (31616, 31714), (31714, 31744)]:
    s = c & (ts >= lo) & (ts < hi); print(f'  tile sums {lo} to {hi - 1}: {int(s.sum())} certificates, {100 * (w[s] * m[s]).sum():.4f} points ({(w[s] * m[s]).sum() / max(tot, 1e-30):.3f} of the gain)')
for nm, s in [('far (under 31714)', far), ('both leaves (exact strict and the real-outcome layout fit)', both), ('both and far', both & far)]:
    print(f'  {nm}: {int(s.sum())} certificates, {100 * (w[s] * m[s]).sum():.4f} points (margin from the exact leaves); of them at 31714 and more: {int((s & (ts >= 31714)).sum())}')
for nm, s in [('far', far), ('both', both)]:
    r = np.zeros(int(s.sum()), dtype=np.dtype([('k','<u8'),('best','u1'),('near','u1')])); r['k'] = sb['k'][s]; r['best'] = sh['a'][s]; r['near'] = sh['a'][s]
    r.tofile(f'{D}/it{I}_certs_{nm}.bin'); print(f'  store {D}/it{I}_certs_{nm}.bin: {len(r)} records')
# 16:40: the default hand-over, far and both, split by stage (free11 keys hold three masked walls, free12 keys four)
for nm, s in [('fb11', both & far & (k15 == 3)), ('fb12', both & far & (k15 == 4))]:
    r = np.zeros(int(s.sum()), dtype=np.dtype([('k','<u8'),('best','u1'),('near','u1')])); r['k'] = sb['k'][s]; r['best'] = sh['a'][s]; r['near'] = sh['a'][s]
    assert len(r) < 2 or (r['k'][1:] > r['k'][:-1]).all(); r.tofile(f'{D}/it{I}_certs_{nm}.bin')
    print(f'  store {D}/it{I}_certs_{nm}.bin (far and both, {nm[2:]} walls stage): {len(r)} records, {100 * (w[s] * m[s]).sum():.4f} points, reach {w[s].sum():.5f}')
