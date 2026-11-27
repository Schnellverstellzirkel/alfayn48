# snake.py: features of free11 boards along the ideal snake (boustrophedon path from the 16384 corner along the chain wall).
import sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
def path(b):
    c=cells(b); i=c.index(max(c)); r,cc=divmod(i,4)
    if (r,cc) not in ((0,0),(0,3),(3,0),(3,3)): return None
    dr=1 if r==0 else -1; dc=1 if cc==0 else -1
    # chain wall: the direction where the 8192 (or the next largest) sits next to the corner
    a=c[(r)*4+cc+dc]; b_=c[(r+dr)*4+cc]
    rows = a>=b_    # True: chain along the row of the corner
    P=[]
    for k in range(4):
        line=[(r+dr*k, cc+dc*j) if rows else (r+dr*j, cc+dc*k) for j in range(4)]
        if k%2: line=line[::-1]
        P+=line
    return [c[x*4+y] for x,y in P]
def feats(b):
    p=path(b)
    if p is None: return None
    ch = p[:4]==[14,13,12,10]
    # halving run after the 1024: 512, 256, ... each exactly half of the one before
    h=0; v=10
    for x in p[4:]:
        if x==v-1: h+=1; v=x
        else: break
    # strictly decreasing run along the path from the start
    m=1
    while m<16 and p[m] and p[m]<p[m-1]: m+=1
    return dict(chain=ch, halving=h, mono=m, empty=sum(1 for x in p if x==0), path=p)
def feeder(b):
    """the cells after the halving run's tail along the snake: aligned = the next cell holds the largest tile of the next four;
    reversed = the largest of the next four sits two or three cells away and the next cell holds under half of it (or is empty)."""
    f=feats(b)
    if not f or not f['chain']: return None
    p=f['path']; t=3+f['halving']; seg=p[t+1:t+5]
    if len(seg)<4 or max(seg)==0: return 'empty'
    m=max(seg); j=seg.index(m)
    if j==0: return 'aligned'
    if j>=2 and seg[0]<m-1: return 'reversed'
    return 'middle'
def pathcells(b):
    c=cells(b); i=c.index(max(c)); r,cc=divmod(i,4)
    if (r,cc) not in ((0,0),(0,3),(3,0),(3,3)): return None
    dr=1 if r==0 else -1; dc=1 if cc==0 else -1
    rows = c[r*4+cc+dc]>=c[(r+dr)*4+cc]
    P=[]
    for k in range(4):
        line=[(r+dr*k, cc+dc*j) if rows else (r+dr*j, cc+dc*k) for j in range(4)]
        if k%2: line=line[::-1]
        P+=[x*4+y for x,y in line]
    return P
def exposes(b, a):
    """the move b -> a (afterstate) empties the cell next to the halving tail (path index tail+1) without merging into the tail."""
    f=feats(b)
    if not f or not f['chain']: return None
    P=pathcells(b); t=3+f['halving']
    if t+1>=16: return None
    cb=cells(b); ca=cells(a); fc=P[t+1]
    if cb[fc]==0: return None
    if ca[fc]!=0: return False
    return ca[P[t]]==cb[P[t]]   # tail unchanged: the feeder tile left without merging
