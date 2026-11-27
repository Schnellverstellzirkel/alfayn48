# mini2.py SHAPE MODEL (tech A 2026-11-27): the last build as an exact small game, by layers of tile sum with numpy (the fast version of
# mini.py; same rules). The 7 large tiles stand still. The 9 other cells start with one 128 on the cell beside the 256 and must make a
# 256 (win at the move that makes it). Spawn 2 with 0.9, 4 with 0.1, uniform over the empty cells.
# SHAPE strip (free = r1c3 and rows 2 and 3) | square (free = rows 1 to 3 of columns 1 to 3).
# MODEL frozen: only moves that shift no large tile in the real game (strip: L, U, and R when r1c3 is filled; square: L, U).
# MODEL walls: all four moves, the large tiles are walls (the ceiling of what excursions can give: every excursion returns for free).
import numpy as np, sys, itertools
SHAPE,MODEL=sys.argv[1],sys.argv[2]
if SHAPE=='strip':
    # region index: 0 = r1c3, 1..4 = row 2 (c0..c3), 5..8 = row 3
    LINES={'L':[[0],[1,2,3,4],[5,6,7,8]],'R':[[0],[4,3,2,1],[8,7,6,5]],'U':[[1,5],[2,6],[3,7],[0,4,8]],'D':[[5,1],[6,2],[7,3],[8,4,0]]}
    START=0
else:
    # region index: r*3+c for rows 1..3, cols 1..3 ; the 128 starts at the corner beside the large tiles
    LINES={'L':[[0,1,2],[3,4,5],[6,7,8]],'R':[[2,1,0],[5,4,3],[8,7,6]],'U':[[0,3,6],[1,4,7],[2,5,8]],'D':[[6,3,0],[7,4,1],[8,5,2]]}
    START=0
def slide(v):
    t=[x for x in v if x]; o=[]; j=0; win=False
    while j<len(t):
        if j+1<len(t) and t[j]==t[j+1]:
            if t[j]==7: win=True
            o.append(min(t[j]+1,7)); j+=2
        else: o.append(t[j]); j+=1
    return o+[0]*(len(v)-len(o)), win
TAB={}
for n in (1,2,3,4):
    out=np.zeros((8**n,n),np.uint8); w=np.zeros(8**n,bool)
    for code in range(8**n):
        v=[(code>>(3*i))&7 for i in range(n)]; o,wn=slide(v); out[code]=o; w[code]=wn
    TAB[n]=(out,w)
def digits(s): return np.stack([(s>>(3*k))&7 for k in range(9)],1).astype(np.int64)
def pack(d): return sum(d[:,k].astype(np.int64)<<(3*k) for k in range(9))
def moves(s):
    """for each direction: afterstate codes, win flags, legal flags (legal = the state changes, or it wins)"""
    d=digits(s); res={}
    for nm,lines in LINES.items():
        nd=d.copy(); win=np.zeros(len(s),bool)
        for ln in lines:
            n=len(ln); code=sum(d[:,c]<<(3*i) for i,c in enumerate(ln)); o,w=TAB[n]; win|=w[code]; oo=o[code]
            for i,c in enumerate(ln): nd[:,c]=oo[:,i]
        a=pack(nd); legal=(a!=s)|win
        if MODEL=='frozen':
            if SHAPE=='strip':
                if nm=='D': legal&=False
                if nm=='R': legal&=(d[:,0]!=0)
            else:
                if nm in 'RD': legal&=False
        res[nm]=(a,win,legal)
    return res
def children(a):
    """afterstates -> list over cells of (mask empty, child with a 2, child with a 4)"""
    d=digits(a); out=[]
    for k in range(9):
        m=d[:,k]==0; out.append((m,a+(1<<(3*k)),a+(2<<(3*k))))
    return out, (d==0).sum(1)
# forward: boards to move by tile sum of the region
s0=np.array([7<<(3*START)],np.int64); L={}
ch,ne=children(s0)
def add(S,x):
    if len(x): L.setdefault(S,[]).append(x)
for k,(m,c2,c4) in enumerate(ch): add(130,c2[m]); add(132,c4[m])
S=130; states={}; total=0
while S<=max(L) if L else False:
    if S in L:
        st=np.unique(np.concatenate(L.pop(S))); states[S]=st; total+=len(st)
        for nm,(a,win,legal) in moves(st).items():
            a=np.unique(a[legal&~win])
            if len(a)==0: continue
            ch,ne=children(a)
            for k,(m,c2,c4) in enumerate(ch): add(S+2,c2[m]); add(S+4,c4[m])
    S+=2
print(f'{SHAPE} {MODEL}: {total} boards to move, tile sums of the free cells {min(states)} to {max(states)}',flush=True)
# backward
V={}
def look(S,x):
    st=states.get(S)
    if st is None: return np.zeros(len(x))
    i=np.searchsorted(st,x); i=np.minimum(i,len(st)-1); ok=st[i]==x
    return np.where(ok,V[S][i],0.0)
for S in sorted(states,reverse=True):
    st=states[S]; best=np.zeros(len(st))
    for nm,(a,win,legal) in moves(st).items():
        ch,ne=children(a); tot=np.zeros(len(st))
        for k,(m,c2,c4) in enumerate(ch):
            if m.any(): tot+=np.where(m,0.9*look(S+2,c2)+0.1*look(S+4,c4),0.0)
        val=np.where(win,1.0,tot/np.maximum(ne,1)); val=np.where(legal,val,0.0); best=np.maximum(best,val)
    V[S]=best
    for T in list(V):
        if T>S+4: del V[T]
ch,ne=children(s0); tot=0.0
for k,(m,c2,c4) in enumerate(ch):
    if m[0]: tot+=0.9*look(130,c2)[0]+0.1*look(132,c4)[0]
print(f'{SHAPE} {MODEL}, a 128 beside the 256 and 8 empty cells: P(256 made) = {tot/ne[0]:.5f}')
