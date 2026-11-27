import numpy as np, sys
M='/mnt/steamlibrary/g2048math/pools/'
w=np.fromfile(M+'trace_f94_3ply_16384.bin',dtype=np.uint64)
z=np.flatnonzero(w==0); st=np.concatenate(([0],z[:-1]+1)); en=z
def cells(b): return [(int(b)>>(4*i))&15 for i in range(16)]
def tsum(b): return sum((1<<e) for e in cells(b) if e)
def show(b):
    c=cells(b); return [' '.join('%2d'%c[4*r+k] if c[4*r+k] else ' .' for k in range(4)) for r in range(4)]
games=[w[a:b] for a,b in zip(st,en) if b>a]
print(len(games),'games')
fin=[(tsum(g[-1]),max(cells(g[-1]))) for g in games]
dead=[i for i,(s,m) in enumerate(fin) if m<15 and s<31744]
print(len(dead),'deaths below 31744')
import random; random.seed(int(sys.argv[1]) if len(sys.argv)>1 else 1)
for i in random.sample(dead,int(sys.argv[2]) if len(sys.argv)>2 else 6):
    g=games[i]; offs=[80,50,35,25,18,12,8,5,3,2,1,0]
    offs=[o for o in offs if o<len(g)]
    print('game',i,'length',len(g),'final sum',fin[i][0])
    print('   '.join('%-11s'%('-%d s%d'%(o,tsum(g[-1-o]))) for o in offs))
    rows=[show(g[-1-o]) for o in offs]
    for r in range(4): print('   '.join(x[r] for x in rows))
