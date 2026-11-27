# 31744 arrival analysis (tech A 2026-11-23): first board to move holding 16384 8192 4096 2048 1024 at once. Win by layout, empties,
# small-tile debt (tile sum minus 31744), 1024 next to 2048, largest small tile next to 1024, largest small tile value, merges available.
import numpy as np, glob, sys, collections
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
R=collections.defaultdict(lambda:[0,0])
def add(k,w): R[k][0]+=1; R[k][1]+=w
def nb(i): r,c=divmod(i,4); return [j for j in (i-4 if r else -1, i+4 if r<3 else -1, i-1 if c else -1, i+1 if c<3 else -1) if j>=0]
def layout(c):
    pos={v:int(np.flatnonzero(c==v)[0]) for v in (14,13,12,11)}
    rows=[p//4 for p in pos.values()]; cols=[p%4 for p in pos.values()]
    if len(set(rows))==1 or len(set(cols))==1: return 'line'
    if max(rows)-min(rows)==1 and max(cols)-min(cols)==1: return 'block'
    return 'other'
for f in sorted(glob.glob(sys.argv[1])):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]; B=g[0::2]
        C=((B[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        won=C.max()>=15
        has=np.ones(len(C),bool)
        for v in (14,13,12,11,10): has&=(C==v).any(1)
        ix=np.flatnonzero(has)
        if len(ix)==0: continue
        c=C[ix[0]]; s=int(np.where(c>0,1<<c,0).sum()); e=int((c==0).sum())
        if (c==14).sum()>1 or (c>14).any(): continue
        lay=layout(c); add(('layout',lay),won)
        add(('empty',min(e,6)),won)
        debt=s-31744; add(('debt',min(debt//128*128,1024)),won)
        p10=int(np.flatnonzero(c==10)[0]); p11=int(np.flatnonzero(c==11)[0])
        add(('1024 by 2048',p11 in nb(p10)),won)
        sm=c.copy(); sm[sm>=10]=0; m=sm.max(); add(('largest small',m),won)
        if m>0:
            pm=[int(i) for i in np.flatnonzero(sm==m)]; add(('largest small by 1024',any(p in nb(p10) for p in pm)),won)
        add(('layout x empty',lay,min(e,4)),won)
for k in sorted(R,key=str): n,w=R[k]; print(k,n,'%.2f'%(100*w/max(n,1)))
