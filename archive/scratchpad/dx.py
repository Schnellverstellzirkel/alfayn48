import numpy as np, sys, random
M='/mnt/steamlibrary/g2048math/pools/'
w=np.fromfile(M+'trace_f94_3ply_16384.bin',dtype=np.uint64)
z=np.flatnonzero(w==0); st=np.concatenate(([0],z[:-1]+1)); en=z
X=int(sys.argv[1]); N=int(sys.argv[2]); random.seed(int(sys.argv[3]) if len(sys.argv)>3 else 1)
def cells(b): return [(int(b)>>(4*i))&15 for i in range(16)]
def tsum(b): return sum((1<<e) for e in cells(b) if e)
def show(b):
    c=cells(b); return [' '.join('%2d'%c[4*r+k] if c[4*r+k] else ' .' for k in range(4)) for r in range(4)]
games=[w[a:b] for a,b in zip(st,en) if b>a]
dead=[i for i,g in enumerate(games) if X-256<=tsum(g[-1])<X+256]
print(len(dead),'games end with tile sum in',X-256,X+256)
for i in random.sample(dead,N):
    g=games[i]; offs=[60,40,30,24,18,14,11,9,7,6,5,4,3,2,1,0]
    print('game',i,'final sum',tsum(g[-1]))
    print('  '.join('%-11s'%('-%d s%d'%(o,tsum(g[-1-o]))) for o in offs))
    rows=[show(g[-1-o]) for o in offs]
    for r in range(4): print('  '.join(x[r] for x in rows))
