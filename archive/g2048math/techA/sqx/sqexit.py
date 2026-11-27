# sqexit.py (tech A 2026-11-27, task 3): the anatomy of sqX's steps onto its 501 new arrangements in the ring arm (ring1). Per game that
# stands on a new arrangement: the last in-list board, the move onto the new arrangement, which large tiles change cell, how long the arm
# stays off sq8y's list, and how it ends. Boards are turned so that the 16384 is in the top-left corner and the 8192 beside it in row 0.
import numpy as np, sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
from f11lib import cells, pack, syms, mv
L='/mnt/steamlibrary/g2048math/lean_sq'; M='/mnt/steamlibrary/g2048math'
a8=set(np.fromfile(f'{M}/blk/sq8y/arr.bin','<u8').tolist()); aX=set(np.fromfile(f'{L}/sqX/arr.bin','<u8').tolist())
cache={}
def arr(b): return min(syms([v if v>=8 else 0 for v in cells(b)]))
def cl(b):
    k=tuple(v if v>=8 else 0 for v in cells(b)); r=cache.get(k)
    if r is None:
        x=min(syms(list(k))); r=0 if x in a8 else 1 if x in aX else 2; cache[k]=r
    return r
def games(f):
    t=np.fromfile(f,dtype='<u8'); z=np.flatnonzero(t==0); st=np.r_[0,z[:-1]+1]; return [t[a:b] for a,b in zip(st,z)]
def term(b): cc=cells(b); return any(x==15 for x in cc) or any(cc.count(e)>=2 for e in range(10,15))
def tsum(b): return sum(1<<v for v in cells(b) if v)
def grid(b): c=cells(b); return ' / '.join(' '.join(f"{1<<v if v else '.'}" for v in c[4*r:4*r+4]) for r in range(4))
# the 8 turns as cell permutations, to turn a board and a move together
def turns():
    out=[]
    for t in range(8):
        idx=list(range(16)); g=[idx[4*r:4*r+4] for r in range(4)]
        if t&1: g=[r[::-1] for r in g]
        if t&2: g=g[::-1]
        if t&4: g=[list(q) for q in zip(*g)]
        out.append([v for r in g for v in r])
    return out
TU=turns()
def orient(b):
    c=cells(b)
    for p in TU:
        d=[c[p[i]] for i in range(16)]
        if d[0]==14 and d[1]==13: return p
    for p in TU:
        d=[c[p[i]] for i in range(16)]
        if d[0]==14: return p
    return TU[0]
def turn(b,p): c=cells(b); return pack([c[p[i]] for i in range(16)])
def name(b,a):
    for d in 'LRUD':
        if mv(b,d)==a: return d
    return '?'
w0=[l.startswith('1') for l in open(f'{L}/ring0b.out')]; w1=[l.startswith('1') for l in open(f'{L}/ring1.out')]
g0,g1=games(f'{L}/ring0b.tr'),games(f'{L}/ring1.tr')
D={int(l.split()[0]):l.split() for l in open('sqdiv.txt')}
rows=[]; A=collections.Counter(); out=open('sqexit.txt','w')
for i in D:
    g=g1[i]; k=None
    for j in range(len(g)):
        b=int(g[j])
        if term(b): break
        if cl(b)==1: k=j; break
    if k is None: continue
    # k is the first word on a new arrangement: an afterstate (odd index) when a move stepped onto it, a board (even) when a spawn cannot change the arrangement, so it is odd
    bd=int(g[k-1]); af=int(g[k]); p=orient(bd); tb=turn(bd,p); ta=turn(af,p); mvn=name(tb,ta)
    moved=[1<<cells(tb)[c] for c in range(16) if cells(tb)[c]>=8 and cells(ta)[c]!=cells(tb)[c]]
    # how long off sq8y's list, and whether it comes back
    n=0; back=None
    for j in range(k,len(g)):
        b=int(g[j])
        if term(b): back='terminal'; break
        if cl(b)==0: back='back in the list'; break
        n+=1
    if back is None: back='dies off the list' if not w1[i] else 'ends'
    A[arr(af)]+=1
    rows.append(dict(i=i,k=k,sum=tsum(bd),mv=mvn,moved=tuple(sorted(moved)),n=n//2,back=back,w0=w0[i],w1=w1[i],empty=sum(1 for v in cells(bd) if v==0),first=(k//2==int(D[i][1]))))
    out.write(f"{i} {tsum(bd)} {mvn} moved {moved} off-list moves {n//2} {back} control {int(w0[i])} arm {int(w1[i])} | {grid(tb)}  ->  {grid(ta)}\n")
out.close(); R=rows; print(f'games where the arm steps onto a new arrangement: {len(R)}; arm wins {sum(r["w1"] for r in R)}, control wins {sum(r["w0"] for r in R)}')
def tab(f,nm):
    T=collections.defaultdict(lambda:[0,0,0])
    for r in R: t=T[f(r)]; t[0]+=1; t[1]+=r['w1']; t[2]+=r['w0']
    print('==',nm)
    for k,t in sorted(T.items(),key=lambda x:-x[1][0])[:14]: print(f'   {str(k):44s} games {t[0]:4d}  arm wins {t[1]:4d}  control wins {t[2]:4d}  net {t[1]-t[2]:+d}')
tab(lambda r:r['moved'],'large tiles that change cell on the step'); tab(lambda r:r['mv'],'move, board turned (16384 top-left, 8192 beside it in row 0)')
tab(lambda r:r['back'],'how the stretch off the list ends'); tab(lambda r:(r['sum']//8)*8,'tile sum of the step (bands of 8)'); tab(lambda r:r['empty'],'empty cells before the step')
tab(lambda r:min(r['n'],6),'moves off the list (6 = 6 or more)')
print(f'distinct new arrangements stepped onto: {len(A)} of {len(aX)-len(a8)}; the top 10 carry {sum(v for _,v in A.most_common(10))} of {len(R)} steps')
