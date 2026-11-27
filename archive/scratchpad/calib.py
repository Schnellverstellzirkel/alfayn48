"""f94 value V of an afterstate (1-ply score minus reward, from mvals) against the rollout win rate, corner kept and off corner."""
import numpy as np, re, collections
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ubgeo.py').read().split("S='")[0])
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
# mvals: "board <show>" then "  move d: 1-ply S  1-ply S1  reward R  after <show>"; boards in the order given
order=[l.strip() for l in open(S+'/mv_boards.txt')]; V={}; bi=-1
for l in open(S+'/mv_out.txt'):
    if l.startswith('board'): bi+=1; continue
    m=re.match(r'\s+move (\d): \S+ +(\S+) +1-ply +(\S+) +reward +(\d+)',l)
    if m and bi>=0: V[(order[bi],int(m.group(1)))]=float(m.group(3))-float(m.group(4))
rows=[]   # (V, win, off-corner)
for x,a,b in zip((l.split() for l in open(S+'/ub_big.txt')), np.loadtxt(S+'/ub_big_A.out',ndmin=2)[:,0], np.loadtxt(S+'/ub_big_B.out',ndmin=2)[:,0]):
    cs=cells(int(x[3],16))
    for d,w in ((int(x[5]),a),(int(x[6]),b)):
        if (x[3],d) in V: rows.append((V[x[3],d], w, norm(move(cs,d)[0]) is None, 'big'))
meta=[l.split() for l in open(S+'/offpool_meta.txt')]; z=np.loadtxt(S+'/offroll.out',ndmin=2)[:,0]
acc=collections.defaultdict(list)
for m,w in zip(meta,z): acc[(m[4],m[1],m[5])].append(w)
for (b,arm,aft),ws in acc.items():
    cs=cells(int(b,16)); d=[d for d in range(4) if '%016x'%sum(int(v)<<(4*i) for i,v in enumerate(move(cs,d)[0]))==aft]
    if d and (b,d[0]) in V: rows.extend((V[b,d[0]], w, arm=='P', 'ev') for w in ws)
v=np.array([r[0] for r in rows]); w=np.array([r[1] for r in rows]); off=np.array([r[2] for r in rows])
print(len(rows),'rollouts,',off.sum(),'off corner')
# calibration on corner-kept: bins of V
q=np.quantile(v[~off],np.linspace(0,1,9)); q[0]=-1e18; q[-1]=1e18
cal=[]; 
for lo,hi in zip(q[:-1],q[1:]):
    m=(~off)&(v>=lo)&(v<hi); mo=off&(v>=lo)&(v<hi)
    print(f'V {lo:12.0f} to {hi:12.0f} | kept {m.sum():5d} win {100*w[m].mean() if m.any() else 0:5.1f} | off {mo.sum():4d} win {100*w[mo].mean() if mo.any() else float("nan"):5.1f}')
# predicted win of off-corner rollouts from the kept-board calibration (bin means)
pred=np.array([w[(~off)&(v>=lo)&(v<hi)].mean() for lo,hi in zip(q[:-1],q[1:])]); bi=np.clip(np.searchsorted(q,v[off],side='right')-1,0,len(pred)-1)
print(f'off corner: actual {100*w[off].mean():.1f}%, predicted by f94 through the kept-board calibration {100*pred[bi].mean():.1f}%, mean V off {v[off].mean():.0f} kept {v[~off].mean():.0f}')
