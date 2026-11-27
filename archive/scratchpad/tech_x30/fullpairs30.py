# 20480-28672 (16384 on the board): boards to move with 0 empty cells. Count the adjacent equal pairs (merges available,
# rows and columns). Two counts: every full board, and the fill boards (the board before had an empty cell).
# Per bin: share of boards, and deaths within the next 20 boards per board. Ours split by game outcome in the band.
import numpy as np, glob, sys, collections
which=sys.argv[1]
files={'ours':sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')),'d8':sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))}[which]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
F=collections.defaultdict(lambda:[0,0]); A=collections.defaultdict(lambda:[0,0]); G=collections.defaultdict(lambda:[0,0])
def pairs(B):
    b=B.reshape(-1,4,4); h=((b[:,:,1:]==b[:,:,:-1])&(b[:,:,1:]>0)).sum((1,2)); v=((b[:,1:,:]==b[:,:-1,:])&(b[:,1:,:]>0)).sum((1,2)); return h+v
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        if c.max()<14: continue
        s=np.where(c>0,1<<c,0).sum(1); B=c[0::2] if s[0]==s[1] else c; sB=np.where(B>0,1<<B,0).sum(1)
        died=(c.max()<15) and s.max()<31744; o='died' if died else 'passed'
        emp=(B==0).sum(1); P=pairs(B); n=len(B)
        band=(sB>=30720)&(sB<31744)&(B.max(1)>=14)
        full=np.flatnonzero(band&(emp==0)); fill=[t for t in full if t>0 and emp[t-1]>0]
        for t in full:
            k=min(int(P[t]),3); A[k][0]+=1; A[k][1]+=int(died and t>=n-20)
        for t in fill:
            k=min(int(P[t]),3); F[k][0]+=1; F[k][1]+=int(died and t>=n-20); G[(o,k)][0]+=1
lab={0:'0 pairs (dead)',1:'1 pair',2:'2 pairs',3:'3+ pairs'}
for nm,T in (('all full boards',A),('fill boards',F)):
    N=sum(v[0] for v in T.values()); print(f"{which} {nm}: {N}")
    for k in range(4):
        v=T[k]
        if v[0]: print(f"    {lab[k]:15s} share {100*v[0]/N:5.2f}%  deaths within 20 boards {v[1]:4d}  ({1e4*v[1]/v[0]:.2f} per 10,000 boards)")
for o in ('passed','died'):
    N=sum(G[(o,k)][0] for k in range(4))
    if N: print(f"  fill boards in {o} games: {N} | " + ' | '.join(f"{lab[k]} {100*G[(o,k)][0]/N:.1f}%" for k in range(4)))
