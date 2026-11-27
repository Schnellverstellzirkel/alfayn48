# per pool and arm: win rate, and losses by band of the final tile sum
import numpy as np, sys
X=sys.argv[1]; sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
E=[16384,20480,24576,28672,29696,30720,31744,32256,32768]
def games(f):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; out=[]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<1: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1); out.append((int(c.max()>=15),int(s.max())))
    return np.array(out)
for S in (16384,24576,30720):
    R={m:games(f'{X}/mxp/p{S}_{m}.tr') for m in ('tab','so')}
    n=min(len(R['tab']),len(R['so'])); line=f"from {S}: n {n} | "
    for m in ('tab','so'):
        w=R[m][:n,0]; line+=f"{m} won {100*w.mean():.1f}% +- {100*w.std()/np.sqrt(n):.1f} | "
    d=R['tab'][:n,0]-R['so'][:n,0]; line+=f"tab - so {100*d.mean():+.1f} +- {100*d.std()/np.sqrt(n):.1f}"
    print(line)
    for m in ('tab','so'):
        w,f=R[m][:n,0],R[m][:n,1]; print(f"     {m} lost by band:", ' '.join(f"{a}-{b} {100*((w==0)&(f>=a)&(f<b)).mean():.1f}" for a,b in zip(E[:-1],E[1:]) if b>S))
