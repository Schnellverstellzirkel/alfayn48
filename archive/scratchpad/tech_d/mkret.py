import sys, numpy as np
sys.path.insert(0, sys.path[0]); from forms import *; from boards import Boards
B = Boards(sys.argv[1]); L = dict(np.load(sys.path[0] + '/lab.npz')); G = L['G'].astype(np.int64); n = len(L['win'])
mx = L['mx']; x1 = ex(L, 1); co = L['corner']; S = L['sum']
starts = np.searchsorted(G, np.arange(n)); ends = np.searchsorted(G, np.arange(n), 'right')
out = open(sys.path[0] + '/ret_in.txt', 'w')
for g in range(n):
    a, b = starts[g], ends[g]; j = np.flatnonzero((mx[a:b] == 14) & (x1[a:b] == 12))
    if not len(j): continue
    for lag in (0, 16):
        k = a + j[0] + lag
        if k < b: out.write(f"{g} {lag} {int(B[k]):016x} {k} {int(co[k])}\n")
