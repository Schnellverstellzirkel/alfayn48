# f11dev.py (tech A 2026-11-26): what kind of decision carries the free11 deviation mass in data's it4_devmap (reach x smaller gap,
# Q_L under both leaves, not a certificate). The heaviest free11 states covering 80% of the free11 mass: does the better move or the
# live move merge a pair of 64 or more (a cascade merge), and does either expose the feeder (snake.py's rule)? By tile sum band.
import numpy as np, sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11'); sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from f11cert import mv, dirs, cells, tsum
from snake import exposes
F='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11pi'
z=np.load(f'{F}/it4_devmap.npz'); s=z['walls']==3
b=z['board'][s]; al=z['alt'][s]; lv=z['live'][s]; w=z['reach'][s].astype(float); g=np.minimum(z['gapE'][s],z['gapA'][s]).astype(float); ts=z['tsum'][s]
sc=w*g; tot=sc.sum(); o=np.argsort(-sc); n=int(np.searchsorted(np.cumsum(sc[o]),0.8*tot))+1
print(f'free11 deviation states {s.sum()}, {100*tot:.3f} points; the heaviest {n} carry 80%')
def big(bb,d):
    a=mv(bb,d); cb=collections.Counter(v for v in cells(bb) if v>=6); ca=collections.Counter(v for v in cells(a) if v>=6)
    return sum(cb.values())>sum(ca.values())
T=collections.defaultdict(float); C=collections.Counter(); ex=collections.defaultdict(list)
for j in o[:n]:
    bb=int(b[j]); L=dirs(bb,int(lv[j])); A=dirs(bb,int(al[j]))
    if not L or not A: continue
    lb=big(bb,L[0]); ab=big(bb,A[0]); le=exposes(bb,mv(bb,L[0])); ae=exposes(bb,mv(bb,A[0]))
    band='under 30464' if ts[j]<30464 else '30464-30719' if ts[j]<30720 else '30720+'
    cl=('better merges 64+, live not' if ab and not lb else 'live merges 64+, better not' if lb and not ab else 'both merge 64+' if lb else 'neither merges 64+')
    ek=f'live exposes {bool(le)}, better exposes {bool(ae)}'
    T[(band,cl)]+=sc[j]; C[(band,cl)]+=1; T[('expose',ek)]+=sc[j]; C[('expose',ek)]+=1
    if len(ex[cl])<3: ex[cl].append(f'{bb:016x} sum {ts[j]} live {L} better {A} gap {g[j]:.4f} reach {w[j]:.2e}')
for k in sorted(T): print(f'  {k[0]:12s} {k[1]:40s} states {C[k]:6d}  {100*T[k]:.3f} points ({T[k]/tot:.3f})')
for k,v in ex.items(): print(' ',k); [print('     ',e) for e in v]
