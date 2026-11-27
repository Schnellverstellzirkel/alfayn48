# deathgate.py: boards where the first advising table allows one legal move, that move dies on the next spawn with p >= 0.5
# (no legal move after the spawn), and another legal move never dies on the next spawn. Counted on the full boards with at most
# 2 legal moves of the window (danger_*) and the last 40 boards of the lost games (tail_L).
import collections, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
TAB={'0':'sq8y','1':'uni8q','2':'st11k','3':'uni6x','4':'st13c','5':'st12i','none':'none'}
def pdie(a):
    c=cells(a); e=[i for i in range(16) if c[i]==0]
    if not e: return 1.0
    return sum((0.9 if v==1 else 0.1)/len(e) for i in e for v in (1,2) if not legal(a|(v<<(4*i))))
for f in ('tail_L.adv','danger_L.adv','danger_W.adv'):
    C=collections.Counter(); G=set(); rows=[]
    for l in open(f):
        p=l.split(); t=TAB[p[6]]; m=p[7]
        if t=='none' or len(m)!=1: continue
        b=int(p[0],16); d=NAMES.index(m)
        if mv(b,d)==b: continue
        pd=pdie(mv(b,d))
        if pd<0.5: continue
        safe=[j for j in legal(b) if j!=d and pdie(mv(b,j))==0]
        if safe: C[t]+=1; G.add(p[1]); rows.append((p[1],p[2],p[3],t,m,round(pd,3),''.join(NAMES[j] for j in safe),p[4]))
    print(f, dict(C), 'games', len(G))
    for r in rows[:6]: print('   ',r)
