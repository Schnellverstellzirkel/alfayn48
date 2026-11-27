# why.py TRACE CLASS (tech A, 2026-11-25): for each game in CLASS (look.py: game won d j karr board), the board at the small-sum-1024
# moment, oriented (16384 on cell 0, wall on row 0). Layout features: wall row = 16384 8192 4096 2048 ("full wall"), the 2048 off the
# wall row and where, the 1024 under the corner (cell 4), a stray (a tile under 1024) at the far end (cell 3). Cross-tab with order.
# For the disordered games with a full wall at the arrival but not at the 1024 moment, find the move that broke it (last board with a
# full wall), and print 20 of those moves as boards.
import sys, collections, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import orient, cells
d=np.fromfile(sys.argv[1],'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
C=[l.split() for l in open(sys.argv[2])]
def s(v): return '.' if v==0 else str(1<<int(v))
def show(c): return ' / '.join(' '.join(s(c[4*r+k]) for k in range(4)) for r in range(4))
def feat(b):
    try: o,=orient(b)
    except ValueError: return b,cells(b),False,-2,False,False
    c=cells(o); full=c[0]==14 and c[1]==13 and c[2]==12 and c[3]==11
    p11=[i for i in range(16) if c[i]==11]
    return o,c,full,(p11[0] if p11 else -1),c[4]==10,(0<c[3]<10)
tab=collections.defaultdict(lambda:[0,0,0]); broke=collections.Counter(); shown=0
for g,W,dd,j,ka,bh in C:
    g,W,dd,j,ka=int(g),int(W),int(dd),int(j),int(ka); G=d[st[g]:z[g]]; Bs=G[0::2]; Xs=G[1::2]
    o,c,full,p11,u1024,stray=feat(int(Bs[j])); ordd=dd<=16
    key=('full wall' if full else ('16384 out of its corner' if p11==-2 else f'2048 at cell {p11}'), '1024 under corner' if u1024 else '1024 elsewhere', 'stray at far end' if stray else '')
    q=tab[key]; q[0]+=1; q[1]+=ordd; q[2]+=W
    if not ordd and not full:
        fa=feat(int(Bs[ka]))[2]
        if fa:
            last=max(k for k in range(ka,j+1) if feat(int(Bs[k]))[2])
            b=int(Bs[last]); x=int(Xs[last]); ob,ox=orient(b,x)  # b has a full wall, so its top is in a corner
            cb,cx=cells(ob),cells(ox); what='16384 leaves the corner' if cx[0]!=14 else '2048 leaves the wall' if cx[3]!=11 else ('4096 leaves' if cx[2]!=12 else ('8192 leaves' if cx[1]!=13 else '16384 leaves'))
            broke[what]+=1
            if shown<20: shown+=1; print(f"game {g} won {W} moves before the sum {j-last}: {show(cb)}  ->  {show(cx)}  ({what})")
print("layout at the small-sum-1024 board: games, ordered share, won share")
for k,(n,o_,w) in sorted(tab.items(),key=lambda t:-t[1][0]): print(f"  {' | '.join(x for x in k if x):60s} {n:5d}  ordered {o_/n:.3f}  won {w/n:.3f}")
print("disordered games whose full wall broke between the arrival and the sum:", dict(broke))
