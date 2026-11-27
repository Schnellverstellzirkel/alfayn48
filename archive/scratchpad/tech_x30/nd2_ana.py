import numpy as np, sys, os
X=sys.argv[1]; I=np.loadtxt(X+'/nd2.bin.idx',dtype=int); P=np.fromfile(X+'/nd2.bin','<u8')
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def tsum(b): c=(np.uint64(b)>>sh)&np.uint64(15); return int(np.where(c>0,1<<c.astype(np.int64),0).sum())
res={}
for a in 'AB':
    f=f'{X}/nd2{a}.out'
    if os.path.exists(f): res[a]=np.array([int(l.split()[0]) for l in open(f)])
mx=np.full(len(P),-1)
for j in range(4):
    f=f'{X}/mx_nd2_{j}.tr'
    if not os.path.exists(f): continue
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; idx=np.arange(len(P))[j::4]
    for gi,(a0,e0) in enumerate(zip(st,z)):
        if gi>=len(idx): break
        g=d[a0:e0]; c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        mx[idx[gi]]=int(s.max()>=tsum(P[idx[gi]])+512 or c.max()>=15)
if (mx>=0).any(): res['C']=mx
for k in (10,30):
    m=I[:,0]==k
    line=f"K {k}: "
    for a,w in res.items():
        mm=m&(w>=0) if a=='C' else m
        bw=w[mm].reshape(-1,6).mean(1) if a!='C' or mm.sum()%6==0 else w[mm]
        line+=f"| {a} {100*w[mm].mean():.1f}% +- {100*bw.std()/np.sqrt(len(bw)):.1f} (n {mm.sum()}) "
    print(line)
    if 'A' in res and 'B' in res:
        dd=(res['B'][m]-res['A'][m]).reshape(-1,6).mean(1); print(f"     B - A paired by board: {100*dd.mean():+.2f} +- {100*dd.std()/np.sqrt(len(dd)):.2f}")
    if 'A' in res and 'C' in res and (res['C'][m]>=0).all():
        dd=(res['C'][m]-res['A'][m]).reshape(-1,6).mean(1); print(f"     C - A paired by board: {100*dd.mean():+.2f} +- {100*dd.std()/np.sqrt(len(dd)):.2f}")
