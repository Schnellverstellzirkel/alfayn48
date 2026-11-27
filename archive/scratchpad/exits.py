# exits.py TRACE TABLEDIR G: where the games of a table player leave the list of arrangements, and what happens after
import numpy as np, sys
b=np.fromfile(sys.argv[1],dtype=np.uint64); G=int(sys.argv[3])
arr=set(int(x) for x in np.fromfile(sys.argv[2]+'/arr.bin',dtype=np.uint64))
nib=np.stack([(b>>np.uint64(4*i))&np.uint64(15) for i in range(16)],axis=1).astype(np.int64)
chain=np.where(nib>=G,nib,0)
idx=np.arange(16).reshape(4,4); best=None
for s in range(8):
    src=np.zeros(16,dtype=int)
    for r in range(4):
        for c in range(4):
            r2,c2=(c,r) if s&4 else (r,c)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            src[4*r2+c2]=4*r+c
    t=chain[:,src]; key=np.zeros(len(t),dtype=np.uint64)
    for i in range(16): key|=t[:,i].astype(np.uint64)<<np.uint64(4*i)
    best=key if best is None else np.minimum(best,key)
inlist=np.array([int(k) in arr for k in best])
# the final cascade (two equal tiles >= 10 with all above present) counts as inside
cnt=np.stack([(nib==v).sum(1) for v in range(16)],axis=1)
final=np.zeros(len(b),bool)
for w in range(10,15):
    ok=cnt[:,w]==2
    for u in range(w+1,15): ok&=cnt[:,u]==1
    final|=ok
z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1]); ends=z
def fmt(x):
    x=int(x); c=[(x>>(4*i))&15 for i in range(16)]
    return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
ts=(np.where(nib>0,1<<nib,0)).sum(1)
n=0; left=0; wl=0; wn=0; nn=0; where={}; sums=[]
for s,e in zip(starts,ends):
    won=(nib[e-1]==14).sum()>=2 or nib[e-1].max()>=15; n+=1
    out=np.where(~inlist[s:e]&~final[s:e])[0]
    if len(out):
        left+=1; wl+=won; i=s+out[0]; sums.append(int(ts[i])); k=int(best[i]); where[k]=where.get(k,[0,0]); where[k][0]+=1; where[k][1]+=won
    else: nn+=1; wn+=won
print(f"{n} games: {left} leave the list ({100*left/n:.1f}%) and then win {100*wl/max(left,1):.1f}%; {nn} stay inside and win {100*wn/max(nn,1):.1f}%")
print("tile sum where they leave, deciles:",np.percentile(sums,[10,30,50,70,90]).astype(int))
print("arrangements they leave to (games, won):")
for k,(c,w) in sorted(where.items(),key=lambda x:-x[1][0])[:14]: print(f"   {c:4d} games, {100*w/c:5.1f}% won  {fmt(k)}")
