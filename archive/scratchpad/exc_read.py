# exc_read.py TRACE [EXAMPLES]: excursions of the parked tiles in the stretch before the 2048 (16384 8192 4096 parked, no 2048 yet):
# a move after which one of the three parked tiles stands on another cell. Counts, how long until they are all back, examples.
import sys, numpy as np
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
b=np.fromfile(sys.argv[1],dtype=np.uint64); nex=int(sys.argv[2]) if len(sys.argv)>2 else 0
z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1]); ng=len(z); ev=0; gw=0; back=[]; shown=0; lost_after=0; moves=0
for s,e in zip(st,z):
    C=[cells(x) for x in b[s:e]]; had=False; i=0
    def ok(c): return c.count(14)==1 and c.count(13)==1 and c.count(12)==1 and c.count(11)==0
    def pos(c): return (c.index(14),c.index(13),c.index(12))
    while i+1<len(C):
        if not ok(C[i]) or not ok(C[i+1]): i+=1; continue
        moves+=1
        if pos(C[i+1])!=pos(C[i]):
            home=pos(C[i]); j=i+1
            while j<len(C) and ok(C[j]) and pos(C[j])!=home: j+=1
            ret = j<len(C) and ok(C[j]) and pos(C[j])==home
            ev+=1; had=True; back.append(j-i if ret else -1)
            if shown<nex and ret and j-i<=3:
                shown+=1; print('   before  ',fmt(C[i])); print('   out     ',fmt(C[i+1])); print('   back    ',fmt(C[j])); print()
            i=j if ret else j
        else: i+=1
    gw+=had
back=np.array(back) if back else np.array([0])
print(f"{sys.argv[1].split('/')[-1]}: {ng} games, {moves} moves in the stretch; a parked tile left its cell {ev} times ({ev/ng:.2f} per game, {100*gw/ng:.1f}% of the games); back on the same cells after 1 move {int((back==1).sum())}, 2 moves {int((back==2).sum())}, 3 to 5 {int(((back>=3)&(back<=5)).sum())}, more {int((back>5).sum())}, never in this stretch {int((back==-1).sum())}")
