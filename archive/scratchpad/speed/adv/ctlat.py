# ctlat.py CTL_TR GAME M0 M1: print the control's board and afterstate at moves M0..M1 of game GAME (trace: board, afterstate pairs, 0 between games)
import sys, numpy as np
t = np.fromfile(sys.argv[1], dtype="<u8"); g, m0, m1 = map(int, sys.argv[2:5]); z = np.flatnonzero(t == 0)
st = 0 if g == 0 else z[g-1] + 1; cg = t[st:z[g]]
def ts(b): return sum((1 << ((int(b) >> (4*i)) & 15)) for i in range(16) if (int(b) >> (4*i)) & 15)
for m in range(m0, m1+1):
    if 2*m+1 < len(cg): print(g, m, f"{int(cg[2*m]):016x}", f"{int(cg[2*m+1]):016x}", ts(cg[2*m]))
