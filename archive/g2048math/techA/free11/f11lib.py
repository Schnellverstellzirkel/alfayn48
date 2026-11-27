# f11lib.py: the move and key helpers of f11cert.py (devmap.py's rules: masked key = cells of 2048 and up set to 15, least of the 8 turns).
def cells(b): return [(int(b)>>(4*i))&15 for i in range(16)]
def pack(c): return sum(v<<(4*i) for i,v in enumerate(c))
def line(v):
    t=[x for x in v if x]; out=[]; j=0
    while j<len(t):
        if j+1<len(t) and t[j]==t[j+1]: out.append(t[j]+1); j+=2
        else: out.append(t[j]); j+=1
    return out+[0]*(4-len(out))
def mv(b,d):
    c=cells(b); n=[0]*16
    for r in range(4):
        idxs=[4*r+j for j in range(4)] if d in 'LR' else [4*j+r for j in range(4)]
        if d in 'RD': idxs=idxs[::-1]
        for p,v in zip(idxs,line([c[p] for p in idxs])): n[p]=v
    return pack(n)
def syms(c):
    g=[[c[4*r+q] for q in range(4)] for r in range(4)]; out=[]
    for _ in range(4):
        g=[list(x) for x in zip(*g[::-1])]; out.append(g); out.append([row[::-1] for row in g])
    return [pack([v for row in h for v in row]) for h in out]
def key(b): return min(syms([15 if v>=11 else v for v in cells(b)]))
def dirs(b,m):
    lg=[d for d in 'LRUD' if mv(b,d)!=b]; dk=sorted(set(key(mv(b,d)) for d in lg))
    return ''.join(d for d in lg if (m>>dk.index(key(mv(b,d))))&1)
def tsum(b): return sum(1<<v for v in cells(b) if v)
