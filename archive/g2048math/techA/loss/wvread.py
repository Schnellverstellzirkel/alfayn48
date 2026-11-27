# wvread.py: the pairs the wall veto lost (live won, veto lost) and gained, with each replaced lift's board and what the lift keeps
import sys, re
sys.setrecursionlimit(10000)
exec(open('/mnt/steamlibrary/g2048math/techA/loss/surv.py').read().split("for h in sys.argv[1:]:")[0].replace("import sys",""))
O='/mnt/steamlibrary/g2048math/techA/loss/wv'
A=[l.startswith('1') for l in open(f'{O}/base_51.out')]; Bv=[l.startswith('1') for l in open(f'{O}/vetod_51.out')]
ev={}
for l in open(f'{O}/vetod_51.log'):
    m=re.match(r'wallveto game (\d+) move (\d+) ([0-9a-f]+) lift ([0-9a-f]+) keep ([0-9a-f]+)',l)
    if m: ev.setdefault(int(m[1]),[]).append((int(m[2]),int(m[3],16),int(m[4],16),int(m[5],16)))
lost=[g for g in range(len(A)) if A[g] and not Bv[g]]; gain=[g for g in range(len(A)) if Bv[g] and not A[g]]
print(f"pairs: veto lost {len(lost)}, gained {len(gain)}; vetoes in lost pairs {sum(len(ev.get(g,[])) for g in lost)}, games with one veto {sum(1 for g in lost if len(ev.get(g,[]))==1)}")
def pairs(x):
    c=cells(x); H=[(i,i+1) for r in range(4) for i in range(4*r,4*r+3)]+[(i,i+4) for i in range(12)]
    return sum(1 for a,b in H if c[a] and c[a]==c[b])
def legal(x): return sum(1 for d in 'LRUD' if mv(x,d)!=x)
def emp(x): return sum(1 for e in cells(x) if e==0)
def fmt(x): c=cells(x); return ' / '.join(' '.join(f"{(1<<e) if e else '.':>4}" for e in c[4*r:4*r+4]) for r in range(4))
agg={'lost':[], 'all':[]}
for g,evs in ev.items():
    for (m,b,xl,xk) in evs:
        f=(emp(xl)-emp(xk), pairs(xl)-pairs(xk), legal(xl)-legal(xk))
        agg['all'].append(f)
        if g in lost: agg['lost'].append(f)
for k,v in agg.items():
    n=len(v); print(f"{k} vetoes {n}: lift minus keep: empty cells {sum(a for a,_,_ in v)/max(n,1):+.2f}, equal adjacent pairs {sum(b for _,b,_ in v)/max(n,1):+.2f}, legal moves {sum(c for _,_,c in v)/max(n,1):+.2f}")
shown=0
for g in lost:
    if len(ev.get(g,[]))!=1 or shown>=8: continue
    m,b,xl,xk=ev[g][0]; shown+=1
    print(f"\ngame {g} move {m} board {b:016x}\n   board {fmt(b)}\n   lift  {fmt(xl)}  empty {emp(xl)} pairs {pairs(xl)} legal {legal(xl)} S4 {S(xl,4):.3f} S6 {S(xl,6):.3f}\n   keep  {fmt(xk)}  empty {emp(xk)} pairs {pairs(xk)} legal {legal(xk)} S4 {S(xk,4):.3f} S6 {S(xk,6):.3f}")
