# networks agent 2026-11-26: exit-value data. For each squeeze-table exit pool, rebuild the draw (same rng as bandcal / st13cal) from the
# archcal record file to recover each exit's source game (seed = g // 4000 + 1), and join V code, W and the sums1 value.
import sys, numpy as np
C = '/mnt/steamlibrary/g2048math/u6log/cal'; Q = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/census'
O = sys.argv[1]
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
T = [('st11k', 'st11kpool', 1126012, 28928, 30847, 11), ('st12i', 'st12ipool', 1126012, 26880, 29184, 12), ('st13c', 'st13pool', 1126013, 23552, 25088, 13)]
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def merge(c): return any((i % 4 < 3 and c[i + 1] == c[i]) or (i < 12 and c[i + 4] == c[i]) for i in range(16))
def s1(b):
    c = cells(b); e = [i for i in range(16) if c[i] == 0]
    if len(e) != 1: return 1.0
    return sum(p * merge(c[:e[0]] + [t] + c[e[0] + 1:]) for t, p in ((1, 0.9), (2, 0.1)))
rows = []
for ti, (name, pool, seed, lo0, hi0, E) in enumerate(T):
    r = np.fromfile(f'{C}/x19x_{name}.rec', dtype=dt); r = r[r['c'] == 1]; s = r['s'].astype(np.int64); rng = np.random.default_rng(seed); idx = []
    for lo in range(lo0, hi0 + 1, 64):
        k = np.flatnonzero((s >= lo) & (s < lo + 64)); take = rng.choice(k, min(400, len(k)), replace=False) if len(k) else k; idx.extend(take.tolist())
    idx = np.array(idx); y = np.fromfile(f'{C}/{pool}.bin.y', '<u8'); assert (r['y'][idx] == y).all(), name + ': draw does not match'
    v = np.fromfile(f'{C}/{pool}.v', 'u1'); w = np.fromfile(f'{C}/{pool}.w', 'u1') if name != 'st13c' else None
    if name == 'st13c':   # st13c's W sits in st13w.idx / st13w.out
        w = np.full(len(y), 255, 'u1'); wi = np.fromfile(f'{C}/st13w.idx', '<u4'); wo = [int(l.split()[0]) for l in open(f'{C}/st13w.out')]; w[wi] = wo
    B = [tuple(float(x) for x in l.split()) for l in open(f'{Q}/bands_{name}_s1.txt')]
    g = r['g'][idx]; x19 = r['v'][idx]; pl = r['pl'][idx]
    for i in range(len(y)):
        yy = int(y[i]); ts = sum(1 << t for t in cells(yy) if t); bv = next((val for lo, hi, val in B if lo <= ts <= hi), float('nan')); sv = s1(yy)
        rows.append((ti, yy, int(g[i]), int(g[i]) // 4000 + 1, int(v[i]), int(w[i]), ts, sv, bv * sv, float(x19[i]), int(pl[i]), E))
    print(name, len(y), 'exits, games', len(np.unique(g)), 'max g', g.max(), 'seeds', np.bincount(g // 4000 + 1).tolist()[1:], flush=True)
a = np.array(rows, dtype=[('t', 'u1'), ('y', '<u8'), ('g', '<u4'), ('seed', 'u1'), ('v', 'u1'), ('w', 'u1'), ('s', '<u4'), ('s1', '<f4'), ('sums1', '<f4'), ('x19', '<f4'), ('pl', 'u1'), ('E', 'u1')])
np.save(f'{O}/exits.npy', a); print('saved', len(a))
