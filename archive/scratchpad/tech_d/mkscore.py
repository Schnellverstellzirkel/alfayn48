import sys, numpy as np
sys.path.insert(0, sys.path[0]); from boards import Boards
B = Boards(sys.argv[1]); E = np.load(sys.argv[2]); out = open(sys.argv[3], 'w')
for S in E.files:
    e = E[S]
    for g in np.flatnonzero(e >= 0): out.write(f"{g} {S} {int(B[e[g]]):016x} {e[g]}\n")
