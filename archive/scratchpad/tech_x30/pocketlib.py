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
