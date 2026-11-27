# dead1.py TRACE: boards from 28672 on (16384 8192 4096 present) with 0 or 1 empty cells. For each legal move: the chance that the
# next spawn kills (afterstate has one empty cell and the spawned tile leaves no merge). Counts boards where our move has a kill
# chance of 0.5 or more while another legal move has 0, split by won and lost games; writes dead1.txt (game won left sum board played alt)
import sys, numpy as np
from collections import Counter
LN=[[[4*r+c for c in range(4)] for r in range(4)],[[4*r+c for c in range(3,-1,-1)] for r in range(4)],
    [[4*r+c for r in range(4)] for c in range(4)],[[4*r+c for r in range(3,-1,-1)] for c in range(4)]]
def mv(c,d):
    o=[0]*16
    for l in LN[d]:
        out=[]; merged=True
        for i in l:
            e=c[i]
            if e==0: continue
            if not merged and out[-1]==e: out[-1]=e+1; merged=True
            else: out.append(e); merged=False
        for j,i in enumerate(l): o[i]=out[j] if j<len(out) else 0
    return o
def canmerge(c):
    for i in range(16):
        r,q=divmod(i,4)
        if q<3 and c[i]==c[i+1]: return True
        if r<3 and c[i]==c[i+4]: return True
    return False
def kill(a):
    z=[i for i in range(16) if a[i]==0]
    if len(z)!=1: return 0.0
    p=0.0
    for v,w in ((1,0.9),(2,0.1)):
        b=a[:]; b[z[0]]=v
        if not canmerge(b): p+=w
    return p
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
d=np.fromfile(sys.argv[1],'<u8'); won=[l.startswith('1') for l in open(sys.argv[1].replace('.tr','.out'))]
z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; C=Counter(); out=open('dead1.txt','w'); nb=Counter()
for gi,(a0,e0) in enumerate(zip(st,z)):
    g=d[a0:e0]; G=g[0::2]; X=g[1::2]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int64)
    ok=(c==14).any(1)&(c==13).any(1)&(c==12).any(1)&(c.max(1)<15)&((c==0).sum(1)<=1)
    for k in np.flatnonzero(ok):
        if k>=len(X) or int(X[k])==0: continue
        cc=c[k].tolist(); x=[(int(X[k])>>(4*i))&15 for i in range(16)]
        aft=[mv(cc,dd) for dd in range(4)]; leg=[aft[dd]!=cc for dd in range(4)]
        pl=[dd for dd in range(4) if leg[dd] and aft[dd]==x]
        if not pl: continue
        p=pl[0]; kp=kill(aft[p]); nb[won[gi]]+=1
        alts=[dd for dd in range(4) if leg[dd] and dd!=p and kill(aft[dd])==0.0]
        if kp>=0.5 and alts:
            s=sum(1<<e for e in cc if e); C[(won[gi], len(X)-1-k<=1)]+=1
            out.write(f"{gi} {int(won[gi])} {len(X)-1-k} {s} {int(G[k]):016x} {p} {kp:.1f} {''.join(map(str,alts))}\n")
print("boards with 0-1 empty from 28672 on, by won:", dict(nb)); print("our move kills on the next spawn with 0.5+ while another move does not (won, last move):", dict(C))
