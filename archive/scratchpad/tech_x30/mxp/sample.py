# boards to move from the finished d8 games, every 4th, with tile sum, game id and the played afterstate
import numpy as np, glob, sys
out=sys.argv[1]; sh=np.arange(16,dtype=np.uint64)*np.uint64(4); rows=[]; gid=0
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0)
    if len(z)==0: continue
    st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<4: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s[0]!=s[1]: continue
        won=int(c.max()>=15)
        for i in range(0,len(g)-1,8): rows.append((gid,int(s[i]),won,int(g[i]),int(g[i+1])))
        gid+=1
with open(out,'w') as fo:
    for r in rows: fo.write('%016x\n'%r[3])
np.save(out+'.meta.npy',np.array(rows,dtype=np.uint64)); print(gid,'games',len(rows),'boards')
