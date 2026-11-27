import sys, numpy as np
tr=np.fromfile(sys.argv[1],dtype=np.uint64); g=int(sys.argv[2]); k0=int(sys.argv[3]); k1=int(sys.argv[4])
z=np.flatnonzero(tr==0); st=0 if g==0 else z[g-1]+1; w=tr[st:z[g]]
bs=w[0::2]; xs=w[1::2]; n=len(bs)
def cells(x): return [(int(x)>>(4*i))&15 for i in range(16)]
def row(r):
    t=[v for v in r if v]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o))
def mv(c,d):
    g=[c[4*r:4*r+4] for r in range(4)]
    if d=='L': g=[row(r) for r in g]
    elif d=='R': g=[row(r[::-1])[::-1] for r in g]
    else:
        cols=[[g[r][q] for r in range(4)] for q in range(4)]
        cols=[row(cl) if d=='U' else row(cl[::-1])[::-1] for cl in cols]
        g=[[cols[q][r] for q in range(4)] for r in range(4)]
    return [v for r in g for v in r]
def name(b,x):
    c=cells(b); cx=cells(x)
    for d in 'LRUD':
        if mv(c,d)==cx: return d
    return '?'
def fmt(x):
    c=cells(x); return ' / '.join(' '.join(f"{(1<<e) if e else '.':>5}" for e in c[4*r:4*r+4]) for r in range(4))
print("boards",n)
for k in range(k1,k0-1,-1):
    i=n-1-k
    if i<0: continue
    b=bs[i]; x=xs[i] if i<len(xs) else 0
    print(f"k {k:4d} {int(b):016x} {name(b,x) if x else '-'} | {fmt(b)}")
