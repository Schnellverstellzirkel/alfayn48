# made.py: the moment a chain tile is made in the last stage: where it stands, for the network and for the exact table
# player, and the exact value of the real game by where it stands (network boards, uni8a_vals.txt).
import numpy as np, collections
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def turn(c,s):
    o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=(q,r) if s&4 else (r,q)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            o[4*r2+c2]=c[4*r+q]
    return o
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
def frame(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==13: return t
    for s in range(8):
        t=turn(c,s)
        if t[0]==14: return t
    return c
V={}
for l in open('uni8a_vals.txt'):
    p=l.split(); V[int(p[0],16)]=float(p[1])
for G in (9,8):
    print(f"=== the moment the {1<<G} is made")
    for name,f in (('network','trace31744.bin'),('exact table player','/mnt/steamlibrary/g2048math/blk/trace_u8q.bin')):
        b=np.fromfile(f,dtype=np.uint64); z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1]); arr=collections.Counter(); val=collections.defaultdict(list); n=0
        for s,e in zip(st,z):
            for i in range(s+1,e):
                c=cells(b[i]); p=cells(b[i-1])
                if c.count(G)==1 and p.count(G)==0 and all(c.count(v)==1 for v in range(G+1,15)):
                    t=frame(c); key=tuple(v if v>=G else 0 for v in t); arr[key]+=1; n+=1
                    k=int(b[i])
                    if k in V: val[key].append(V[k])
                    break
        print(f"  {name}: {n} games")
        for k,v in arr.most_common(5):
            vv=val.get(k,[]); print(f"     {100*v/n:5.1f}%  {fmt(list(k))}"+(f"   exact value {np.mean(vv):.3f} ({len(vv)} boards)" if name=='network' and vv else ''))
