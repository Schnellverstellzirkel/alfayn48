import sys, collections
import sys, collections

def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def slide(line):
    t=[x for x in line if x]; o=[]; i=0; sc=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); sc+=2**(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o)), sc
def move(cs,d):
    o=cs[:]; s=0
    for i in range(4):
        idx=[4*i+c for c in range(4)] if d==0 else [4*i+3-c for c in range(4)] if d==1 else [4*r+i for r in range(4)] if d==2 else [4*(3-r)+i for r in range(4)]
        new,sc=slide([cs[j] for j in idx]); s+=sc
        for j,v in zip(idx,new): o[j]=v
    return o,s
C={0,3,12,15}
def feat(cs):
    m=max(cs); return dict(corner=cs.index(m) in C and cs.count(m)==1, empt=cs.count(0), big=sorted(cs,reverse=True)[:6])
