# srcana.py: who chose each move from 31744 to the 32512 arrival in the lowest 200 and top 200 games (srclog of the replay
# src/s{seed}_{first}.src: game move board after code table). Codes: 0 search, 1 masked table with one allowed move,
# 2 table changed the search's move, 3 table kept it, 4 relabelled table, 5 frame, 6 envelope, 7 other, 8 shield, 9 ulz, 10 tiebreak.
# Tables: 0 sq8y 1 uni8q 2 st11k 3 uni6x 4 st13c 5 st12i (runs/player.conf order).
import sys, glob
from collections import Counter, defaultdict
from g import *
TAB=['sq8y','uni8q','st11k','uni6x','st13c','st12i']
def load(seeds=(1,2,3)):
    S=defaultdict(dict)
    for f in glob.glob('/mnt/steamlibrary/g2048math/techA/arr32k/src/s*_*.src'):
        seed=int(f.split('/')[-1][1:].split('_')[0])
        for l in open(f):
            g,m,b,a,c,t=l.split(); S[(seed,int(g))][int(b,16)]=(int(a,16),int(c),int(t))
    return S
def who(c,t):
    if c in (1,2,3): return f"{TAB[t] if t<len(TAB) else t}:{c}"
    return {0:'search',4:'rel st11j',5:'frame',6:'envelope',7:'other',8:'shield',9:'ulz',10:'tiebreak'}.get(c,str(c))
if __name__=='__main__':
    S=load(); A=[l.split() for l in open('/mnt/steamlibrary/g2048math/techA/arr32k/arrivals.txt')]; A.sort(key=lambda x:float(x[3]))
    for name,sel in (('lowest 200',A[:200]),('top 200',A[-200:])):
        C=Counter(); nmiss=0; ngames=0; games_off=Counter()
        for x in sel:
            seed,gi,k0,k30,k31=int(x[0]),int(x[1]),int(x[6]),int(x[7]),int(x[8])
            if (seed,gi) not in S: continue
            ngames+=1; B,Af,won=game(seed,gi); src=S[(seed,gi)]; off=set()
            for k in range(k31,k0):
                r=src.get(B[k])
                if r is None: nmiss+=1; continue
                if r[0]!=Af[k]: C['MISMATCH']+=1
                w=who(r[1],r[2]); C[w]+=1
                if not w.startswith('uni8q'): off.add(w)
            for w in off: games_off[w]+=1
        tot=sum(C.values())
        print(f"== {name}: {ngames} games replayed, {tot} moves from 31744 to the arrival, {nmiss} boards not in the srclog")
        for w,n in C.most_common(): print(f"   {w:12s} {n:7d} ({n/tot:.4f})")
        print('   games with at least one move not chosen by uni8q, by layer:',dict(games_off.most_common()))
