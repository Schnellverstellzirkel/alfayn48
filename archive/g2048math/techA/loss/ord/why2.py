# why2.py TRACE CLASS (tech A): inside the "full wall, 1024 under the corner" group at the small-sum-1024 board, the snake read of the
# small tiles (cells 4 5 6 7 11 10 9 8 15 14 13 12, oriented): the length of the non-increasing run from cell 4, the first cell where it
# breaks, and what breaks it (a tile bigger than its predecessor). Cross-tab with Lean's order and the win. Then the two wall breaks
# (2048 off the wall, 16384 out of the corner) between the arrival and the sum, with their won share.
import sys, collections, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import orient, cells
d=np.fromfile(sys.argv[1],'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
C=[l.split() for l in open(sys.argv[2])]
PATH=[4,5,6,7,11,10,9,8,15,14,13,12]
def s(v): return '.' if v==0 else str(1<<int(v))
def show(c): return ' / '.join(' '.join(s(c[4*r+k]) for k in range(4)) for r in range(4))
tab=collections.defaultdict(lambda:[0,0,0]); ex=collections.defaultdict(list)
for g,W,dd,j,ka,bh in C:
    g,W,dd,j=int(g),int(W),int(dd),int(j); G=d[st[g]:z[g]]; b=int(G[0::2][j])
    try: o,=orient(b)
    except ValueError: continue
    c=cells(o)
    if not (c[0]==14 and c[1]==13 and c[2]==12 and c[3]==11 and c[4]==10): continue
    v=[c[i] for i in PATH]; run=1
    while run<len(v) and v[run]!=0 and v[run]<=v[run-1]: run+=1
    brk='run reaches the 4th row' if run>=8 else f"breaks at path step {run} (cell {PATH[run]:x})"+(' on an empty cell' if v[run]==0 else ' on a larger tile')
    q=tab[brk]; q[0]+=1; q[1]+=dd<=16; q[2]+=W
    if len(ex[brk])<4 and dd>16: ex[brk].append(show(c))
print("full wall with the 1024 under the corner, at the small-sum-1024 board: snake run from cell 4")
for k,(n,o_,w) in sorted(tab.items(),key=lambda t:-t[1][0]): print(f"  {k:55s} {n:5d}  ordered {o_/n:.3f}  won {w/n:.3f}"); [print("      e.g. "+e) for e in ex[k][:3]]
