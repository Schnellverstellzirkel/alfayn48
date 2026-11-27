# first board of each rung-4 game whose rows 0 and 1 (some symmetry) equal the pattern; writes full canonical boards and outcomes
import numpy as np, glob, sys, pickle
sys.path.insert(0, sys.argv[1]); from lib import SY
P=[int(x) for x in sys.argv[2].split(',')]; out=sys.argv[3]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
rows=[]
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a,e in zip(st,z):
        g=d[a:e]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s[0]!=s[1] or s[0]>64: continue
        B=c[0::2]; won=bool(c.max()>=15)
        cand=np.flatnonzero((B.max(1)==P[0])&(np.where(B>0,1<<B,0).sum(1)>=sum(1<<x for x in P)))
        for j in cand:
            Q=B[j][SYA]; m=np.flatnonzero((Q[:,:8]==P).all(1))
            if len(m): rows.append((Q[m[0]].tolist(),won)); break
pickle.dump(rows,open(out,'wb')); print(len(rows), "entries, won", sum(r[1] for r in rows))
with open(out+'.b','w') as fo:
    for b,_ in rows: fo.write(' '.join(map(str,b))+'\n')
