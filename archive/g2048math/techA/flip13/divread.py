# divread.py (tech A 2026-11-26): first divergence of each of the 212 flipped games of st13ss1_own23552_2, from the traced replay
# of the arm (rep/cN.tr) against the control trace, with the old (live) and new (sums1) mask advice at that board.
# Classes: a = the control's move dies on the next spawn (p >= 0.5) and the arm's does not; b = the arm's move is allowed by the new
# st13c set and not by the old one (a widened set admits it); c = other. Per class: gained and lost, and the boards one per line.
import sys, collections, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
exec(open('/mnt/steamlibrary/g2048math/techA/win16/deathgate.py').read().split("for f in")[0])
CT='/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_own23552_5857_2'
def split(f):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; return d,st,z
cd,cst,cz=split(CT+'.tr')
F={int(l.split()[0]):l.split() for l in open('flips.txt')}
ADV={}
for lo,ln in zip(open('old.adv'),open('new.adv')):
    a=lo.split(); b=ln.split(); ADV[(int(a[1].split('_')[1]),int(a[2]))]=(a[13],b[13],(a[6],a[7]),(b[6],b[7]))
R=[]; cache={}
for g in sorted(F):
    n=g//250*250
    if n not in cache: cache[n]=split(f'rep/c{n}.tr')
    ad,ast,az=cache[n]; i=g-n
    A=ad[ast[i]:az[i]]; C=cd[cst[g]:cz[g]]
    k=0
    while 2*k+1<min(len(A),len(C)) and A[2*k]==C[2*k] and A[2*k+1]==C[2*k+1]: k+=1
    b=int(C[2*k]); assert int(A[2*k])==b, (g,k)
    xc=int(C[2*k+1]) if 2*k+1<len(C) else None; xa=int(A[2*k+1]) if 2*k+1<len(A) else None
    dc=[d for d in range(4) if xc is not None and mv(b,d)==xc]; da=[d for d in range(4) if xa is not None and mv(b,d)==xa]
    pc=NAMES[dc[0]] if dc else '?'; pa=NAMES[da[0]] if da else '?'
    o,nw,od,nd=ADV.get((g,k),('?','?','?','?'))
    om=set() if o in ('-','?') else set(o); nm=set() if nw in ('-','?') else set(nw)
    pdc=pdie(xc) if xc is not None else -1; pda=pdie(xa) if xa is not None else -1
    if pdc>=0.5 and pda<0.5: cl='a'
    elif pa in nm and pa not in om: cl='b'
    else: cl='c'
    R.append((cl,g,F[g][1]=='0',k,tsum(b),pc,pa,o,nw,od,nd,round(pdc,2),round(pda,2),b))
C=collections.Counter((r[0],r[2]) for r in R)
for cl in 'abc': print(f'class {cl}: gained {C[(cl,True)]} lost {C[(cl,False)]}')
for r in R: print(r[0], f'game {r[1]}', 'gained' if r[2] else 'lost ', f'move {r[3]} sum {r[4]} control {r[5]} arm {r[6]} | st13c old {r[7]} new {r[8]} | first advice old {r[9]} new {r[10]} | next-spawn death control {r[11]} arm {r[12]} | {grid(r[13]).replace(chr(10)," / ")}')
