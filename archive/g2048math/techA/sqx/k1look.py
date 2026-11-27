# k1look.py (tech A 2026-11-27): Lean's certain-death afterstates (K1: one hole, no equal neighbours, a 2 beside the hole and no 4, so a 4
# in the hole ends the game) from lean_sq/f4_path.pkl. For the board before the move: every legal move, with the afterstate's large-tile
# arrangement in sq8y's list, in sqX's list or in neither, its empty cells, and the chance that the next tile leaves no move.
import pickle, sys, collections, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
from f11lib import cells, pack, syms, mv
M='/mnt/steamlibrary/g2048math'; L=M+'/lean_sq'
a8=set(np.fromfile(f'{M}/blk/sq8y/arr.bin','<u8').tolist()); aX=set(np.fromfile(f'{L}/sqX/arr.bin','<u8').tolist())
def cl(b): x=min(syms([v if v>=8 else 0 for v in cells(b)])); return 'list' if x in a8 else 'sqX' if x in aX else 'OFF'
def legal(b): return [d for d in 'LRUD' if mv(b,d)!=b]
def pdie(a):
    c=cells(a); e=[i for i in range(16) if c[i]==0]; p=0.0
    for i in e:
        for v,w in ((1,0.9),(2,0.1)):
            if not legal(a|(v<<(4*i))): p+=w/len(e)
    return p
def grid(b): c=cells(b); return ' / '.join(' '.join(f"{1<<v if v else '.'}" for v in c[4*r:4*r+4]) for r in range(4))
def tsum(b): return sum(1<<v for v in cells(b) if v)
rows=pickle.load(open(f'{L}/f4_path.pkl','rb')); K=[r for r in rows if r[4]==1]
print(len(rows),'afterstates,',len(K),'K1 afterstates')
C=collections.Counter(); off=collections.Counter(); N=int(sys.argv[1]) if len(sys.argv)>1 else 8; shown=0
for r in K:
    g,k,x,bk=r[0],r[1],r[2],r[3]; mvs=legal(bk); info=[]
    for d in mvs:
        a=mv(bk,d); info.append((d,a,cl(a),sum(1 for v in cells(a) if v==0),pdie(a),a==x))
    offm=[i for i in info if i[2]!='list']; C[len(mvs)]+=1
    best_off=min((i[4] for i in offm),default=None)
    off['an off-list move exists']+=bool(offm); off['an off-list move with no next-tile death']+=any(i[4]==0 for i in offm)
    off['an off-list move with 2 or more empty cells']+=any(i[3]>=2 for i in offm); off['an off-list move with 3 or more empty cells']+=any(i[3]>=3 for i in offm)
    if shown<N and offm:
        shown+=1; print(f'== game {g} move {k} sum {tsum(bk)} | {grid(bk)} | sqX value of the board {r[5]:.3f}, second move {r[6]:.3f}, the game {"won" if r[9] else "lost"}')
        for d,a,c,e,p,pl in info: print(f'      {d} {"PLAYED" if pl else "      "} {c:4s} empty {e} next-tile death {p:.3f} | {grid(a)}')
print('legal moves on the board before:',dict(C)); [print(f'   {k}: {v} of {len(K)} ({v/len(K):.3f})') for k,v in off.items()]
