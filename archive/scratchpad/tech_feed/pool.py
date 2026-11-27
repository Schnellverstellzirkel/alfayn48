# techniques agent A: entry boards of the 2048 build (first board with max tile 16384 and tile sum 28672 or more) from r4_s30009-17
import numpy as np, struct
M='/mnt/steamlibrary/g2048math/traces'; D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_feed'
SH=np.arange(16,dtype=np.uint64)*np.uint64(4); POW=np.array([0]+[1<<k for k in range(1,16)],dtype=np.int64)
out=[]
for s in range(30009,30018):
    d=np.fromfile(f'{M}/r4_s{s}.bin','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a,e in zip(st,z):
        g=d[a:e:2]  # boards to move (b0, b1, ...); the last element may be the final board
        c=((g[:,None]>>SH)&np.uint64(15)).astype(np.uint8); ts=POW[c].sum(1); mx=c.max(1)
        k=np.flatnonzero((mx==14)&(ts>=28672)&(ts<28800))
        if len(k): out.append(int(g[k[0]]))
open(f'{D}/pool28672.bin','wb').write(b''.join(struct.pack('<Q',b) for b in out)); print(len(out),'entry boards')
