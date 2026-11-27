# notab2.py: the no-table full boards: is the board in the uni6x / uni8q frame, and does each legal move keep a spawn in the frame?
# A table gives no advice when all legal moves tie within 2e-4 or when its best value is 0. Depth-1 blind = no legal move has a
# spawn that lands in the frame (so the frame values every move at 0).
import numpy as np, collections
from g import *
from arr_sym import canon
def arrg(b,G): return sum(((b>>(4*i))&15)<<(4*i) for i in range(16) if ((b>>(4*i))&15)>=G)
def cn(x): return int(canon(np.array([x],dtype=np.uint64))[0])
def half(b,G): return sum(1<<v for v in cells(b) if 0<v<G)//2
A6=set(int(x) for x in canon(np.fromfile('/mnt/steamlibrary/g2048math/blk/uni6x/arr.bin','<u8')))
A8=set(int(x) for x in canon(np.fromfile('/mnt/steamlibrary/g2048math/blk/uni8q/arr.bin','<u8')))
def inf(b,G):
    if tsum(b)>32848 or max(cells(b))>=15: return False
    return (cn(arrg(b,G)) in (A6 if G==6 else A8)) and half(b,G)<=(80 if G==6 else 160)
def moves_in(b,G):
    out={}
    for d in legal(b):
        a=mv(b,d); c=cells(a); sp=[a|(v<<(4*i)) for i in range(16) if c[i]==0 for v in (1,2)]
        out[d]=sum(inf(x,G) for x in sp)/len(sp)
    return out
for fn in ('path_low_notab.txt','path_top_notab.txt'):
    C=collections.Counter()
    for l in open(fn):
        g,hx,s,m=l.split(); b=int(hx,16); s=int(s); G=6 if s<31744 else 8
        if not inf(b,G): C[(G,'board off the frame')]+=1; continue
        mi=moves_in(b,G); d=NAMES.index(m)
        if all(v==0 for v in mi.values()): C[(G,'in frame, depth-1 blind (every move leaves)')]+=1
        elif mi.get(d,0)==0: C[(G,'in frame, played move leaves, another stays')]+=1
        else: C[(G,'in frame, played move stays')]+=1
    print('==',fn)
    for k,v in sorted(C.items()): print(f'   G {k[0]}: {k[1]}: {v}')
