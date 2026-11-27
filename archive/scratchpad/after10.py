import numpy as np, sys, random
w=np.fromfile(sys.argv[1],dtype=np.uint64); Y=int(sys.argv[2]); N=int(sys.argv[3])
z=np.flatnonzero(w==0); st=np.concatenate(([0],z[:-1]+1))
def cells(b): return [(int(b)>>(4*i))&15 for i in range(16)]
def tsum(c): return sum((1<<e) for e in c if e)
def show(c): return [' '.join('%2d'%c[4*r+q] if c[4*r+q] else ' .' for q in range(4)) for r in range(4)]
random.seed(5); out=[]
for a,b in zip(st,z):
    g=w[a:b]
    if len(g)==0 or tsum(cells(g[-1]))>=Y+252: continue
    t=next((k for k in range(len(g)) if sum(1 for x in cells(g[k]) if x==10)>=1),None)
    if t is None: continue
    out.append((g,t))
print(len(out),'lost games in which a 1024 was made')
for g,t in random.sample(out,N):
    seq=[cells(x) for x in g[max(0,t-3):t+11]]
    print('  '.join('%-11s'%('s%+d'%(tsum(c)-Y)) for c in seq)); rows=[show(c) for c in seq]
    for r in range(4): print('  '.join(x[r] for x in rows))
    print()
