# fam.py (tech A 2026-11-27, task 2): the 50,948 real entries at 32640 by the arrangement of their 7 large tiles (256 and up, least of the
# 8 turns): count, sq8y's exact value (data's chain/entry32640_sq8y.txt, same order as lean_sq/entry32640.bin), and the real result of
# the control (ring0b). Free-region shape: the 9 cells not held by the 7 large tiles.
import numpy as np, sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
from f11lib import cells, pack, syms
M='/mnt/steamlibrary/g2048math'; L=M+'/lean_sq'
E=np.fromfile(f'{L}/entry32640.bin','<u8'); V=[float(l.split()[1]) for l in open(f'{M}/chain/entry32640_sq8y.txt') if not l.startswith('#')]
w0=[l.startswith('1') for l in open(f'{L}/ring0b.out')]
assert len(E)==len(V)==len(w0), (len(E),len(V),len(w0))
a8=set(np.fromfile(f'{M}/blk/sq8y/arr.bin','<u8').tolist())
def arr(b): return min(syms([v if v>=8 else 0 for v in cells(b)]))
def grid(b): c=cells(b); return ' / '.join(' '.join(f"{1<<v if v else '.'}" for v in c[4*r:4*r+4]) for r in range(4))
def tsum(b): return sum(1<<v for v in cells(b) if v)
T=collections.defaultdict(list)
for b,v,w in zip(E.tolist(),V,w0): T[arr(b)].append((v,w,tsum(b)))
print(f'{len(E)} entries, {len(T)} arrangements at the entry; mean exact value {np.nanmean(V):.4f}, real win {np.mean(w0):.4f}')
rows=sorted(T.items(),key=lambda x:-len(x[1]))
print('the 25 most common entry arrangements (count, share, sq8y exact value, real win of the control, mean entry sum):')
for a,x in rows[:25]:
    v=np.array([t[0] for t in x]); w=np.mean([t[1] for t in x]); s=np.mean([t[2] for t in x])
    print(f'   {len(x):6d} {len(x)/len(E):.3f}  V {np.nanmean(v):.4f}  win {w:.4f} +- {np.sqrt(w*(1-w)/len(x)):.4f}  sum {s:.0f} | {grid(a)}')
# the L family: top row 16384 8192 4096 2048 and 1024 512 256 down the first column (free 3x3 square)
Ls=[0]*16
for i,v in enumerate([14,13,12,11]): Ls[i]=v
Ls[4]=10; Ls[8]=9; Ls[12]=8
Lk=min(syms(Ls)); print('L family (row 16384 8192 4096 2048, column 1024 512 256, free 3x3 square): in sq8y\'s list', Lk in a8, '| entries', len(T.get(Lk,[])))
# every listed arrangement of 7 distinct large tiles whose free cells form a 3x3 square
sq=[]
for a in a8:
    c=cells(a); big=[i for i in range(16) if c[i]]
    if len(big)!=7: continue
    free=[i for i in range(16) if not c[i]]; rs=sorted({i//4 for i in free}); cs=sorted({i%4 for i in free})
    if len(rs)==3 and len(cs)==3 and rs[2]-rs[0]==2 and cs[2]-cs[0]==2: sq.append(a)
print(f'listed arrangements of 7 large tiles with a free 3x3 square: {len(sq)}')
for a in sq[:12]: print(f'      {grid(a)}   entries {len(T.get(a,[]))}')
n7=sum(1 for a in a8 if sum(1 for v in cells(a) if v)==7); print('listed arrangements with 7 large tiles:',n7,' with 8:',sum(1 for a in a8 if sum(1 for v in cells(a) if v)==8))
