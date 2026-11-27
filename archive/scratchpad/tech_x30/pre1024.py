# deaths in 31744-32256: was the 1024 made (16384 8192 4096 2048 1024 all on the board at some board with sum >= 31744)?
import numpy as np, glob, sys, collections
which=sys.argv[1]
files={'ours':sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')),'d8':sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))}[which]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); C=collections.Counter(); reach=0; made=0
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<2: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s.max()<31744 or c.max()<14: continue
        reach+=1
        full=np.array([all((b==v).any() for v in (14,13,12,11,10)) for b in c])
        m=bool(full.any()); made+=m
        if c.max()<15 and s.max()<32256: C['died, 1024 made' if m else 'died, 1024 not made yet']+=1
print(which, 'reach 31744:', reach, '| 1024 made:', made, dict(C), {k:f"{100*v/reach:.2f}% of reach" for k,v in C.items()})
