# f11casc.py (tech A 2026-11-26, the cascade line): free11 states of data's it4 devmap (heaviest states carrying 80% of the free11
# mass) where exactly one of the two moves (live, better) merges a pair of 64 or more. forward = the better move merges, the live
# move does not; reverse = the live move merges, the better does not. Writes casc_states.txt (every such state with its features)
# and the rollout pools for the heaviest 200 forward and 50 reverse boards (K copies of each afterstate, merge arm and wait arm).
import numpy as np, sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
from f11lib import mv, dirs, cells, tsum
F='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11pi'; W='/mnt/steamlibrary/g2048math/techA/free11'
K=96
z=np.load(f'{F}/it4_devmap.npz'); s=z['walls']==3
key=z['key'][s]; b=z['board'][s]; al=z['alt'][s]; lv=z['live'][s]; w=z['reach'][s].astype(float); g=np.minimum(z['gapE'][s],z['gapA'][s]).astype(float); ts=z['tsum'][s]
sc=w*g; tot=sc.sum(); o=np.argsort(-sc); n=int(np.searchsorted(np.cumsum(sc[o]),0.8*tot))+1
def bigmerge(bb,d):
    """largest pair of 64 or more merged by move d (log2 of the pair tile), 0 if none"""
    a=mv(bb,d); cb=collections.Counter(v for v in cells(bb) if v); ca=collections.Counter(v for v in cells(a) if v)
    top=0
    for v in range(6,15):
        # a merge of two v tiles: one fewer... count drops by 2 at v and rises by 1 at v+1 (net over the cascade of one move)
        if cb[v]-ca[v]+ (ca[v+1]-cb[v+1] if v<14 else 0) >= 1 and cb[v]>ca[v]: top=v
    return top
rows=[]
for j in o[:n]:
    bb=int(b[j]); L=dirs(bb,int(lv[j])); A=dirs(bb,int(al[j]))
    if not L or not A: continue
    ml=bigmerge(bb,L[0]); ma=bigmerge(bb,A[0])
    if (ma>0)==(ml>0): continue
    cls='forward' if ma else 'reverse'; mg=A[0] if ma else L[0]; wt=L[0] if ma else A[0]
    rows.append((cls,bb,int(key[j]),int(ts[j]),mg,wt,max(ma,ml),float(w[j]),float(g[j]),float(sc[j])))
C=collections.Counter(r[0] for r in rows); M=collections.defaultdict(float)
for r in rows: M[r[0]]+=r[9]
print(f'free11 deviation states {s.sum()}, heaviest {n} carry 80%; forward {C["forward"]} ({100*M["forward"]:.3f} points), reverse {C["reverse"]} ({100*M["reverse"]:.3f} points)')
with open(f'{W}/casc_states.txt','w') as f:
    for r in rows: f.write(f'{r[0]} {r[1]:016x} {r[2]:016x} {r[3]} {r[4]} {r[5]} {1<<r[6]} {r[7]:.4e} {r[8]:.5f} {r[9]:.4e}\n')
fw=[r for r in rows if r[0]=='forward'][:200]; rv=[r for r in rows if r[0]=='reverse'][:50]; sel=fw+rv
with open(f'{W}/casc_boards.txt','w') as f:
    for r in sel: f.write(f'{r[0]} {r[1]:016x} {r[3]} merge {r[4]} wait {r[5]} pair {1<<r[6]} reach {r[7]:.3e} gap {r[8]:.4f}\n')
pm=np.repeat(np.array([mv(r[1],r[4]) for r in sel],dtype='<u8'),K); pw=np.repeat(np.array([mv(r[1],r[5]) for r in sel],dtype='<u8'),K)
pm.tofile(f'{W}/casc/pool_merge.bin'); pw.tofile(f'{W}/casc/pool_wait.bin')
print(f'rollout boards: {len(fw)} forward, {len(rv)} reverse; pools of {len(pm)} afterstates each (K {K}); sums {min(r[3] for r in sel)} to {max(r[3] for r in sel)}')
