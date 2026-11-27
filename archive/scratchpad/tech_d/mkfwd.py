# techniques agent D: every live board of the 2048 and 1024 builds (all 941 games), with the afterstate played, for the forward survival sum.
# Only boards with at most 8 empty cells (others survive 8 tiles whatever the move).
import sys, numpy as np
sys.path.insert(0, sys.path[0]); import showb
d, st, z = showb.d, showb.st, showb.z
L = dict(np.load('steps.npz'))
m = (L['t'] >= 0) & (L['emp'] <= 8); r = np.flatnonzero(m)
pos = st[L['g'][r]] + 2 * L['t'][r]
with open('fwd_in.txt', 'w') as f:
    for i, p in zip(r, pos): f.write(f"{L['g'][i]} {L['step'][i]}{'d' if L['died'][i] else 'c'} {int(d[p]):016x} {int(d[p + 1]):016x}\n")
print(len(r), 'of', len(L['t']))
