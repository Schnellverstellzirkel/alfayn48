import numpy as np, glob, sys
T='/mnt/steamlibrary/g2048math/traces'; out=[]
fs=[f'{T}/r4_s{s}.bin' for s in list(range(30001,30005))+list(range(30009,30018))]
SH=np.arange(16,dtype=np.uint64)*np.uint64(4)
for f in fs:
    b=np.fromfile(f,dtype=np.uint64); z=np.nonzero(b==0)[0]; st=0
    for e in z:
        g=b[st:e]; st=e+1
        mv=g[0:len(g)-1:2]  # boards to move b0 b1 ... (x_i in between, b_last at the end)
        ex=((mv[:,None]>>SH)&np.uint64(15)).astype(np.int64); s=np.where(ex>0,1<<ex,0).sum(1)
        k=np.nonzero(s>=28672)[0]
        if len(k): out.append(mv[k[0]])
out=np.array(out,dtype=np.uint64); print(len(out))
r=np.random.default_rng(28672); out=out[r.permutation(len(out))]
out[:3000].tofile(sys.argv[1]); out[3000:].tofile(sys.argv[2])
