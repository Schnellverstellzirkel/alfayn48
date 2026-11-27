# lost7.py: the 7 games the slotkeep arm lost (seed 1, games 0-999): the arm's path (srclog) against the base path (trace) from the first fire.
import collections
from g import *
LOST=[89,97,156,710,853,937,975]
src=collections.defaultdict(list)
for l in open('sk_on/s1_0.src'):
    p=l.split(); g=int(p[0])
    if g in LOST: src[g].append((int(p[1]),int(p[2],16),int(p[3],16),int(p[4])))
def line(b):
    L=wall(b); return 'line' if L is not None and cells(b)[L[3]]==11 else 'BROKEN'
def mx(b): return max(cells(b))
for g in LOST:
    B,Af,won=game(1,g)
    S=src[g]; fires=[x for x in S if x[3]==11]; m0=fires[0][0]
    assert B[m0]==fires[0][1], 'trace mismatch'
    db=which(B[m0],Af[m0])
    print(f'=== game {g}: first fire at move {m0}, sum {tsum(B[m0])}, {len(fires)} fires, base {db} (won {won}), arm {which(fires[0][1],fires[0][2])}')
    print('  board  '+grid(B[m0]).replace('\n',' / '))
    print('  base after '+grid(Af[m0]).replace('\n',' / '))
    print('  arm after  '+grid(fires[0][2]).replace('\n',' / '))
    # base: when the line came back, when the 32768 was made
    k15=next((k for k in range(m0,len(B)) if mx(B[k])>=15),None)
    rb=next((k for k in range(m0+1,len(B)) if line(B[k])=='line'),None)
    print(f'  base: line back at move {rb} (+{rb-m0 if rb else None}), 32768 at move {k15} (+{k15-m0 if k15 else None}), game ends at {len(B)-1}')
    # arm: the line kept until?, death
    last=S[-1]; br=next((x[0] for x in S if x[0]>m0 and line(x[1])=='BROKEN'),None)
    print(f'  arm: {len(S)} live moves, line first broken at move {br} (+{br-m0 if br else None}), last move {last[0]} (+{last[0]-m0}), sum {tsum(last[2])}')
    print('  arm fires: '+', '.join(f'{x[0]}' for x in fires))
    print('  arm last board '+grid(last[2]).replace('\n',' / '))
