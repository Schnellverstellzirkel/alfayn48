# excur.py (tech A 2026-11-27): how the exact table uses excursions of large tiles in the last squeeze. Control games (ring0b: stack5
# from the 50,948 entries at 32640+). An excursion = a move at tile sum under 32768 that shifts a tile of 256 or more without merging
# one. Per game: excursions, whether the large tiles are back on the arrangement they left within 1, 2 or 4 moves, whether the spawn
# landed on a cell a large tile left, and the result of the game.
import sys, collections, io, contextlib, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/sqx'); sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
from f11lib import cells
L='/mnt/steamlibrary/g2048math/lean_sq'
def games(f):
    t=np.fromfile(f,dtype='<u8'); z=np.flatnonzero(t==0); st=np.r_[0,z[:-1]+1]; return [t[a:b].tolist() for a,b in zip(st,z)]
def tsum(c): return sum(1<<v for v in c if v)
def big(c): return tuple(v if v>=8 else 0 for v in c)
w0=[l.startswith('1') for l in open(f'{L}/ring0b.out')]; g0=games(f'{L}/ring0b.tr')
N=int(sys.argv[1]) if len(sys.argv)>1 else len(g0)
G=collections.Counter(); W=collections.Counter(); E=collections.Counter(); ex=[]
for i,g in enumerate(g0[:N]):
    B=[cells(x) for x in g[0::2]]; A=[cells(x) for x in g[1::2]]; n=0; failed=0
    for k in range(len(A)):
        b,a=B[k],A[k]
        if tsum(b)>=32768: break
        bb,ba=big(b),big(a)
        if bb==ba: continue
        if sum(1 for v in ba if v)!=sum(1 for v in bb if v): continue      # a merge of large tiles: not an excursion
        n+=1; E['excursions']+=1
        left=[c for c in range(16) if bb[c] and not ba[c]]
        hit = k+1<len(B) and any(B[k+1][c]!=0 and big(B[k+1])[c]==0 for c in left)
        E['the spawn lands on a cell a large tile left']+=hit
        back=None
        for j in (1,2,3,4):
            if k+j<len(A) and big(A[k+j])==bb: back=j; break
        E[f'back on the arrangement after {back} moves' if back else 'not back within 4 moves']+=1
        if hit:
            E['after such a spawn: back within 4 moves']+= back is not None
            if back is None: failed+=1
        if len(ex)<6 and hit and back is None: ex.append((i,k))
    key='no excursion' if n==0 else '1 excursion' if n==1 else '2 to 4' if n<=4 else '5 or more'
    G[key]+=1; W[key]+=w0[i]
    if failed: G['a spawn blocked the way back at least once']+=1; W['a spawn blocked the way back at least once']+=w0[i]
print(f'{N} control games; excursions before 32768: {E["excursions"]} ({E["excursions"]/N:.2f} a game)')
for k,v in E.items(): print(f'   {k}: {v} ({v/max(E["excursions"],1):.3f})')
for k in ('no excursion','1 excursion','2 to 4','5 or more','a spawn blocked the way back at least once'):
    if G[k]: print(f'   games with {k:45s} {G[k]:6d} ({G[k]/N:.3f})  win {W[k]/G[k]:.4f}')
def grid(c): return ' / '.join(' '.join(f"{1<<v if v else '.'}" for v in c[4*r:4*r+4]) for r in range(4))
for i,k in ex[:4]:
    g=g0[i]; print(f'== game {i} ({"won" if w0[i] else "lost"}), move {k}:')
    for j in range(k,min(k+4,len(g)//2)): print('     ',grid(cells(g[2*j])),' -> ',grid(cells(g[2*j+1])))
