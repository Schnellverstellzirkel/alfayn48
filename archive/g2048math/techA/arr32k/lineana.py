# lineana.py OUT[,OUT2] [MARGIN]: read endsolve 'lines' output (ID i board sum qL qR qU qD) for games of the base traces, add the
# played move (from the trace), and per game: the move losses along the path (best q minus played q), their sum, and the last
# move (nearest the arrival) where another legal move is better by MARGIN or more. With two files (beyond 0 and beyond 1) the
# test is lower bound of the alternative minus upper bound of the played move.
import sys
from collections import defaultdict
from g import *
def read(f):
    R=defaultdict(dict); ST={}
    for l in open(f):
        p=l.split()
        if len(p)==8: R[p[0]][int(p[1])]=(int(p[2],16),int(p[3]),[float(x) for x in p[4:8]])
        elif len(p)>=3 and p[1]=='states': ST[p[0]]=l.strip()
        elif 'gave up' in l: ST[p[0]]='gave up'
    return R,ST
fs=sys.argv[1].split(','); M=float(sys.argv[2]) if len(sys.argv)>2 else 0.02
LO,ST=read(fs[0]); HI=read(fs[1])[0] if len(fs)>1 else LO
A={f"{l.split()[0]}_{l.split()[1]}":l.split() for l in open('/mnt/steamlibrary/g2048math/techA/arr32k/arrivals.txt')}
for gid in LO:
    x=A[gid]; seed,gi=map(int,gid.split('_')); k0=int(x[6]); B,Af,won=game(seed,gi)
    rows=LO[gid]; n=max(rows)+1; k1=k0-n
    tot=0; last=None; lines=[]
    for i in sorted(rows):
        b,s,q=rows[i]; qh=HI[gid][i][2] if gid in HI and i in HI[gid] else q
        k=k1+i; assert B[k]==b, (gid,i)
        d=NAMES.index(which(b,Af[k])); best=max(range(4),key=lambda j:-1 if q[j]!=q[j] else q[j])
        loss=q[best]-q[d]; tot+=max(loss,0)
        alt=[j for j in range(4) if j!=d and q[j]==q[j] and q[j]-qh[d]>=M]
        if alt: last=(i-n,s,NAMES[d],q[d],qh[d],[(NAMES[j],round(q[j],4)) for j in alt],b)
        lines.append((i-n,s,NAMES[d],round(q[d],4),NAMES[best],round(q[best],4)))
    v0=float(x[3]); r=rows[min(rows)]; vroot=max(z for z in r[2] if z==z)
    print(f"{gid} arrival {v0:.4f} {'won' if x[2]=='1' else 'lost'} | root {n} moves back at {r[1]}: value {vroot:.4f}, move losses {tot:.4f}, spawn luck {v0-vroot+tot:+.4f} | {ST.get(gid,'')}")
    if last: print(f"    last clearly better move: {last[0]} at {last[1]}: played {last[2]} {last[3]:.4f} (upper {last[4]:.4f}), better {last[5]} | {grid(last[6])}")
