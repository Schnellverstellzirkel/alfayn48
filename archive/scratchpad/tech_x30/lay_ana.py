import numpy as np
M='/mnt/steamlibrary/g2048math/tech_lay2/'
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
TH=[16700,20480,24576,28672,30720,31744,32640]
W={}
for P in ('A0','A','B','C'):
    d=np.fromfile(M+'mx_'+P+'.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; R=[]
    for a,e in zip(st,z):
        g=d[a:e]
        if len(g)==0: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1); won=c.max()>=15
        R.append([won or s.max()>=t for t in TH]+[won])
    R=np.array(R); w=R[:,-1]; W[P]=w
    print(P, len(R), f"won {100*w.mean():.2f} +- {100*w.std()/np.sqrt(len(w)):.2f} | reach", ' '.join(f"{t}:{100*R[:,i].mean():.1f}" for i,t in enumerate(TH)))
n=min(len(v) for v in W.values())
for P in ('B','C'):
    for Q in ('A0','A'):
        dd=W[P][:n].astype(int)-W[Q][:n].astype(int); print(f"{P} - {Q}: {100*dd.mean():+.2f} +- {100*dd.std()/np.sqrt(n):.2f} (same boards, same seed)")
