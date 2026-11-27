import numpy as np, collections
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ubgeo.py').read().split("S='")[0])
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
zb=np.loadtxt(S+'/ub_big_B.out',ndmin=2)[:,0]; za=np.loadtxt(S+'/ub_big_A.out',ndmin=2)[:,0]; rows=[]
for x,a,b in zip((l.split() for l in open(S+'/ub_big.txt')),za,zb):
    cs=cells(int(x[3],16)); nd=int(x[6]); aft=move(cs,nd)[0]
    if norm(aft) is not None: continue
    s0=norm(cs)
    for s,sa in zip(syms(cs),syms(aft)):
        if s==s0: break
    col=[sa[4*r] for r in range(4)]; k=col.index(14) if 14 in col else -1
    m=sum(1 for r in range(k) if col[r]==0) if k>0 else -1; e=sa.count(0)
    rows.append((m,e,b,a,k))
r=np.array(rows); print(len(r),'boards off corner; 16384 in the corner column:',(r[:,4]>0).sum())
ok=r[:,4]>0; m,e,w=r[ok,0],r[ok,1],r[ok,2]
print('m counts',collections.Counter(m.astype(int).tolist()),'e counts',collections.Counter(e.astype(int).tolist()))
p=1-m/np.maximum(e,1)
for lo,hi in [(0,0.34),(0.34,0.51),(0.51,0.67),(0.67,0.99),(0.99,1.01)]:
    s=(p>=lo)&(p<hi)
    if s.any(): print(f'1-m/e in [{lo},{hi}): {s.sum():3d} boards, win {100*w[s].mean():5.1f}%, mean 1-m/e {100*p[s].mean():5.1f}%, table move won {100*r[ok][s,3].mean():5.1f}%')
c=np.corrcoef(p,w)[0,1]; b=np.polyfit(p,w,1); print(f'win against 1-m/e: corr {c:.3f}, fit win = {b[1]:.3f} + {b[0]:.3f} (1-m/e); overall win {100*w.mean():.1f}% against mean 1-m/e {100*p.mean():.1f}%')
