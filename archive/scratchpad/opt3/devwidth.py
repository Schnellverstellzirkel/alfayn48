# data agent 2026-11-26 18:10: bound width of the live move on the deviation map (args: DIR I). Joins itI_devmap.npz with the SB gain
# dump (exact strict leaf) by key: width = Q_U(live) - Q_L(live). A map state with gapE above its width is certified (Q_L alt > Q_U live).
# Prints the map weight (reach x smaller gap) by width bin and the width of the top 20.
import numpy as np, sys
D, I = sys.argv[1], sys.argv[2]
dt = np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4'),('w','<f4')])
sb = np.memmap(f'{D}/it{I}SB_gain.bin', dtype=dt, mode='r'); k = np.array(sb['k']); o = np.argsort(k); k = k[o]
m = np.load(f'{D}/it{I}_devmap.npz'); mk = m['key']; j = np.searchsorted(k, mk); assert (k[j] == mk).all(); r = o[j]; del k, o
wd = (np.array(sb['qu'])[r] - np.array(sb['ql'])[r]).astype(np.float64); g = np.minimum(m['gapE'], m['gapA']).astype(np.float64); w = m['reach'].astype(np.float64); sc = w * g; T = sc.sum()
print(f'iteration {I}: {len(mk)} map states, reach x gap {100 * T:.3f} points; live-move width (Q_U - Q_L, exact strict leaf), weighted by reach x gap: mean {np.average(wd, weights=sc):.4f}')
for nm, s in [('width under the gap (certified under SB)', wd < m['gapE']), ('width under 2 x gap', wd < 2 * m['gapE']), ('width under 0.02', wd < 0.02), ('width 0.02 to 0.1', (wd >= 0.02) & (wd < 0.1)), ('width 0.1 to 0.3', (wd >= 0.1) & (wd < 0.3)), ('width 0.3 and more', wd >= 0.3)]:
    print(f'  {nm}: {int(s.sum())} states, reach {w[s].sum():.4f}, reach x gap {100 * sc[s].sum():.3f} points ({sc[s].sum() / T:.3f})')
print('top 20 widths:', ' '.join(f'{x:.4f}' for x in wd[:20]))
print('top 20 Q_L live / Q_U live:', ' '.join(f'{a:.3f}/{b:.3f}' for a, b in zip(np.array(sb['ql'])[r[:20]], np.array(sb['qu'])[r[:20]])))
