# sqdiv.py (tech A 2026-11-27, task 3): where sqX and sq8y choose differently. Lean's ring pair: ring0b (stack5, sq8y) and ring1 (sqX asked
# before sq8y) on the same 50,948 entries at 32640+, seed 1127, traced. Per game the first board where the two arms play another move, with
# the arrangement (tiles of 256 and up, least of the 8 turns) of the board and of both afterstates against sq8y's list and sqX's list.
# Writes sqdiv.txt: game, index, tile sum, board, control move, arm move, classes, outcome of both arms.
import numpy as np, sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
from f11lib import cells, pack, syms, mv
L='/mnt/steamlibrary/g2048math/lean_sq'; M='/mnt/steamlibrary/g2048math'
a8=set(np.fromfile(f'{M}/blk/sq8y/arr.bin','<u8').tolist()); aX=set(np.fromfile(f'{L}/sqX/arr.bin','<u8').tolist())
def arr(b): return min(syms([v if v>=8 else 0 for v in cells(b)]))
# check the canonical form on the lists themselves
ok=sum(1 for x in a8 if arr(x)==x); print(f'sq8y list entries that are the least turn of themselves: {ok} of {len(a8)}')
def tsum(b): return sum(1<<v for v in cells(b) if v)
def games(f):
    t=np.fromfile(f,dtype='<u8'); z=np.flatnonzero(t==0); st=np.r_[0,z[:-1]+1]; return [t[a:b] for a,b in zip(st,z)]
w0=[l.startswith('1') for l in open(f'{L}/ring0b.out')]; w1=[l.startswith('1') for l in open(f'{L}/ring1.out')]
g0,g1=games(f'{L}/ring0b.tr'),games(f'{L}/ring1.tr'); print(len(g0),len(g1),'games')
def name(b,a):
    for d in 'LRUD':
        if mv(b,d)==a: return d
    return '?'
def cl(x): return 'sq8y' if x in a8 else 'new' if x in aX else 'out'
out=open('sqdiv.txt','w'); C=collections.Counter(); N=collections.Counter()
for i,(a,b) in enumerate(zip(g0,g1)):
    m=min(len(a),len(b)); k=next((j for j in range(m) if a[j]!=b[j]),None)
    if k is None: continue
    if k%2==0: C['differ at a board (spawn), not a move']+=1; continue
    bd=int(a[k-1]); a0=int(a[k]); a1=int(b[k]); s=tsum(bd)
    cb,c0,c1=cl(arr(bd)),cl(arr(a0)),cl(arr(a1)); d=int(w1[i])-int(w0[i])
    key=f'board {cb} | sq8y arm -> {c0} | sqX arm -> {c1}'; C[key]+=1; N[key]+=d
    out.write(f'{i} {k//2} {s} {bd:016x} {name(bd,a0)} {name(bd,a1)} {cb} {c0} {c1} {int(w0[i])} {int(w1[i])}\n')
out.close()
print('first divergences by arrangement class (games, net 32768 of the sqX arm):')
for k,v in sorted(C.items(),key=lambda x:-x[1]): print(f'   {k:60s} {v:5d}  net {N[k]:+d}')
