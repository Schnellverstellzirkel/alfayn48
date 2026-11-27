# reach of a dead-square rule (tech A 2026-11-24): after 31744 (1024 and 16384 on the board), the first board of each pocket episode
# (pocket: a tile of 64 or less with every neighbour 1024+ or wall; hole: an empty cell with every neighbour 1024+ or wall).
# Cause: the move made the pocket, or the spawn landed in a hole the move left. Alternative: a legal move at the board before
# whose afterstate has no pocket and no hole. Outcome: the game's win.
import numpy as np, glob, sys, collections
sys.path.insert(0, sys.argv[3]); from pocketlib import moves, NB
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def cl(x): return [int((x>>(4*i))&15) for i in range(16)]
def pk(c): return sum(1 for i in range(16) if 0<c[i]<=6 and all(c[j]>=10 for j in NB[i]))
def hole(c): return sum(1 for i in range(16) if c[i]==0 and all(c[j]>=10 for j in NB[i]))
R=collections.Counter(); W=collections.Counter(); ep=0
for f in sorted(glob.glob(sys.argv[1]))[:int(sys.argv[2])]:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=[int(x) for x in d[a0:e0]]; won=max(max(cl(x)) for x in g[-2:])>=15
        prev=0
        for k in range(2,len(g)-1,2):
            b=cl(g[k]); s=sum(1<<v for v in b if v)
            if not (31744<=s<32768 and 10 in b and 14 in b): prev=0; continue
            p=pk(b)
            if p>0 and prev==0:
                bp=cl(g[k-2]); ap=cl(g[k-1])
                cause='move' if pk(ap)>0 else ('spawn in hole' if hole(ap)>0 else 'other')
                alt=any(pk(m)==0 and hole(m)==0 for m in moves(bp))
                key=(cause,alt); R[key]+=1; W[key]+=won; ep+=1
            prev=p
print('pocket episodes',ep)
for k in sorted(R,key=str): print(k,R[k],'win %.2f'%(100*W[k]/R[k]))
