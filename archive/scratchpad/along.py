# along.py GAMES VALS: exact value along each game, printed where it changes by more than 0.0008, with the board
import numpy as np, sys
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
V={}
for l in open(sys.argv[2]):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]])
b=np.fromfile(sys.argv[1],dtype=np.uint64); z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1])
for g,(s,e) in enumerate(zip(starts,z)):
    if g>=int(sys.argv[3]) if len(sys.argv)>3 else g>=3: break
    print('== game',g,':',e-s,'boards'); prev=None; miss=0
    for i in range(s,e):
        k=int(b[i])
        if k not in V: miss+=1; continue
        v,m=V[k]; c=cells(k); ts=sum(1<<x for x in c if x)
        if prev is None or abs(v-prev)>0.0008 or i==e-1: print(f"  move {i-s:4d} sum {ts} value {v:.5f}  {fmt(c)}   moves {[round(x,4) for x in m]}")
        prev=v
    print('  boards not in the table:',miss)
