# band 16384-28672, ours against d8: share of boards with 0, 1, 2 empty cells (after the spawn), mean empty, number of
# distinct small tiles below 256 per board, and in each sub-band the share of moves in the squeeze; ours split by outcome.
import numpy as np, glob, sys, collections
which=sys.argv[1]
files={'ours':sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))[:6],'d8':sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))}[which]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); BANDS=[16384,20480,24576,28672]
A=collections.defaultdict(lambda:np.zeros(6))   # key (band, outcome): boards, e0, e1, e2, sum empty, sum small
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        if c.max()<14: continue
        s=np.where(c>0,1<<c,0).sum(1); B=c[0::2] if s[0]==s[1] else c; sB=np.where(B>0,1<<B,0).sum(1)
        died=(c.max()<15) and s.max()<28672; o='died in band' if died else 'passed'
        emp=(B==0).sum(1); small=np.array([len(set(r[(r>0)&(r<8)].tolist())) for r in B])
        for i in range(3):
            m=(sB>=BANDS[i])&(sB<BANDS[i+1])&(B.max(1)>=14)
            if m.sum()==0: continue
            e=emp[m]; A[(i,o)]+=[m.sum(),(e==0).sum(),(e==1).sum(),(e==2).sum(),e.sum(),small[m].sum()]
for i in range(3):
    for o in ('passed','died in band'):
        v=A[(i,o)]
        if v[0]==0: continue
        print(f"{which} {BANDS[i]}-{BANDS[i+1]} {o:13s}: boards {int(v[0]):9d} | empty 0: {100*v[1]/v[0]:.2f}%  1: {100*v[2]/v[0]:.2f}%  2: {100*v[3]/v[0]:.2f}% | mean empty {v[4]/v[0]:.2f} | distinct tiles under 256: {v[5]/v[0]:.2f}")
