# exc2.py TRACE [EXAMPLES]: in the stretch before the 2048 (16384 8192 4096 parked, no 2048), moves by the number of tiles
# of 64 and more that change cell without merging, and whether they move along rows or along columns of the turned board.
import sys, numpy as np, collections
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def turn(c,s):
    o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=(q,r) if s&4 else (r,q)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            o[4*r2+c2]=c[4*r+q]
    return o
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
b=np.fromfile(sys.argv[1],dtype=np.uint64); nex=int(sys.argv[2]) if len(sys.argv)>2 else 0
z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1]); H=collections.Counter(); kind=collections.Counter(); ng=len(z); shown=0; nm=0
for s,e in zip(st,z):
    prev=None
    for i in range(s,e):
        c=cells(b[i])
        if not (c.count(14)==1 and c.count(13)==1 and c.count(12)==1 and c.count(11)==0): prev=None; continue
        if prev is not None:
            nm+=1; big=[v for v in range(6,15) if prev.count(v)==1 and c.count(v)==1]
            mv=[v for v in big if prev.index(v)!=c.index(v)]; same=sorted(v for v in prev if v>=6)==sorted(v for v in c if v>=6)
            if same and len(mv)>=3:
                H[len(mv)]+=1
                for q in range(8):
                    t=turn(prev,q)
                    if t[0]==14 and t[1]==13: break
                t2=turn(c,q); rows=all(t.index(v)//4==t2.index(v)//4 for v in mv); par=any(v>=12 for v in mv)
                kind[('parked tile moves, ' if par else 'chain tiles only, ')+('along the rows' if rows else 'along the columns')]+=1
                if shown<nex and not par: shown+=1; print('   ',fmt(t)); print('  ->',fmt(t2)); print()
        prev=c
print(sys.argv[1].split('/')[-1],f'{ng} games, {nm} moves; moves that shift 3 or more tiles of 64 and more without a merge: {sum(H.values())} ({sum(H.values())/ng:.2f} per game)',dict(sorted(H.items())),dict(kind))
