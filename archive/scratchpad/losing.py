# losing.py: for each game that dies at the boundary of the 8192 squeeze, the costliest move of its last 80 moves (exact)
import numpy as np, collections
exec(open('sqmiss.py').read().split("V={}")[0])
V={}
for l in open('sq13_vals.txt'):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
T=np.fromfile('/mnt/steamlibrary/g2048math/pools/trace_f94_3ply_16384.bin',dtype=np.uint64); zt=np.where(T==0)[0]; stt=np.concatenate([[0],zt[:-1]+1])
def fr2(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==12: return s
    return None
out=[]
for s,e in zip(stt,zt):
    c=cells(T[e-1]); S=sum(1<<v for v in c if v)
    if c.count(14)!=1 or c.count(13)>0 or S<24576 or S>25600: continue
    best=None; path=[]
    for i in range(max(s,e-81),e-1):
        k=int(T[i])
        if k not in V: path.append(None); continue
        v,m,sy=V[k]; c0=cells(k); ct=turn(c0,sy); nx=turn(cells(T[i+1]),sy); played=None
        for d in range(4):
            a=move(ct,d)
            if a==ct: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        path.append(v)
        if played is None: continue
        r=v-m[played]
        if best is None or r>best[0]: best=(r,i,k,int(np.argmax(m)),played,m,sy,v)
    out.append((e-1,best,path))
print(len(out),'games die at the boundary or after')
big=0
for last,best,path in out:
    known=[x for x in path if x is not None]
    if best is None: print('   no board of the last 80 moves is in the table'); continue
    r,i,k,bd,pl,m,sy,v=best; c0=cells(k); fr=fr2(c0); ct=turn(c0,sy); inv=[q for q in range(8) if turn(ct,q)==c0][0]
    f=(lambda x: turn(x,fr)) if fr is not None else (lambda x:x)
    big+= r>=0.2
    print(f"   costliest move {last-i} moves before the death, loss {r:.3f} (board worth {v:.3f}); value 80, 40, 20, 10 moves before the death: {[round(path[j],2) if j<len(path) and path[j] is not None else None for j in (0,40,60,70)]}")
    print('        board ',fmt(f(c0))); print('        best  ',fmt(f(turn(move(ct,bd),inv)))); print('        played',fmt(f(turn(move(ct,pl),inv))))
print(big,'of these games have one move that costs 0.2 or more')
