# offlist.py (coordinator 01:3x): on the 72 boards where uni8q's single allowed move takes the 2048 out of its wall slot, is each
# slot-keeping move's afterstate off uni8q's list (arrangement of tiles of 256 and more not listed, or every spawn over the content
# cap)? uni8q values such a move at 0. Also uni6x's mask there.
import numpy as np, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from frame import inframe, SH
from g import *
def keeps(b,d):
    a=mv(b,d); L=wall(a); return L is not None and cells(a)[L[3]]==11
def capok(b):
    c=cells(b); return sum(1<<v for v in c if 0<v<8)//2<=160
rows=[]
for l in open('ev_adv.txt'):
    p=l.split('|'); left=p[0].split(); hx=left[0]; gid=left[1]; first,mask=p[1].split()[:2]; masks=p[2].split()
    if first!='1': continue
    b=int(hx,16); d=NAMES.index(mask); assert not keeps(b,d)
    alts=[j for j in legal(b) if j!=d and keeps(b,j)]
    info=[]
    for j in alts:
        a=mv(b,j); onlist=bool(inframe(np.array([a],dtype=np.uint64))[0])
        c=cells(a); e=[i for i in range(16) if c[i]==0]; cap=any(capok(a|(v<<(4*i))) for i in e for v in (1,2))
        info.append((NAMES[j],onlist,cap))
    rows.append((gid,int(left[3]),mask,masks[3],info,b))
n=len(rows); print(n,'boards with uni8q single-move slot drop')
from collections import Counter
C=Counter()
for gid,s,m,u6,info,b in rows:
    keep=[x for x in info]; on=[x for x in info if x[1] and x[2]]
    u6keep=[x for x in info if x[0] in u6]
    u6on=[x for x in u6keep if x[1] and x[2]]
    k=('no slot-keeping legal move' if not keep else 'every slot-keeping move off the list' if not on else 'a slot-keeping move on the list')
    C[k]+=1; C[('uni6x allows a slot-keeping move', bool(u6keep))]+=1
    if u6keep: C[('uni6x slot-keeping move off uni8q list', not u6on)]+=1
    print(f"  {gid} {s} uni8q {m} uni6x {u6} | keep-slot moves (move, arrangement listed, some spawn under the cap): {info} | {grid(b)}")
for k,v in C.items(): print(k,v)
