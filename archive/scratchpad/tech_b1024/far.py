import numpy as np, glob, collections
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
tab=collections.defaultdict(lambda:[0,0])
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a,e in zip(st,z):
        g=d[a:e]
        if len(g)<6: continue
        c0=((g[:2,None]>>sh)&np.uint64(15)).astype(np.int64); s0=np.where(c0>0,1<<c0,0).sum(1)
        bs=g[::2] if s0[0]==s0[1] else g
        c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        k=np.flatnonzero(s>=30720)
        if len(k)==0 or s[0]>64 or c[k[0]].max()>=15: continue
        won=c.max()>=15; died=int((not won) and s.max()<31000)
        for lag in (0,20):
            j=k[0]-lag
            if j<0: continue
            gr=c[j].reshape(4,4)
            for kk in range(4):
                for t in (False,True):
                    r=np.rot90(gr,kk); r=r.T if t else r
                    if r[0,0]==14 and r[0,1]==13: break
                else: continue
                break
            far=int(r[3].max()); third=int(r[2].max())
            tab[(lag,'far row max',far)][died]+=1; tab[(lag,'third row max',third)][died]+=1
for lag in (20,0):
    for kind in ('third row max','far row max'):
        ks=sorted(k for k in tab if k[0]==lag and k[1]==kind)
        print(f"{lag} moves before 30720, {kind}: " + " | ".join(f"2^{k[2]}: n {sum(tab[k])} death {100*tab[k][1]/sum(tab[k]):.1f}%" for k in ks if sum(tab[k])>=40))
