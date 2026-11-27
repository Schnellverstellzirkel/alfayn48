# carryall.py: deaths of the network (f94 alone, 3-ply) at each squeeze, read with the counter view
import numpy as np, collections
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def pop(n): return bin(n).count('1')
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
P='/mnt/steamlibrary/g2048math/pools/'
def run(trace,walls,target,name):
    b=np.fromfile(trace,dtype=np.uint64); z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1]); ws=sum(1<<v for v in walls); Sb=ws+(1<<target)
    rows=[]; ngames=0
    for s,e in zip(st,z):
        c=cells(b[e-1]); S=sum(1<<v for v in c if v)
        reach=any(True for _ in [0])
        if not all(c.count(v)==1 for v in walls) or c.count(target)>0 or any(v>target and v not in walls for v in c): continue
        if S<Sb-1024: continue
        tiles=16-c.count(0); need=len(walls)+pop((S-ws)//2); dbl=sorted([v for v in set(c) if v and v<target and c.count(v)>=2],reverse=True)
        cj=cells(b[max(s,e-6)]); Sj=sum(1<<v for v in cj if v); before=(16-cj.count(0))-(len(walls)+pop((Sj-ws)//2))
        rows.append((S,tiles-need,dbl[0] if dbl else 0,before,c))
    n=len(z); over=[r for r in rows if r[0]>=Sb]
    print(f"{name} (boundary at tile sum {Sb}): {len(rows)} deaths in {n} games ({100*len(rows)/n:.2f}%), {len(over)} of them at the boundary or after")
    if over:
        print(f"   those: surplus at the death median {int(np.median([r[1] for r in over]))}, five moves earlier median {int(np.median([r[3] for r in over]))}; largest doubled tile: "+', '.join(f"{1<<k}: {v}" for k,v in sorted(collections.Counter(r[2] for r in over).items())))
        for r in over[:2]: print('      sum %d  %s'%(r[0],fmt(r[4])))
    under=[r for r in rows if r[0]<Sb]
    if under: print(f"   before the boundary: surplus at the death median {int(np.median([r[1] for r in under]))}; largest doubled tile: "+', '.join(f"{1<<k}: {v}" for k,v in sorted(collections.Counter(r[2] for r in under).items())))
run(P+'trace_f94_3ply_empty.bin',[],14,'squeeze before the 16384')
run(P+'trace_f94_3ply_16384.bin',[14],13,'squeeze before the 8192')
run(P+'trace_f94_3ply_16384.bin',[14,13],12,'squeeze before the 4096')
run(P+'trace_f94_3ply_16384.bin',[14,13,12],11,'squeeze before the 2048')
run(P+'trace_f94_3ply_16384.bin',[14,13,12,11],10,'squeeze before the 1024')
