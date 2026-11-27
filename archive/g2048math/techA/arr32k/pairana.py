# pairana.py OUT [TOL] (coordinator 01:27, after Lean's carry): on every full or near-full board (0 or 1 empty cell) of the line
# solves (endsolve 'lines' output, exact move values over the last moves before the 32512 arrival), did another legal move keep
# more merging pairs open (adjacent equal tiles on the afterstate; also the fewest pairs over the next spawn) at the same exact
# value or better (q >= q_played - TOL)? One line per case; a count per game.
import sys
from collections import defaultdict
from g import *
def pairs(b):
    c=cells(b); n=0
    for r in range(4):
        for k in range(4):
            v=c[4*r+k]
            if not v: continue
            if k<3 and c[4*r+k+1]==v: n+=1
            if r<3 and c[4*r+k+4]==v: n+=1
    return n
def spawn_min_pairs(a):
    c=cells(a); e=[i for i in range(16) if c[i]==0]
    return min(pairs(a|(v<<(4*i))) for i in e for v in (1,2)) if e else pairs(a)
f=sys.argv[1]; TOL=float(sys.argv[2]) if len(sys.argv)>2 else 1e-4
R=defaultdict(dict)
for l in open(f):
    p=l.split()
    if len(p)==8: R[p[0]][int(p[1])]=(int(p[2],16),int(p[3]),[float(x) for x in p[4:8]])
A={f"{l.split()[0]}_{l.split()[1]}":l.split() for l in open('/mnt/steamlibrary/g2048math/techA/arr32k/arrivals.txt')}
tot_boards=0; tot_cases=0; games_with=0
for gid in sorted(R,key=lambda g:float(A[g][3])):
    x=A[gid]; seed,gi=map(int,gid.split('_')); k0=int(x[6]); B,Af,won=game(seed,gi); rows=R[gid]; n=max(rows)+1; cases=[]
    for i in sorted(rows):
        b,s,q=rows[i]; k=k0-n+i; assert B[k]==b
        if cells(b).count(0)>1: continue
        tot_boards+=1; d=NAMES.index(which(b,Af[k])); ap=mv(b,d); pp=pairs(ap); sp=spawn_min_pairs(ap)
        for j in range(4):
            if j==d or q[j]!=q[j]: continue
            aj=mv(b,j); pj=pairs(aj); sj=spawn_min_pairs(aj)
            if pj>pp and q[j]>=q[d]-TOL: cases.append((i-n,s,NAMES[d],round(q[d],4),pp,sp,NAMES[j],round(q[j],4),pj,sj,b))
    tot_cases+=len(cases); games_with+=bool(cases)
    print(f"{gid} arrival {float(x[3]):.4f} {'won' if x[2]=='1' else 'lost'}: {len(cases)} cases")
    for c in cases: print(f"    {c[0]} at {c[1]}: played {c[2]} q {c[3]} pairs {c[4]} (after spawn at least {c[5]}); {c[6]} q {c[7]} pairs {c[8]} (at least {c[9]}) | {grid(c[10])}")
print(f"TOTAL {len(R)} games, {tot_boards} full or near-full boards, {tot_cases} cases in {games_with} games (tolerance {TOL})")
