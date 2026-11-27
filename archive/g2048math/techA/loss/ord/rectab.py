# rectab.py NAME TRACEGLOB STEP (tech A, 2026-11-25; coordinator: does the record's player recognise our boards from 31744 on?).
# The record (macroxue 2048b, -DBIG_TUPLES, src/tuple.h) looks up two tables before its search: Tuple11 (fixed cells 0 1 2 4 5, the
# default IsRegular/IsGoal with kMaxAnchorRank 9; used when its prob > 0.1) and Tuple10 (fixed cells 0 1 2 4 5 6, its own IsRegular/
# IsGoal, kMaxAnchorRank 10). A board is looked up when, in one of the 8 symmetries, IsRegular holds and IsGoal does not. Board
# convention of the source: board[x][y], x the column, y the row, cell 4y+x. For each game reaching 31744 (1024..16384 present), the
# arrival board and every STEP-th board after it to the end: the share matched by Tuple11, by Tuple10, by neither; for the arrival,
# the first failing check of Tuple11 and Tuple10 in the frame with the 16384 on cell 0 and the 8192 on cell 1.
import sys, glob, collections, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply
def cl(b): return [(b>>(4*i))&15 for i in range(16)]
def t11(c):
    B=lambda x,y: c[4*y+x]
    if B(0,0)==0 or B(1,0)==0: return 'cell 0 or 1 empty'
    if B(0,0)==B(1,0) or B(1,0)==B(2,0): return 'equal neighbours in row 0'
    if B(0,1)<=B(1,1) or B(1,1)<=B(2,1): return 'row 1 not c4 > c5 > c6'
    if B(0,0)==B(0,1): return 'c0 = c4'
    if B(1,0)==B(1,1): return 'c1 = c5'
    if B(2,0)<=B(2,1): return 'c2 <= c6'
    if B(1,1)==B(2,0): return 'c5 = c2'
    a=min(9,min(B(1,1),B(2,0)))
    if B(2,1)>9: return 'cell 6 above 512'
    if B(3,0)>a-1: return f'cell 3 above {1<<(a-1)}'
    if B(3,1)>a-1: return f'cell 7 above {1<<(a-1)}'
    for x in range(4):
        if B(x,2)>a-1: return f'row 2 (cell {8+x}) above {1<<(a-1)}'
    for x in range(4):
        if B(x,3)>a-2: return f'row 3 (cell {12+x}) above {1<<(a-2)}'
    a=min(9,min(B(1,1),B(2,0))-1)
    if B(2,1)==a and (B(3,0)==a or B(3,1)==a or B(0,2)==a or B(1,2)==a or B(2,2)==a or B(3,2)==a or (B(3,1)==a-1 and (B(3,0)==a-1 or B(3,2)==a-1)) or (B(3,0)==a-1 and B(3,1)==a-2 and B(3,2)==a-2) or (B(2,2)==a-1 and (B(1,2)==a-1 or B(2,3)==a-1 or B(3,2)==a-1))): return 'goal'
    return None
def t10(c):
    B=lambda x,y: c[4*y+x]
    if B(0,0)==0 or B(1,0)==0: return 'cell 0 or 1 empty'
    if B(0,0)==B(1,0) or B(1,0)==B(2,0): return 'equal neighbours in row 0'
    if B(0,1)==B(1,1) or B(1,1)==B(2,1): return 'equal neighbours in row 1'
    if B(0,0)==B(0,1): return 'c0 = c4'
    if B(1,0)==B(1,1): return 'c1 = c5'
    if B(2,0)==B(2,1) or B(2,0)<=B(3,0): return 'c2 = c6 or c2 <= c3'
    a=min(B(0,1),B(1,1),B(2,1))
    if a>10: return 'row-1 block minimum above 1024'
    for (x,y,k) in ((3,0,1),(3,1,2),(0,2,1),(1,2,2),(2,2,3),(3,2,3),(0,3,3),(1,3,3),(2,3,3),(3,3,3)):
        if B(x,y)>a-k: return f'cell {4*y+x} above {1<<max(a-k,0)}'
    if (B(0,2)==a-1 and B(1,2)==a-2 and ((B(2,2)==a-3 and (B(2,3)==a-3 or B(3,2)==a-3)) or (B(1,3)==a-3 and (B(0,3)==a-3 or B(2,3)==a-3)))) or (B(3,0)==a-1 and B(3,1)==a-2 and B(3,2)==a-2-1 and (B(2,2)==a-3 or B(3,3)==a-3)): return 'goal'
    return None
def match(b):
    m11=m10=False
    for mp in MAPS:
        c=cl(apply(mp,b))
        if t11(c) is None: m11=True
        if t10(c) is None: m10=True
    return m11,m10
def frame(b):
    for mp in MAPS:
        c=cl(apply(mp,b))
        if c[0]==14 and c[1]==13: return c
    return None
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); name=sys.argv[1]; STEP=int(sys.argv[3])
arr=collections.Counter(); stage=collections.Counter(); why11=collections.Counter(); why10=collections.Counter(); ng=0
for f in sorted(glob.glob(sys.argv[2])):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int8); s=np.where(c>0,1<<c.astype(np.int64),0).sum(1)
        alt=s[0]==s[1]; G=g[0::2] if alt else g; B=c[0::2] if alt else c
        ok=np.all([(B==k).any(1) for k in range(10,15)],axis=0)&(B.max(1)<15); i0=np.flatnonzero(ok)
        if len(i0)==0: continue
        ng+=1; b=int(G[i0[0]]); m=match(b); arr[m]+=1
        fc=frame(b)
        if fc is not None and not m[0]: why11[t11(fc)]+=1
        if fc is not None and not m[1]: why10[t10(fc)]+=1
        for k in range(i0[0],len(G),STEP):
            if B[k].max()>=15: break
            stage[match(int(G[k]))]+=1
lab=lambda m: 'Tuple11' if m[0] else ('Tuple10' if m[1] else 'neither (search)')
print(f"{name}: {ng} games reach 31744")
def agg(C):
    o=collections.Counter()
    for k,v in C.items(): o[lab(k)]+=v
    t=sum(o.values()); return {k:round(v/t,3) for k,v in o.items()}, t
print("  arrival board (Tuple11 first, as the player looks it up):", agg(arr)[0])
a_,n=agg(stage); print(f"  every {STEP}th board of the stage ({n}):", a_)
print("  arrival, first failing check of Tuple11 (16384 on cell 0, 8192 on cell 1):", why11.most_common(6))
print("  arrival, first failing check of Tuple10:", why10.most_common(6))
