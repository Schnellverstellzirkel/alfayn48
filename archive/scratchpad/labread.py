# labread.py TRACE VALS: how exact play grows the chain in a formation: where each chain tile is made and where it stands
# when the next one is made; the most common skeletons; the exact value of the clean starts
import numpy as np, sys, collections
b=np.fromfile(sys.argv[1],dtype=np.uint64)
z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1]); ends=z
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
vals=[(int(l.split()[0],16),float(l.split()[1])) for l in open(sys.argv[2])]
w=[0.9 if max(v for v in cells(k) if v<10)==1 else 0.1 for k,_ in vals]
print(f"exact value from the clean starts (one spawned tile, 2 weighted 0.9 and 4 weighted 0.1): {sum(x*v for x,(_,v) in zip(w,vals))/sum(w):.4f}; best start cell {max(v for _,v in vals):.4f}, worst {min(v for _,v in vals):.4f}")
made=collections.defaultdict(collections.Counter); skel=collections.defaultdict(collections.Counter); won=0; n=0; moved=collections.Counter(); topmoved=0
for s,e in zip(starts,ends):
    cs=[cells(b[i]) for i in range(int(s),int(e))]; n+=1; won+=cs[-1].count(14)>=2 or max(cs[-1])>=15 or any(cs[-1].count(v)==2 for v in (10,11,12,13))
    top0={v:cs[0].index(v) for v in range(10,15)}
    for t in range(1,len(cs)):
        c=cs[t]; p=cs[t-1]
        for v in (9,8,7,6):
            if c.count(v)==1 and p.count(v)==0 and all(c.count(u)==1 for u in range(v+1,15)):
                i=c.index(v); made[v][(i//4,i%4)]+=1
                sk=[x if x>=v else 0 for x in c]; skel[v][tuple(sk)]+=1
        if any(c.count(v)==1 and c.index(v)!=top0[v] for v in range(10,15)): topmoved+=1; break
print(f"{n} games played with the table from the clean starts (the network chooses among the table's moves): {100*won/n:.1f}% reach the final cascade; in {100*topmoved/n:.1f}% a top tile leaves its cell (then the table is silent)")
for v in (9,8,7,6):
    tot=sum(made[v].values())
    if tot: print(f"  the first {1<<v} is made on cell (row, column): "+", ".join(f"{k} {100*c/tot:.0f}%" for k,c in made[v].most_common(5)))
for v in (8,7,6):
    tot=sum(skel[v].values())
    for sk,c in skel[v].most_common(3): print(f"  when the {1<<v} is made, {100*c/tot:.0f}% of the games stand as:  {fmt(list(sk))}")
