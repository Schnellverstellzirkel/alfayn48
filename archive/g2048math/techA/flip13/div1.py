# div1.py (tech A 2026-11-26): first divergence of each flipped game of st13ss1_own23552_2 from the single-game replays (rep1/gG.src,
# srclog: game move board after code table) against the control trace, with the live (old.adv) and sums1 (new.adv) st13c sets there.
# Class a = the control's move dies on the next spawn (p >= 0.5) and the arm's does not; b = the arm's move is in the new st13c set
# and not in the old (a widened set admits it); c = other. Prints per class gained and lost, then every game on one line.
import sys, collections, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
exec(open('/mnt/steamlibrary/g2048math/techA/win16/deathgate.py').read().split("for f in")[0])
CT='/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_own23552_5857_2'
d=np.fromfile(CT+'.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
F={int(l.split()[0]):l.split() for l in open('flips.txt')}
ADV={}
for lo,ln in zip(open('old.adv'),open('new.adv')):
    a=lo.split(); b=ln.split(); ADV[(int(a[1].split('_')[1]),int(a[2]))]=(a[13],b[13])
CODE={0:'search',1:'table',2:'table',3:'table',4:'relabelled',5:'frame',6:'envelope',7:'other',8:'shield',9:'umloose',10:'tiebreak',12:'envum',13:'deathveto',14:'deathvetoall',15:'s3veto'}
R=[]
for g in sorted(F):
    try: S=sorted((int(x[1]),int(x[2],16),int(x[3],16),int(x[4]),int(x[5])) for x in (r.split() for r in open(f'rep1/g{g}.src')) if int(x[0])==g)
    except FileNotFoundError: R.append(('missing',g)); continue
    cg=d[st[g]:z[g]]; cb=[int(x) for x in cg[0::2]]; cx=[int(x) for x in cg[1::2]]
    k=next((i for i,(m,b,x,c,u) in enumerate(S) if i>=len(cx) or x!=cx[i]),None)
    if k is None: R.append(('nodiv',g)); continue
    m,b,xa,c,u=S[k]; assert b==cb[k], (g,k)
    xc=cx[k]; pc=[NAMES[j] for j in range(4) if mv(b,j)==xc][0]; pa=[NAMES[j] for j in range(4) if mv(b,j)==xa][0]
    o,n=ADV.get((g,k),('?','?')); om=set() if o in '-?' else set(o); nm=set() if n in '-?' else set(n)
    pdc,pda=pdie(xc),pdie(xa)
    cl='a' if pdc>=0.5 and pda<0.5 else ('b' if pa in nm and pa not in om else 'c')
    R.append((cl,g,F[g][1]=='0',k,tsum(b),pc,pa,o,n,CODE.get(c,str(c)),u,round(pdc,2),round(pda,2),b,count_empty(xc) if 'count_empty' in dir() else sum(1 for i in range(16) if (xc>>4*i)&15==0),sum(1 for i in range(16) if (xa>>4*i)&15==0)))
C=collections.Counter((r[0],r[2]) for r in R if len(r)>2)
for cl in 'abc': print(f'class {cl}: gained {C[(cl,True)]} lost {C[(cl,False)]}')
print('other:', collections.Counter(r[0] for r in R if len(r)==2))
for r in R:
    if len(r)==2: print(r); continue
    print(r[0], f'game {r[1]}', 'gained' if r[2] else 'lost  ', f'move {r[3]} sum {r[4]} control {r[5]} arm {r[6]} (arm chooser {r[9]}, table {r[10]}) | st13c old {r[7]} new {r[8]} | next-spawn death control {r[11]} arm {r[12]} | empty after control {r[14]} arm {r[15]} | {grid(r[13]).replace(chr(10)," / ")}')
