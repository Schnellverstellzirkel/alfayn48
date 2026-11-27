# mklines.py SEL D OUT: endsolve 'lines' input for the games of SEL (low200, top200, or a file of "seed gi" lines): the boards
# from D moves before the 32512 arrival up to the last board before it (the root is the first). ID = seed_gi.
import sys
from g import *
A=[l.split() for l in open('/mnt/steamlibrary/g2048math/techA/arr32k/arrivals.txt')]; A.sort(key=lambda x:float(x[3]))
sel,D,out=sys.argv[1],int(sys.argv[2]),sys.argv[3]
if sel=='low200': S=A[:200]
elif sel=='top200': S=A[-200:]
else:
    want=set(tuple(l.split()[:2]) for l in open(sel)); S=[x for x in A if (x[0],x[1]) in want]
with open(out,'w') as f:
    for x in S:
        seed,gi,k0=int(x[0]),int(x[1]),int(x[6]); B,Af,won=game(seed,gi)
        f.write(f"{seed}_{gi} "+','.join(f"{B[k]:016x}" for k in range(max(0,k0-D),k0))+"\n")
print(len(S),'lines')
