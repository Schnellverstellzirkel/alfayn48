# pool: every board with tile sum in [32256, 32640) of the lost games, plus the first such board of won games; and the spawn children of the lost-game boards
import sys, numpy as np
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'; D=S+'/tech_casc/'
sys.path.insert(0,S); import mx_cmp2 as X
M='/mnt/steamlibrary/g2048math/tech_open/'
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def pack(c): return sum(int(v)<<(4*i) for i,v in enumerate(c))
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
pool=[]; meta=open(D+'p2_meta.txt','w'); kids=[]; km=open(D+'k2_meta.txt','w')
for f in ('keepx_base','keep_base'):
    d=np.fromfile(M+f+'.trace','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for gi,(a,e) in enumerate(zip(st,z)):
        bs=d[a:e:2]; c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        s=np.where(c>0,1<<c,0).sum(1); won=c.max()>=15
        k=np.flatnonzero((s>=32256)&(s<32640))
        if len(k)==0: continue
        i0=k[0]; idxs=[i for i in k if i<len(bs)] if not won else [i0]
        for i in idxs:
            b=int(bs[i]); nxt=int(bs[i+1]) if i+1<len(bs) else 0
            meta.write(f"{len(pool)} {f} {gi} {'win' if won else 'loss'} {i-i0} {len(bs)-1-i} {s[i]} {b:016x} {nxt:016x}\n"); pk=len(pool); pool.append(b)
            if won: continue
            cc=cells(b)
            for dd in range(4):
                aa=X.slide_board(cc,dd)
                if aa==cc: continue
                em=[j for j in range(16) if aa[j]==0]
                for j in em:
                    for t,p in ((1,0.9),(2,0.1)):
                        n=list(aa); n[j]=t; km.write(f"{pk} {dd} {len(kids)} {p/len(em)} {pack(aa):016x}\n"); kids.append(pack(n))
np.array(pool+kids,dtype='<u8').tofile(D+'p2.bin'); print(len(pool),'boards',len(kids),'children; children start at index',len(pool))
open(D+'p2_split.txt','w').write(str(len(pool)))
