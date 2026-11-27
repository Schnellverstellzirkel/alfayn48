import numpy as np
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
r = np.fromfile('/mnt/steamlibrary/g2048math/u6log/cal/x19x_st13c.rec', dtype=dt, count=3000000)
g0 = r['g'][0]; rr = r[(r['g'] == g0)]; print('game', g0, len(rr), 'records, played', (rr['pl'] == 1).sum(), 'classes', np.bincount(rr['c'], minlength=4).tolist(), 'pl values', np.unique(r['pl']).tolist())
d = np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.tr', '<u8', count=60000000); z = np.flatnonzero(d == 0); s0 = np.r_[0, z[:-1] + 1]
gi = int(g0) % 4000; B = set(d[s0[gi]:z[gi]:2].tolist()); X = set(d[s0[gi] + 1:z[gi]:2].tolist())
ys = rr['y'].tolist(); print('rec y found among the game\'s boards', sum(y in B for y in ys), 'among its afterstates', sum(y in X for y in ys), 'of', len(ys))
p = rr[rr['pl'] == 1]; print('played y in afterstates', sum(int(y) in X for y in p['y']), 'in boards', sum(int(y) in B for y in p['y']), 'of', len(p))
print('first records', [(hex(int(a['y'])), int(a['c']), int(a['pl']), int(a['s'])) for a in rr[:6]])
SH = np.arange(16, dtype=np.uint64) * np.uint64(4)
Bv = d[s0[gi]:z[gi]:2]; Xv = d[s0[gi] + 1:z[gi]:2]; c = ((Bv[:, None] >> SH) & np.uint64(15)).astype(np.int8)
T = np.where(c > 0, np.left_shift(1, c.astype(np.int64)), 0).sum(1); i0 = np.flatnonzero(T >= 23552)[0]; cnt = (c >= 13).sum(1); j = i0 + np.flatnonzero(cnt[i0:] > cnt[i0])[0]
print('entry', i0, T[i0], 'cnt', cnt[i0], 'stage board', j, T[j], hex(int(Bv[j])), 'x', hex(int(Xv[j - 1])))
c3 = rr[rr['c'] == 3]; print('class 3 records', [(hex(int(a['y'])), int(a['pl']), int(a['s'])) for a in c3])
print('x in rec', [ (int(a['c']), int(a['pl'])) for a in rr if int(a['y']) == int(Xv[j - 1])], 'last played record sum', int(p['s'][-1]), hex(int(p['y'][-1])))
