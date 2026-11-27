# techniques agent D: score input at fixed tile sums: per step, the first live board with tile sum >= X (hazard design: the step is still alive)
import numpy as np
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
d = np.fromfile(S+'/tech_trace_empty_s3.bin', dtype='<u8'); z = np.flatnonzero(d == 0); st = np.concatenate(([0], z[:-1] + 1))
L = dict(np.load('steps.npz'))
pos = np.where(L['t'] >= 0, st[L['g']] + 2 * L['t'], z[L['g']] - 1); B = d[pos]
XS = {0: [28928, 29184, 29440, 29696, 29952, 30208, 30464, 30720, 30976], 1: [30848, 30976, 31104, 31232, 31360, 31488, 31616, 31744]}
rows = {}
for s in (0, 1):
    ix = np.flatnonzero(L['step'] == s); g = L['g'][ix]
    first = np.flatnonzero(np.r_[True, np.diff(g) != 0]); ends = np.r_[first[1:], len(ix)]
    for a, b in zip(first, ends):
        for X in XS[s]:
            q = np.flatnonzero(L['sum'][ix[a:b]] >= X)
            if len(q) and L['t'][ix[a + q[0]]] >= 0: rows.setdefault(ix[a + q[0]], []).append(f"s{X}")
with open('sc4_in.txt', 'w') as f:
    for r in sorted(rows): f.write(f"{r} {','.join(rows[r])} {int(B[r]):016x}\n")
print(len(rows))
