# freedom.py L0VALS L1VALS N: boards where the larger arrangement list changes the best move and gains value
import sys, random
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
def load(f):
    d={}
    for l in open(f):
        p=l.split(); d[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
    return d
def cells(x): return [(x>>(4*i))&15 for i in range(16)]
def turn(c,s):
    o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=(q,r) if s&4 else (r,q)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            o[4*r2+c2]=c[4*r+q]
    return o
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
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
A=load(sys.argv[1]); B=load(sys.argv[2]); N=int(sys.argv[3]); G=int(sys.argv[4])
both=[k for k in B if k in A]
gain=sorted(((B[k][0]-A[k][0],k) for k in both),reverse=True)
import numpy as np
g=np.array([x[0] for x in gain])
print(len(both),'boards in both tables; mean gain %.4f; boards gaining more than 0.02: %d (%.1f%%), they carry %.0f%% of the gain'%(g.mean(),(g>0.02).sum(),100*(g>0.02).mean(),100*g[g>0.02].sum()/g.sum()))
NAME='LRUD'; random.seed(1); shown=0; kinds={}
big=[x for x in gain if x[0]>0.02]
for gn,k in big:
    v1,m1,s1=B[k]; c=turn(cells(k),s1); d=max(range(4),key=lambda i:m1[i]); a=move(c,d)
    # does the best move of the larger table move a chain tile?
    moved=[v for v in range(G,15) if v in c and a.index(v)!=c.index(v)] if all(a.count(v)==1 for v in range(G,15) if v in c) else ['merge']
    kinds[tuple(moved)]=kinds.get(tuple(moved),0)+1
for kd,n in sorted(kinds.items(),key=lambda x:-x[1])[:12]: print('  best move of the larger table moves chain tiles',list(kd),':',n,'boards')
for gn,k in random.sample(big,min(N,len(big))):
    v0,m0,s0=A[k]; v1,m1,s1=B[k]; c=turn(cells(k),s1); d=max(range(4),key=lambda i:m1[i])
    print(f"gain {gn:.3f}: small list {v0:.3f}, larger list {v1:.3f}, best move {NAME[d]} values {[round(x,3) for x in m1]}"); print('   ',fmt(c)); print('  ->',fmt(move(c,d)))
