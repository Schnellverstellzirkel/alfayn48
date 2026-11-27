# arrivals.py (tech A, coordinator 2026-11-25 23:00): the 30720 arrival boards of our r4 games and of the record's standalone games
# (rerd at README settings, reree at lower time; recdisp snapshot), as in cross/mkcross.py: the first afterstate holding 16384 8192
# 4096 2048 once each and nothing bigger. Features: wall geometry (canonical under the 8 turns), chain adjacency, small tiles, empty
# cells. Writes arr.txt: set src won geom adj corner nsmall ssmall maxsmall empty board, and prints win by geometry per set.
import numpy as np, glob
from collections import defaultdict
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def syms(rc):
    out=[]
    for k in range(8):
        r,c=rc
        if k&1: c=3-c
        if k&2: r=3-r
        if k&4: r,c=c,r
        out.append((r,c))
    return out
def geom(cells):
    pos={v:divmod(cells.index(v),4) for v in (14,13,12,11)}
    best=None
    for k in range(8):
        img=[]
        for v in (14,13,12,11):
            r,c=pos[v]
            if k&1: c=3-c
            if k&2: r=3-r
            if k&4: r,c=c,r
            img.append((r,c))
        if best is None or img<best: best=img
    g=[['.']*4 for _ in range(4)]
    for (r,c),ch in zip(best,'EDCB'): g[r][c]=ch
    return '/'.join(''.join(x) for x in g)
def adj(a,b): return abs(a[0]-b[0])+abs(a[1]-b[1])==1
def feats(b):
    c=[int((b>>(4*i))&15) for i in range(16)]
    pos={v:divmod(c.index(v),4) for v in (14,13,12,11)}
    ad=''.join('1' if adj(pos[x],pos[y]) else '0' for x,y in ((14,13),(13,12),(12,11)))
    corner=int(pos[14] in ((0,0),(0,3),(3,0),(3,3)))
    sm=[v for v in c if 0<v<11]
    return geom(c),ad,corner,len(sm),sum(1<<v for v in sm),(1<<max(sm)) if sm else 0,c.count(0)
def starts(files,wonf):
    rows=[]; gi=0
    for f in files:
        d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        for a0,e0 in zip(st,z):
            g=d[a0:e0]; w=wonf(g,gi); gi+=1
            if len(g)<6: continue
            A=g[1::2]; c=((A[:,None]>>sh)&np.uint64(15)).astype(np.int64)
            ok=(c.max(1)<15)
            for e in (14,13,12,11): ok&=(c==e).sum(1)==1
            k=np.flatnonzero(ok)
            if len(k)==0: continue
            rows.append((f.split('/')[-1]+':'+str(gi-1),w,int(A[k[0]])))
    return rows
R='/mnt/steamlibrary/g2048math/techA/recdisp'
A=starts(sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')),lambda g,i:int((((g[-1]>>sh)&np.uint64(15)).max())>=15))
won_rerd=[int(l.split()[1]) for w in (0,1) for l in open(f'{R}/rerd_{w}.out')]
won_reree=[int(l.split()[1]) for w in (0,1,2,3) for l in open(f'{R}/reree_{w}.out')]
Br=starts([f'{R}/rerd_{w}.trace' for w in (0,1)],lambda g,i:won_rerd[i])
Be=starts([f'{R}/reree_{w}.trace' for w in (0,1,2,3)],lambda g,i:won_reree[i])
rep={}
for w in (0,1):
    for l in open(f'/mnt/steamlibrary/g2048math/techA/cross/cross_w{w}.out'):
        x=l.split()
        if x[1]=='B': rep[x[2]]=int(x[4])
o=open('arr.txt','w')
for name,S in (('ours',A),('rerd',Br),('reree',Be)):
    for src,w,b in S:
        f=feats(b); o.write(f"{name} {src} {w} {rep.get(src,-1)} {' '.join(map(str,f))} {b:016x}\n")
o.close()
T=defaultdict(lambda:defaultdict(list))
for l in open('arr.txt'):
    x=l.split(); T[x[0]][x[4]].append((int(x[2]),int(x[3])))
for name in ('ours','rerd','reree'):
    n=sum(len(v) for v in T[name].values()); print(f"== {name}: {n} arrivals, win {np.mean([w for v in T[name].values() for w,_ in v]):.3f}")
    for gm,v in sorted(T[name].items(),key=lambda x:-len(x[1]))[:12]:
        r=[q for _,q in v if q>=0]
        print(f"   {gm}: {len(v)} ({len(v)/n:.3f}), source win {np.mean([w for w,_ in v]):.3f}" + (f", replay at README {sum(r)}/{len(r)}" if r else ''))
