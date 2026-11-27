# expsrc.py SRC...: on the live player's own srclog (W/s3_oos, games without a fire are the base), who chooses the free11 moves that
# empty the feeder cell (snake.py exposes), against all free11 snake moves.
import sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k'); sys.path.insert(0,'.')
from g import *; from snake import exposes
A=collections.Counter(); E=collections.Counter()
NAME={0:'search',1:'table',2:'table',3:'table',4:'relabelled',5:'frame',6:'envelope',7:'other',15:'s3veto'}
for f in sys.argv[1:]:
    for l in open(f):
        p=l.split(); b=int(p[2],16); x=int(p[3],16); c=int(p[4]); u=int(p[5])
        if not (28672<=tsum(b)<31744): continue
        e=exposes(b,x)
        if e is None: continue
        k=NAME.get(c,str(c))+(f' t{u}' if c in (1,2,3) else ''); A[k]+=1; E[k]+=e
for k in sorted(A,key=lambda k:-A[k]): print(f'{k:12s} snake boards {A[k]:7d} exposing {E[k]:5d} ({100*E[k]/A[k]:.2f}%)')
