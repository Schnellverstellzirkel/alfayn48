# offlist72.py: offlist.py over every uni8q single-move slot drop on the lowest-200 paths from 31744 (path_low.adv): 72 moves.
import numpy as np, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from frame import inframe
from g import *
from collections import Counter
def keeps(b,d):
    a=mv(b,d); L=wall(a); return L is not None and cells(a)[L[3]]==11
def capok(b): return sum(1<<v for v in cells(b) if 0<v<8)//2<=160
C=Counter(); n=0
for l in open('path_low.adv'):
    p=l.split()
    if len(p)<8 or p[5]!='|' or p[6]!='1' or len(p[7])!=1: continue
    hx,gid,dk,s,played=p[:5]; b=int(hx,16); s=int(s)
    if s<31744 or s>=32512: continue
    L=wall(b)
    if L is None or cells(b)[L[3]]!=11: continue
    d=NAMES.index(p[7])
    if keeps(b,d): continue
    n+=1; u6=p[12] if len(p)>12 else '-'
    alts=[j for j in legal(b) if j!=d and keeps(b,j)]
    on=[j for j in alts if inframe(np.array([mv(b,j)],dtype=np.uint64))[0] and any(capok(mv(b,j)|(v<<(4*i))) for i in range(16) if cells(mv(b,j))[i]==0 for v in (1,2))]
    u6k=[j for j in alts if NAMES[j] in u6]
    C['no slot-keeping legal move' if not alts else 'all slot-keeping moves off the list' if not on else 'a slot-keeping move on the list']+=1
    C['uni6x allows a slot-keeping move' if u6k else ('uni6x no advice' if u6=='-' else 'uni6x allows only the drop or another non-keeping move')]+=1
print(n,'uni8q single-move slot drops on the lowest-200 paths from 31744 to 32511')
for k,v in C.items(): print('  ',k,v)
