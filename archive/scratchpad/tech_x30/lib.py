# techniques agent A 2026-11-23: what won and died games do in the first moves after the 30720 crossing.
import numpy as np, glob, collections, pickle, sys
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def syms():
    idx=np.arange(16).reshape(4,4); out=[]
    for k in range(4):
        r=np.rot90(idx,k); out.append(r.flatten()); out.append(r.T.flatten())
    return out
SY=syms()
def row_left(r):
    t=[x for x in r if x]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o))
def mv(b,d):  # b list of 16 exponents, d in 'LRUD'
    g=[b[r*4:r*4+4] for r in range(4)]
    if d=='L': g=[row_left(r) for r in g]
    elif d=='R': g=[row_left(r[::-1])[::-1] for r in g]
    else:
        cols=[[g[r][c] for r in range(4)] for c in range(4)]
        cols=[row_left(c) if d=='U' else row_left(c[::-1])[::-1] for c in cols]
        g=[[cols[c][r] for c in range(4)] for r in range(4)]
    return [x for r in g for x in r]
