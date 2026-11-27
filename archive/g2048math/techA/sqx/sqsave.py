# sqsave.py (tech A 2026-11-27): the games the sqX arm wins and the sq8y control loses, among the games where the arm steps onto a new
# arrangement: both lines from the first divergence, board by board (16384 turned to the top-left corner), with the spawn that came.
import numpy as np, sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/sqx'); sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
from sqexit import games, orient, turn, name, tsum, grid, cl, term, cells, L, g0, g1, w0, w1, D, R
want=[r for r in R if r['w1'] and not r['w0']]
print(len(want),'games won by the arm and lost by the control')
N=int(sys.argv[1]) if len(sys.argv)>1 else 6
def line(g,k0,p,maxn=40):
    out=[]
    for j in range(k0,min(len(g),k0+2*maxn),2):
        b=int(g[j]); a=int(g[j+1]) if j+1<len(g) else None; tb=turn(b,p)
        m=name(tb,turn(a,p)) if a is not None else '-'
        tag=['','*new*','*OUT*'][cl(a)] if a is not None and not term(a) else ''
        out.append(f'      {tsum(b)} {grid(tb)}  {m} {tag}')
        if a is not None and term(a): out.append('      terminal'); break
    return out
for r in want[:N]:
    i=r['i']; k=int(D[i][1])*2; p=orient(int(g0[i][k]))
    print(f'== game {i}: first divergence at move {k//2} (sum {D[i][2]}), the arm steps at move {r["k"]//2} (sum {r["sum"]}), tiles moved {r["moved"]}')
    print('   control (sq8y), lost:'); print('\n'.join(line(g0[i],k,p)))
    print('   arm (sqX), won:'); print('\n'.join(line(g1[i],k,p,maxn=(r["k"]-k)//2+4)))
