# stratified boards from our rung-4 games: board to move + our afterstate, 300 per tile-sum band, 16384 on the board
import numpy as np, glob, sys
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); X=sys.argv[1]
bands=[(16384,20480),(20480,24576),(24576,28672),(28672,30720),(30720,31744),(31744,32768)]
rng=np.random.default_rng(11); cand={b:[] for b in bands}
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))[:4]:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        B=g[0::2]; A=g[1::2]; n=min(len(B),len(A)); B=B[:n]; A=A[:n]
        c=((B[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1); mx=c.max(1)
        won=int(g[-1:] is not None and (((g[-1]>>sh)&np.uint64(15)).max()>=15))
        for b in bands:
            k=np.flatnonzero((s>=b[0])&(s<b[1])&(mx==14))
            if len(k): j=rng.choice(k); cand[b].append((int(B[j]),int(A[j]),b[0],won))
P=[];Q=[];I=[]
for b in bands:
    L=cand[b]; sel=rng.choice(len(L),min(300,len(L)),replace=False)
    for i in sel: P.append(L[i][0]); Q.append(L[i][1]); I.append((L[i][2],L[i][3]))
np.array(P,dtype='<u8').tofile(X+'/rp.bin'); np.array(Q,dtype='<u8').tofile(X+'/rpa.bin'); np.savetxt(X+'/rp.idx',np.array(I),fmt='%d')
print(len(P),{b:len(cand[b]) for b in bands})
