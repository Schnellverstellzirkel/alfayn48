# early.py: the frame earlier on. First afterstate holding 16384 and 8192 once each (ED), then 16384 8192 4096 (EDC), nothing bigger,
# in our r4 games and the record's (rerd, reree): canonical geometry of those walls, and the win of the game from there.
import numpy as np, glob
from collections import defaultdict
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def geom(cells,vals,lab):
    pos={v:divmod(cells.index(v),4) for v in vals}; best=None
    for k in range(8):
        img=[]
        for v in vals:
            r,c=pos[v]
            if k&1: c=3-c
            if k&2: r=3-r
            if k&4: r,c=c,r
            img.append((r,c))
        if best is None or img<best: best=img
    g=[['.']*4 for _ in range(4)]
    for (r,c),ch in zip(best,lab): g[r][c]=ch
    return '/'.join(''.join(x) for x in g[:2])
def scan(files,wonf,vals,lab):
    out=[]; gi=0
    for f in files:
        d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        for a0,e0 in zip(st,z):
            g=d[a0:e0]; w=wonf(g,gi); gi+=1
            if len(g)<6: continue
            A=g[1::2]; c=((A[:,None]>>sh)&np.uint64(15)).astype(np.int64)
            ok=(c.max(1)<=vals[0])
            for e in vals: ok&=(c==e).sum(1)==1
            k=np.flatnonzero(ok)
            if len(k)==0: continue
            cc=[int(x) for x in c[k[0]]]; out.append((geom(cc,vals,lab),w))
    return out
R='/mnt/steamlibrary/g2048math/techA/recdisp'
won_rerd=[int(l.split()[1]) for w in (0,1) for l in open(f'{R}/rerd_{w}.out')]
won_reree=[int(l.split()[1]) for w in (0,1,2,3) for l in open(f'{R}/reree_{w}.out')]
ours=sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))[:4]
for vals,lab in (((14,13),'ED'),((14,13,12),'EDC')):
    print('== walls',lab)
    for name,files,wf in (('ours (4 r4 files)',ours,lambda g,i:int((((g[-1]>>sh)&np.uint64(15)).max())>=15)),
                          ('rerd',[f'{R}/rerd_{w}.trace' for w in (0,1)],lambda g,i:won_rerd[i]),
                          ('reree',[f'{R}/reree_{w}.trace' for w in (0,1,2,3)],lambda g,i:won_reree[i])):
        T=defaultdict(list)
        for gm,w in scan(files,wf,vals,lab): T[gm].append(w)
        n=sum(len(v) for v in T.values()); print(f"  {name}: {n} games")
        for gm,v in sorted(T.items(),key=lambda x:-len(x[1]))[:6]: print(f"     {gm}: {len(v)} ({len(v)/n:.3f}), game win {np.mean(v):.3f}")
