# our row play in 20480-28672: at the first board of each checkpoint sum, 16384 at (0,0) and row 0 along the top.
# Row 1 class: 'snake' = row-1 max at (1,3) under the end of row 0, 'reversed' = row-1 max at (1,0) under the 16384,
# 'middle' otherwise. Death rate before 28672 by class, and the reversed row's history.
import numpy as np, glob, sys, collections
sys.path.insert(0, sys.argv[1]); from lib import SY
files=sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
CP=[20480,22528,24576,26624]; T=collections.defaultdict(lambda:[0,0]); ex=collections.defaultdict(list)
def canon(b):
    c=[tuple(int(x) for x in b[p]) for p in SYA]; c=[q for q in c if q[0]==b.max() and q[1]>=q[4]]
    return max(c) if c else None
def cls(q):
    r1=q[4:8]; m=max(r1)
    if m==0: return 'row 1 empty'
    if r1[3]==m and r1[3]>max(r1[:3]): return 'snake'
    if r1[0]==m and r1[0]>max(r1[1:]): return 'reversed'
    return 'middle or tie'
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        if c.max()<14: continue
        s=np.where(c>0,1<<c,0).sum(1); B=c[0::2] if s[0]==s[1] else c; sB=np.where(B>0,1<<B,0).sum(1)
        died=(c.max()<15) and s.max()<28672
        for S in CP:
            k=np.flatnonzero(sB>=S+512)   # half a step in, away from the merge moment
            if len(k)==0: continue
            b=B[k[0]]
            if b.max()!=14: continue
            q=canon(b)
            if q is None: T[(S,'16384 off corner')][int(died)]+=1; continue
            # the row 1 tiles only count if they are 64 or more
            q2=list(q); q2[4:8]=[x if x>=6 else 0 for x in q[4:8]]
            k2=cls(q2); T[(S,k2)][int(died)]+=1
            if died and len(ex[(S,k2)])<2: ex[(S,k2)].append(' / '.join(' '.join(f'{x:2d}' if x else ' .' for x in q[r*4:r*4+4]) for r in range(4)))
for S in CP:
    n=sum(sum(v) for k,v in T.items() if k[0]==S); dd=sum(v[1] for k,v in T.items() if k[0]==S)
    print(f"at sum {S+512}: {n} games, died before 28672 {dd} ({100*dd/n:.2f}%)")
    for k in sorted([k for k in T if k[0]==S],key=lambda k:-sum(T[k])):
        v=T[k]; print(f"    {k[1]:18s} share {100*sum(v)/n:5.1f}%  died {v[1]:3d} ({100*v[1]/sum(v):.2f}%)  {' | '.join(ex[k])}")
