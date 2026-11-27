import numpy as np, glob, sys
X=sys.argv[1]; sh=np.arange(16,dtype=np.uint64)*np.uint64(4); P={16384:[],24576:[],30720:[]}
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0)
    if len(z)==0: continue
    st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<4: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s[0]!=s[1]: continue
        B=g[0::2]; cB=c[0::2]; sB=s[0::2]
        for S in P:
            k=np.flatnonzero((sB>=S)&(cB.max(1)>=14)&(cB.max(1)<15))
            if len(k): P[S].append(int(B[k[0]]))
for S,v in P.items(): np.array(v,dtype='<u8').tofile(f'{X}/mxp/pool{S}.bin'); print(S,len(v))
