# data agent 2026-11-26 18:15: the free11 window stores (it4 far and both) beyond the stacked free12 store (f12pi it3 far and both,
# architecture's f12_fb.cs). Writes f11pi/it4_certs_fbnew.bin (fb11 plus the fb12 keys not in it3 fb, f12pol, sorted) and prints points.
import numpy as np
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3'; D = S + '/f11pi'
d = np.dtype([('k','<u8'),('best','u1'),('near','u1')])
f11 = np.fromfile(f'{D}/it4_certs_fb11.bin', d); f12 = np.fromfile(f'{D}/it4_certs_fb12.bin', d)
o3 = np.intersect1d(np.fromfile(f'{S}/f12pi/it3_certs_far.bin', d)['k'], np.fromfile(f'{S}/f12pi/it3_certs_both.bin', d)['k'])
new = np.concatenate([f11, f12[~np.isin(f12['k'], o3)]]); new = new[np.argsort(new['k'])]; new.tofile(f'{D}/it4_certs_fbnew.bin')
dt = np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4'),('w','<f4')])
def rows(n, keys):
    g = np.memmap(f'{D}/it4{n}_gain.bin', dtype=dt, mode='r'); k = np.array(g['k']); o = np.argsort(k); k = k[o]; q = np.sort(keys); j = np.searchsorted(k, q)
    assert (k[j] == q).all(); i = np.sort(o[j]); del k, o; r = np.array(g[i]); return r[np.argsort(r['k'])]
C = {}
for nm, s in [('fb11', f11), ('fb12', f12), ('fb12 shared with it3 fb', f12[np.isin(f12['k'], o3)]), ('new over the stack (fb11 + fb12 not in it3 fb)', new)]:
    sb, sh = rows('SB', s['k']), rows('SH', s['k']); assert len(sb) == len(s) and (sb['k'] == np.sort(s['k'])).all()
    print(f'{nm}: {len(s)} records, {100 * (sb["w"].astype(float) * (sh["qa"] - sb["qu"])).sum():.4f} proven points, reach {sb["w"].astype(float).sum():.5f}')
print(f'store {D}/it4_certs_fbnew.bin: {len(new)} records')
