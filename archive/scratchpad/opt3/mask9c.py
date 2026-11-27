# data agent 2026-11-25: mask9.py for dumps larger than memory: (u64 board, f64 visit, u8 mask) dump -> 9-byte (u64 canonical board, u8 mask)
# records sorted by board, in 16 passes by the top 4 bits of the board, and OUT.w: the f32 visit of each record in the same order (to cut by band later). args: DUMP X OUT
import numpy as np, sys
dt = np.dtype([('b', '<u8'), ('w', '<f8'), ('m', 'u1')]); d = np.memmap(sys.argv[1], dtype=dt, mode='r'); th = 2.0 ** -float(sys.argv[2])
o = open(sys.argv[3], 'wb'); ow = open(sys.argv[3] + '.w', 'wb'); n = 0; mass = 0.0; C = 20000000
for j in range(16):
    bs = []; ms = []; ws = []
    for i in range(0, len(d), C):
        c = np.array(d[i:i + C]); s = ((c['b'] >> np.uint64(60)) == j) & (c['w'] >= th); bs.append(c['b'][s]); ms.append(c['m'][s]); ws.append(c['w'][s].astype('<f4')); mass += float(c['w'][s].sum())
    b = np.concatenate(bs); m = np.concatenate(ms); w = np.concatenate(ws); del bs, ms, ws; k = np.argsort(b, kind='stable'); b = b[k]; m = m[k]; w = w[k]
    assert (np.diff(b) > 0).all() and (len(m) == 0 or (m.min() >= 1 and m.max() <= 14))
    r = np.empty(len(b), dtype=np.dtype([('b', '<u8'), ('m', 'u1')])); r['b'] = b; r['m'] = m; o.write(r.tobytes()); ow.write(w.tobytes()); n += len(r)
o.close(); ow.close(); print(sys.argv[3], n, 'boards,', round(n * 4.48e-6, 1), 'MB at 4.48 bytes a board; visit mass', mass)
