# print canonical boards of selected step rows
import sys, numpy as np
sys.path.insert(0, sys.path[0])
d = np.fromfile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_trace_empty_s3.bin', dtype='<u8'); z = np.flatnonzero(d == 0); st = np.concatenate(([0], z[:-1] + 1))
def perm(o):
    P = []
    for i in range(16):
        r, k = divmod(i, 4)
        if o & 4: r, k = k, r
        if o & 2: r = 3 - r
        if o & 1: k = 3 - k
        P.append(r * 4 + k)
    return P
PS = [perm(o) for o in range(8)]
def canon(c): return max([c[P[i]] for i in range(16)] for P in PS)
def board(g, t):
    a, e = st[g], z[g]
    return int(d[e - 1]) if t < 0 else int(d[a + 2 * t])
def show(b):
    c = canon([(b >> (4 * i)) & 15 for i in range(16)])
    return [' '.join(f"{(1 << v) if v else '.':>5}" for v in c[r * 4:r * 4 + 4]) for r in range(4)]
