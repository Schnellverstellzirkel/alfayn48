# data agent 2026-11-26 18:30: terminal (class 3) records of the squeeze tables in the 12,000 base games (archcal's x19x_*.rec), played and not.
import numpy as np
C = '/mnt/steamlibrary/g2048math/u6log/cal'; W = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/wterm'
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
for nm in ['st11k', 'st12i', 'st13c']:
    r = np.memmap(f'{C}/x19x_{nm}.rec', dtype=dt, mode='r'); c = np.array(r['c']); print(nm, len(r), 'records, classes', np.bincount(c).tolist(), flush=True)
    i = np.flatnonzero(c == 3); t = np.array(r[i]); np.save(f'{W}/{nm}_c3.npy', t)
    p = t[t['pl'] == 1]; print(f'  class 3: {len(t)}, played {len(p)} in {len(np.unique(p["g"]))} games; v {np.unique(t["v"])[:8]}, w {np.bincount(t["w"]).tolist()[:6]}, d {np.bincount(t["d"]).tolist()[:6]}')
    for x in p[:4]: print('   ', hex(int(x['y'])), x['g'], x['s'], x['v'], x['w'], x['d'])
    del c, r
