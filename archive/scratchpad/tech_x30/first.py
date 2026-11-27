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
games=[]
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a,e in zip(st,z):
        g=d[a:e]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s[0]!=s[1] or s[0]>64: continue
        B=c[0::2]; A=c[1::2]; sB=s[0::2]
        k=np.flatnonzero(sB>=30720)
        if len(k)==0 or B[k[0]].max()>=15: continue
        i0=int(k[0]); won=bool(c.max()>=15); smax=int(s.max())
        b0=B[i0]; sym=None
        for p in SY:
            q=b0[p]
            if q[0]==b0.max() and q[1]==13: sym=p; break
        if sym is None: games.append(dict(won=won,smax=smax,sym=False)); continue
        rec=dict(won=won,smax=smax,sym=True,entry=B[i0][sym].tolist(),moves=[],spawns=[],merge=[],row0=[],nb=[])
        for j in range(i0,min(i0+40,len(A))):
            b=B[j][sym].tolist(); af=A[j][sym].tolist()
            dd=[x for x in 'LRUD' if mv(b,x)==af]; dd=dd[0] if dd else '?'
            rec['moves'].append(dd); rec['nb'].append(b)
            # largest merge: tiles in af not explainable; use count difference
            cb=collections.Counter(x for x in b if x); ca=collections.Counter(x for x in af if x)
            mm=max([v for v in ca if ca[v]>cb.get(v,0) and cb.get(v-1,0)>=2] or [0]); rec['merge'].append(mm)
            rec['row0'].append(tuple(af[:4]))
            if j+1<len(B):
                nb=B[j+1][sym].tolist(); sp=[i for i in range(16) if af[i]==0 and nb[i]!=0]
                rec['spawns'].append((sp[0],nb[sp[0]]) if sp else None)
        rec['nmoves_left']=len(A)-i0
        games.append(rec)
pickle.dump(games,open(sys.argv[1],'wb'))
print(len(games), sum(g['sym'] for g in games))
