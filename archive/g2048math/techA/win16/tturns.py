# tturns.py: the turn moves chosen by a table and short at depth 6 (pattern.py class T-<table>), one by one:
# played move, its depth-6 survival, the best move and its survival, next-spawn death of both, and whether deathgate fires.
import collections, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
exec(open('deathgate.py').read().split("for f in")[0])
S={}; A={}
for l in open('tail_L.s6'):
    p=l.split(); S[(p[1],int(p[2]))]=(int(p[0],16),p[4],[float(x) for x in p[6:10]],float(p[11]),int(p[3]))
for l in open('tail_L.adv'):
    p=l.split(); A[(p[1],int(p[2]))]=(TAB[p[6]],p[7])
K=collections.Counter()
for l in open('turns_L.txt'):
    p=l.split(); g,kt=p[0],int(p[1]); b,pl,q,best,s=S[(g,kt)]; t,m=A[(g,kt)]
    d=NAMES.index(pl)
    if t=='none' or q[d]>=best-0.02: continue
    bm=max(legal(b),key=lambda j:q[j]); pd,pb=pdie(mv(b,d)),pdie(mv(b,bm))
    kind='dies next' if pd>=0.5 and pb==0 else ('soft' if pd<0.5 else 'both risky')
    K[(t,kind)]+=1
    print(f'{g:7s} {kt:3d} {s} {t:6s} mask {m:4s} played {pl} S6 {q[d]:.3f} die {pd:.2f} | best {NAMES[bm]} S6 {q[bm]:.3f} die {pb:.2f} | {kind} | {grid(b).replace(chr(10)," / ")}')
for k,v in sorted(K.items()): print(k,v)
