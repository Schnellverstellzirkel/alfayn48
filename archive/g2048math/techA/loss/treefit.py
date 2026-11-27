# treefit.py EXACT [MAXMISS] (tech A, 2026-11-25; coordinator: "a small decision tree on board features, with exact clear-minus-keep
# as the target"). EXACT: bandexact.py output. Shape 1 lines with both moves' missing share <= MAXMISS (default 0.1). Boards are
# oriented (corner at cell 0, wall on row 0). Features: each cell's gap to the top tile (m - e, 20 for an empty cell), the 2048's
# cell, the 2048 in row 1, the stray's gap, empties, the far-end column cascading into the stray under repeated keeps. A regression
# tree (depth 3, leaves of 25 or more, least squares) on exact clear minus keep; each node prints its count, mean, the share where
# the clear is better, and what our player played there with the exact loss of its choice.
import sys, numpy as np; sys.path.insert(0, '/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import orient, cells
MAXMISS = float(sys.argv[2]) if len(sys.argv) > 2 else 0.1
def slide(v):
    t=[x for x in v if x]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(len(v)-len(o))
rows=[]; F=[]; names=[f"gap c{i:x}" for i in range(16)]+["2048 cell","2048 in row 1","stray gap","empties","stray cascades"]
for l in open(sys.argv[1]):
    x=l.split()
    if x[0]!='1': continue
    vc,vk,mc,mk=map(float,x[10:14])
    if mc>MAXMISS or mk>MAXMISS or vc!=vc or vk!=vk: continue
    b,=orient(int(x[5],16)); c=cells(b); m=max(c)
    k=cells(orient(int(x[5],16),int(x[7],16))[1]); col=[k[3],k[7],k[11],k[15]]; w=col
    for _ in range(3): w=slide(w)
    p3=[i for i in range(16) if c[i]==m-3]
    f=[(m-c[i]) if c[i] else 20 for i in range(16)]+[p3[0] if p3 else -1, int(bool(p3) and 4<=p3[0]<8), m-c[3], c.count(0), int(w[0]>col[0])]
    F.append(f); rows.append((vc-vk, int(x[8]), x))
F=np.array(F,float); y=np.array([r[0] for r in rows]); pl=np.array([r[1] for r in rows])
print(f"{len(y)} shape-1 boards with both moves read (missing <= {MAXMISS}); clear better on {np.mean(y>0):.3f}, mean clear minus keep {y.mean():+.4f}")
def node(ix, pre):
    yy=y[ix]; pp=pl[ix]
    # exact loss of our choice where we played the clear or the keep
    lc=np.maximum(0,-yy[pp==0]).sum(); lk=np.maximum(0,yy[pp==1]).sum()
    print(f"{pre}{len(ix)} boards, clear minus keep {yy.mean():+.4f}, clear better {np.mean(yy>0):.2f} | we played clear {np.sum(pp==0)} keep {np.sum(pp==1)} third {np.sum(pp==2)}; exact loss of our clears {lc:.3f}, of our keeps {lk:.3f}")
def split(ix):
    best=None; yy=y[ix]; base=((yy-yy.mean())**2).sum()
    for j in range(F.shape[1]):
        for t in np.unique(F[ix,j])[:-1]:
            a=ix[F[ix,j]<=t]; b=ix[F[ix,j]>t]
            if len(a)<25 or len(b)<25: continue
            s=((y[a]-y[a].mean())**2).sum()+((y[b]-y[b].mean())**2).sum()
            if best is None or s<best[0]: best=(s,j,t,a,b)
    return best if best and best[0]<base*0.98 else None
def grow(ix, d, pre):
    node(ix, pre)
    if d==0: return
    s=split(ix)
    if s is None: return
    _,j,t,a,b=s
    print(f"{pre}  if {names[j]} <= {t:g}:"); grow(a,d-1,pre+"    ")
    print(f"{pre}  else ({names[j]} > {t:g}):"); grow(b,d-1,pre+"    ")
grow(np.arange(len(y)),3,"")
