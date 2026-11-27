# howdisp.py BASETRACE NEWTRACE G K: how the new arrangements used by a table player arise from the base ones (one move)
import numpy as np, sys, itertools
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/census.py').read().split("b=load(sys.argv[1])")[0])
G=int(sys.argv[3]); K=int(sys.argv[4])
ab,_=arrs(load(sys.argv[1]),G,K); ub,cb=np.unique(ab,return_counts=True); base={int(x):int(c) for x,c in zip(ub,cb) if c>=3}
an,_=arrs(load(sys.argv[2]),G,K); un,cn=np.unique(an,return_counts=True); new={int(x):int(c) for x,c in zip(un,cn) if c>=3 and int(x) not in base}
def cells(x): return [(x>>(4*i))&15 for i in range(16)]
def pack(c): return sum(v<<(4*i) for i,v in enumerate(c))
def turn(c,s):
    o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=(q,r) if s&4 else (r,q)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            o[4*r2+c2]=c[4*r+q]
    return o
def canon(c): return min(pack(turn(c,s)) for s in range(8))
def line(l):
    t=[v for v in l if v]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(len(l)-len(o))
def move(c,d):
    o=[0]*16
    for k in range(4):
        idx=[4*k+j for j in range(4)] if d<2 else [4*j+k for j in range(4)]
        if d in (1,3): idx=idx[::-1]
        for i,v in zip(idx,line([c[i] for i in idx])): o[i]=v
    return o
found={}
for a,cnt in sorted(base.items(),key=lambda x:-x[1]):
    c=cells(a); free=[i for i in range(16) if c[i]==0]
    for code in itertools.product((0,1,2),repeat=len(free)):
        b=c[:]
        for i,v in zip(free,code): b[i]=v
        for d in range(4):
            m=move(b,d)
            if m==b or any(v>=G and m.count(v)!=1 for v in set(m)) : continue
            arr=[v if v>=G else 0 for v in m]; key=canon(arr)
            if key in new and key not in found:
                moved=sorted(v for v in range(G,15) if v in c and arr.index(v)!=c.index(v))
                found[key]=(a,moved,b,d)
print(len(new),'new arrangements used by the table player,',len(found),'of them one move away from a base arrangement')
kinds={}
for key,(a,moved,b,d) in found.items(): kinds[tuple(moved)]=kinds.get(tuple(moved),0)+new[key]
for kd,n in sorted(kinds.items(),key=lambda x:-x[1])[:14]: print('   chain tiles that move:',list(kd),'->',n,'boards')
for key,(a,moved,b,d) in sorted(found.items(),key=lambda x:-new[x[0]])[:10]:
    print(f"{new[key]:5d} boards: {fmt(pack(cells(a)))}  ->  {fmt(key)}   (tiles {moved} move)")
