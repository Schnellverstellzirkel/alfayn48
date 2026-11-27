import collections, numpy as np
rows=[l.split() for l in open("/mnt/steamlibrary/g2048math/techA/arrive/pairs.txt")]
def cells(s): return [int(s[15-i],16) for i in range(16)]
def adj(i): r,c=divmod(i,4); return [4*rr+cc for rr,cc in ((r-1,c),(r+1,c),(r,c-1),(r,c+1)) if 0<=rr<4 and 0<=cc<4]
def feats(s):
    b=cells(s); sm=[i for i in range(16) if 0<b[i]<11]
    eq=sum(1 for i in sm for j in adj(i) if j>i and b[j]==b[i])
    iso=sum(1 for i in sm if not any(b[j] and abs(b[j]-b[i])<=1 for j in adj(i)))
    bpos=b.index(11); nearB=sum(1 for j in adj(bpos) if b[j]==0 or b[j]>=8)
    emp=sum(1 for x in b if x==0); return eq,iso,emp,max(b[i] for i in sm) if sm else 0,nearB
R=np.array([[int(r[3]),int(r[4]),int(r[7])] for r in rows]); n=len(rows)
print(f"{n} pairs: record wins {R[:,0].mean():.3f} (replay {R[:,1].mean():.3f}), ours {R[:,2].mean():.3f}; paired diff record-ours {(R[:,0]-R[:,2]).mean():+.3f} +- {(R[:,0]-R[:,2]).std()/np.sqrt(n):.3f}")
fr=np.array([feats(r[5]) for r in rows]); fo=np.array([feats(r[8]) for r in rows])
for k,name in enumerate(["equal small pairs","isolated small tiles","empty cells","largest small tile exp","cells by the 2048 that are empty or hold 256+"]):
    print(f"  {name}: record {fr[:,k].mean():.2f}, ours {fo[:,k].mean():.2f}, paired diff {(fr[:,k]-fo[:,k]).mean():+.2f} +- {(fr[:,k]-fo[:,k]).std()/np.sqrt(n):.2f}")
g=collections.defaultdict(list)
for r in rows: g[r[2][:2]+"/"+r[2][5:7]].append((int(r[3]),int(r[7])))
for k,v in sorted(g.items(),key=lambda x:-len(x[1])): v=np.array(v); print(f"  record shape {k}: {len(v)} pairs, record {v[:,0].mean():.3f}, ours {v[:,1].mean():.3f}")
# does any feature predict the win inside each side?
for side,f,col in (("record",fr,0),("ours",fo,2)):
    for k,name in ((0,"equal pairs"),(1,"isolated")):
        hi=f[:,k]>np.median(f[:,k]); print(f"  {side}: win with {name} above median {R[hi,col].mean():.3f} ({hi.sum()}), at or below {R[~hi,col].mean():.3f} ({(~hi).sum()})")
