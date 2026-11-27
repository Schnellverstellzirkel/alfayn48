"""helpers to read a luck --trace file"""
import numpy as np
def load(f):
    w = np.fromfile(f, dtype=np.uint64); z = np.flatnonzero(w == 0); st = np.concatenate(([0], z[:-1] + 1))
    return w, st, z
def fields(w):
    """tile sum, number of empty cells, largest exponent of every board"""
    S = np.zeros(len(w), dtype=np.int64); E = np.zeros(len(w), dtype=np.int8); M = np.zeros(len(w), dtype=np.int8)
    for i in range(16):
        e = ((w >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8)
        S += np.where(e > 0, np.int64(1) << e.astype(np.int64), 0); E += (e == 0); M = np.maximum(M, e)
    return S, E, M
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def show(b):
    c = cells(b); return ' / '.join(' '.join('%2d' % c[4 * r + q] if c[4 * r + q] else ' .' for q in range(4)) for r in range(4))
EDGE_ROWS = [[0,1,2,3],[3,2,1,0],[12,13,14,15],[15,14,13,12],[0,4,8,12],[12,8,4,0],[3,7,11,15],[15,11,7,3]]
def row_ok(b):
    """the four largest tiles sit on one edge line in rank order (ties allowed)"""
    c = cells(b); top = sorted(c, reverse=True)[:4]
    return any([c[i] for i in r] == top for r in EDGE_ROWS)
def corner_ok(b):
    c = cells(b); m = max(c); return any(c[i] == m for i in (0, 3, 12, 15))
