# flipf.py: per lost game of pick30, the last aligned board before death (feeder next to the halving tail), and what follows it:
# the move played, the spawn, and the feeder state after. Same for the matched wins over the 40 moves from the match.
import sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k'); sys.path.insert(0,'.')
from g import *; from snake import feeder, feats
def row(b): c=cells(b); return ' / '.join(' '.join(f'{(1<<v) if v else ".":>4}' for v in c[4*r:4*r+4]) for r in range(4))
for l in open('pick30.txt'):
    p=l.split(); s,gi=map(int,p[0].split('_')); B,A,_=game(s,gi); iD=int(p[1])
    st=[feeder(B[i]) for i in range(iD-45,iD+1)]
    k=max((j for j in range(len(st)-1) if st[j]=='aligned' and st[j+1]!='aligned'), default=None)
    if k is None: print(p[0],'no aligned-to-other step', st[-12:]); continue
    i=iD-45+k; d=[NAMES[j] for j in range(4) if mv(B[i],j)==A[i]][0]
    print(f'{p[0]} at death-{iD-i}: {row(B[i])}  --{d}-> {row(A[i])}  spawn -> {row(B[i+1])} [{st[k+1]}]')
