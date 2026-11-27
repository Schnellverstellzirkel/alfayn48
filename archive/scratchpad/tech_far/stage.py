import numpy as np
M='/mnt/steamlibrary/g2048math/tech_far/'
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
TH=[29696,30720,31000,31744,32256,32512,32640]
res={}
for n in ('base','a','b'):
    d=np.fromfile(M+n+'.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; R=[]
    for a,e in zip(st,z):
        bs=d[a:e:2]; c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        won=c.max()>=15; R.append([won or s.max()>=t for t in TH]+[won])
    res[n]=np.array(R)
labels=['28672-29696','29696-30720','30720-31000','31000-31744','31744-32256','32256-32512','32512-32640','cascade']
for n in ('a','b'):
    A=res['base']; B=res[n]; prevA=np.ones(len(A),bool); prevB=np.ones(len(B),bool); out=[]
    for i,l in enumerate(labels):
        la=(prevA&~A[:,i]); lb=(prevB&~B[:,i]); dd=lb.astype(int)-la.astype(int)
        out.append(f"{l}: base {100*la.mean():.2f} arm {100*lb.mean():.2f} (arm - base {100*dd.mean():+.2f} +- {100*dd.std()/np.sqrt(len(dd)):.2f})")
        prevA=A[:,i]; prevB=B[:,i]
    print(f"== arm {n}: share of games lost in each step\n   " + "\n   ".join(out))
