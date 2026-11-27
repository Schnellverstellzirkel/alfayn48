# at the first board of tile sum 20480 and 24576 (16384 in a corner, row 0 along the 16384's edge): where is the largest
# tile of row 1: under the 16384 (parallel) or under the far end of row 0 (snake turn), and the death rate before 28672
import numpy as np, glob, sys, collections
sys.path.insert(0, sys.argv[1]); from lib import SY
which=sys.argv[2]
files={'ours':sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))[:6],'d8':sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))}[which]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
T=collections.defaultdict(lambda:[0,0])
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        B=c[0::2] if s[0]==s[1] else c; sB=np.where(B>0,1<<B,0).sum(1)
        if B.max()<14: continue
        died=(c.max()<15) and s.max()<28672
        for th in (20480,24576):
            k=np.flatnonzero(sB>=th)
            if len(k)==0: continue
            b=B[k[0]]
            if b.max()<14 or b.max()>14: continue
            Q=b[SYA]; cand=[q for q in Q if q[0]==14 and q[1]>=q[4]]   # 16384 at (0,0), row 0 along the top
            if not cand: T[(th,'16384 not in a corner')][int(died)]+=1; continue
            q=max(cand,key=lambda q:tuple(q)); r1=list(q[4:8]); m=int(np.argmax(r1))
            shape='row 1 max under the 16384' if m==0 else ('row 1 max under the far end' if m==3 else 'row 1 max in the middle')
            T[(th,shape)][int(died)]+=1
for k in sorted(T): a,b=T[k]; print(f"{which} at {k[0]}: {k[1]}: n {a+b}, died before 28672 {b} ({100*b/(a+b):.2f}%)")
