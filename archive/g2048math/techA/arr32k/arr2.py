# arr.py (tech A, coordinator 2026-11-26 00:40): the 32512 arrivals of the 12,000 base games (live conf, seeds 1 to 3) with
# solve A's exact value (data's cut, fringe and plain cut files: u64 canonical board, f64), as Lean's exitvis ledger2 finds them:
# the first board to move with tile sum 32512 to 32848 and no 32768. Writes arrivals.txt: seed game won v0 sum board k0 k30720 k31744
# (k = move index of the arrival, of the first board at 30720 or more, of the first at 31744 or more).
import numpy as np
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/'
K=[];V=[]
for f in ('cut32512_eps9999_A.bin','cut32512_epsfringe_A.bin','cut32512_plain9999_A.bin'):
    r=np.fromfile(S+f,dtype=[('k','<u8'),('v','<f8')]); K.append(r['k']); V.append(r['v'])
del r; K=np.concatenate(K); V=np.concatenate(V); o=np.argsort(K,kind='stable'); K=K[o]; V=V[o]; del o
u=np.r_[True,K[1:]!=K[:-1]]; K=K[u]; V=V[u]; print(len(K),'boards with a value')
def fsym(b, k):
    b=np.uint64(b) if not isinstance(b,np.ndarray) else b
    if k & 4:
        a = (b & np.uint64(0xF0F00F0FF0F00F0F)) | ((b & np.uint64(0x0000F0F00000F0F0)) << np.uint64(12)) | ((b & np.uint64(0x0F0F00000F0F0000)) >> np.uint64(12))
        b = (a & np.uint64(0xFF00FF0000FF00FF)) | ((a & np.uint64(0x00FF00FF00000000)) >> np.uint64(24)) | ((a & np.uint64(0x00000000FF00FF00)) << np.uint64(24))
    if k & 1: b = ((b & np.uint64(0xF000F000F000F000)) >> np.uint64(12)) | ((b & np.uint64(0x0F000F000F000F00)) >> np.uint64(4)) | ((b & np.uint64(0x00F000F000F000F0)) << np.uint64(4)) | ((b & np.uint64(0x000F000F000F000F)) << np.uint64(12))
    if k & 2: b = (b >> np.uint64(48)) | ((b >> np.uint64(16)) & np.uint64(0xFFFF0000)) | ((b << np.uint64(16)) & np.uint64(0xFFFF00000000)) | (b << np.uint64(48))
    return b
def canon(x):
    c=x.copy()
    for k in range(1,8): c=np.minimum(c,fsym(x,k))
    return c
def val(x):
    c=canon(np.asarray(x,dtype=np.uint64)); i=np.searchsorted(K,c); i=np.minimum(i,len(K)-1); ok=K[i]==c
    return np.where(ok,V[i],np.nan)
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
out=open('/mnt/steamlibrary/g2048math/techA/arr32k/arrivals_v.txt','w'); out2=open('/mnt/steamlibrary/g2048math/techA/arr32k/arrivals_novalue.txt','w'); n=0; nv=0
for seed in (1,2,3):
    f=f'/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_{seed}'
    d=None; d=np.fromfile(f+'.tr','<u8'); won=[l.startswith('1') for l in open(f+'.out')]
    z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for gi,(a,e) in enumerate(zip(st,z)):
        B=d[a:e:2]; c=((B[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        s=np.where(c>0,1<<c,0).sum(1); mx=c.max(1)
        w=np.flatnonzero((s>=32512)&(s<=32848)&(mx<15))
        if len(w)==0: continue
        k0=int(w[0]); n+=1; v=float(val(np.array([B[k0]]))[0])
        if np.isnan(v):
            k30=int(np.flatnonzero(s>=30720)[0]); k31=int(np.flatnonzero(s>=31744)[0])
            out2.write(f"{seed} {gi} {int(won[gi])} nan {s[k0]} {int(B[k0]):016x} {k0} {k30} {k31}\n"); continue
        nv+=1; k30=int(np.flatnonzero(s>=30720)[0]); k31=int(np.flatnonzero(s>=31744)[0])
        out.write(f"{seed} {gi} {int(won[gi])} {v:.6f} {s[k0]} {int(B[k0]):016x} {k0} {k30} {k31}\n")
print(n,'games reach the window,',nv,'with a value')
