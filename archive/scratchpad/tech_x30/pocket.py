# after-31744 shape analysis (tech A 2026-11-23, round 3 ideas 8 and 6): every 3rd board to move with tile sum 31744..32767 and a
# 1024 present. Pocket = a tile of 64 or less whose every neighbour is a tile of 1024 or more or the wall (Sokoban dead square).
# Tempo = number of legal moves that move no tile of 1024 or more. Build site = empty cells or tiles <= 64 next to the 1024.
# Outcome: death within the next 40 boards (lost game), and the game's win.
import numpy as np, glob, sys, collections
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
R=collections.defaultdict(lambda:[0,0,0])
NB=[[j for j in (i-4 if i//4 else -1, i+4 if i//4<3 else -1, i-1 if i%4 else -1, i+1 if i%4<3 else -1) if j>=0] for i in range(16)]
def row_move(r):
    t=[x for x in r if x]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o))
def moves(c):
    g=[list(c[i*4:i*4+4]) for i in range(4)]; out=[]
    for d in range(4):
        if d==0: n=[row_move(r) for r in g]
        elif d==1: n=[row_move(r[::-1])[::-1] for r in g]
        else:
            cols=[[g[r][k] for r in range(4)] for k in range(4)]
            m=[row_move(x) if d==2 else row_move(x[::-1])[::-1] for x in cols]; n=[[m[k][r] for k in range(4)] for r in range(4)]
        f=[x for r in n for x in r]
        if f!=list(c): out.append(f)
    return out
def add(k,dead,won): R[k][0]+=1; R[k][1]+=dead; R[k][2]+=won
for f in sorted(glob.glob(sys.argv[1]))[:int(sys.argv[2])]:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]; B=g[0::2]; C=((B[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        won=int(C.max()>=15); S=np.where(C>0,1<<C,0).sum(1); n=len(C)
        ix=np.flatnonzero((S>=31744)&(S<32768)&(C==10).any(1)&(C==14).any(1))
        for t in ix[::3]:
            c=[int(x) for x in C[t]]; dead=int((not won) and n-1-t<=40)
            pk=sum(1 for i in range(16) if 0<c[i]<=6 and all(c[j]>=10 for j in NB[i]))
            mv=moves(c); big=[i for i in range(16) if c[i]>=10]
            tempo=sum(1 for m in mv if all(m[i]==c[i] for i in big))
            p10=c.index(10); site=sum(1 for j in NB[p10] if c[j]<=6)
            e=c.count(0); eb=min(e,3)
            add(('pocket',min(pk,2)),dead,won); add(('pocket',min(pk,2),'e',eb),dead,won)
            add(('tempo',tempo),dead,won); add(('tempo',tempo,'e',eb),dead,won)
            add(('site',site),dead,won); add(('site',site,'e',eb),dead,won)
for k in sorted(R,key=str): m,dd,w=R[k]; print(k,m,'dead40 %.2f'%(100*dd/max(m,1)),'win %.2f'%(100*w/max(m,1)))
