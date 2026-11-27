# dangerana.py: on the full boards with at most 2 legal moves of the window, the rate of depth-6 shortfalls (played move more than
# 0.02 under the best depth-6 survival) by chooser, in lost and won games. Also the won games' matched turns (lowest best S6).
import collections, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
TAB={'0':'sq8y','1':'uni8q','2':'st11k','3':'uni6x','4':'st13c','5':'st12i','none':'none'}
for tag in 'LW':
    A={}
    for l in open(f'danger_{tag}.adv'):
        p=l.split(); A[(p[1],int(p[2]))]=(TAB[p[6]],p[7])
    N=collections.Counter(); E=collections.Counter(); G=collections.Counter(); lo={}
    for l in open(f'danger_{tag}.s6'):
        p=l.split(); g=p[1]; k=int(p[2]); pl=p[4]; q=[float(x) for x in p[6:10]]; best=float(p[11])
        t,m=A[(g,k)]; c='no table' if t=='none' else (t+(' outside' if pl not in m else (' one move' if len(m)==1 else ' several')))
        N[c]+=1
        if q[NAMES.index(pl)]<best-0.02: E[c]+=1; G[g]+=1
        if g not in lo or best<lo[g][0]: lo[g]=(best,k)
    print('==',tag,'games',len(lo),'| shortfalls per game: mean %.2f'%(sum(G.values())/len(lo)))
    for c in sorted(N,key=lambda x:-N[x]): print(f'   {c:22s} {N[c]:6d} boards, shortfalls {E[c]:5d} ({E[c]/N[c]*100:.2f}%)')
    if tag=='W': open('wturn.txt','w').write(''.join(f'{g} {k} {b:.4f}\n' for g,(b,k) in lo.items()))
