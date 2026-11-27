# events.py: for the lowest 200 and the top 200 arrivals, the first board after 31744 where the 2048 is not in the wall slot
# (the cell after 16384 8192 4096 on their edge), the move played there, and how the other legal moves die at once
# (probability that no move is legal after the spawn).
from g import *
import classify as C
A=[l.split() for l in open('arrivals.txt')]; A.sort(key=lambda x:float(x[3]))
def spawns(a):
    c=cells(a); out=[]
    e=[i for i in range(16) if c[i]==0]
    for i in e:
        for v,p in ((1,0.9),(2,0.1)): out.append((a|(v<<(4*i)), p/len(e)))
    return out
def pdie(a): return sum(p for b,p in spawns(a) if not legal(b))
def scan(x):
    seed,gi,k0,k30,k31=int(x[0]),int(x[1]),int(x[6]),int(x[7]),int(x[8])
    B,Af,won=game(seed,gi)
    for k in range(k31,k0+1):
        L=wall(B[k]); c=cells(B[k])
        if L is None or c[L[3]]!=11:
            j=k-1; b=B[j]; m=which(b,Af[j])
            alt={NAMES[d]:round(pdie(mv(b,d)),3) for d in legal(b)}
            return dict(k=k,sum=tsum(B[k]),prev=b,move=m,alt=alt,before=k0-k)
    return None
if __name__=='__main__':
    from collections import Counter
    for name,S in (('lowest 200',A[:200]),('top 200',A[-200:])):
        ev=[(x,scan(x)) for x in S]; n=sum(e is not None for x,e in ev)
        print('==',name,':',n,'games lose the 2048 wall slot between 31744 and the arrival')
        sums=Counter(); forced=0
        for x,e in ev:
            if e is None: continue
            sums[(e['sum']//64)*64]+=1
            others=[v for d,v in e['alt'].items() if d!=e['move']]
            if all(v>=0.5 for v in others): forced+=1
        print('  by tile sum (64 bins):',sorted(sums.items()))
        print('  played move was the only one that does not die at once with 50% or more:',forced)
