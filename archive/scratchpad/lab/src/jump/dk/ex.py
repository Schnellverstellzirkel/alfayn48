import sys, collections
sys.path.insert(0, sys.argv[0].rsplit('/',1)[0])
from shape import dec, slide, CORN, am
from shape2 import mclass
DN=['left','right','up','down']
def show(c): return ' / '.join(' '.join(f"{(1<<v) if v else 0:>3}" for v in c[r*3:r*3+3]) for r in range(3))
f=sys.argv[1]; segw=int(sys.argv[2])
rows=[]; vstat=collections.defaultdict(float)
for l in open(f):
    p=l.rstrip('\n').split('\t'); sg=int(p[1])
    if sg!=segw: continue
    ma,mb,mo=float(p[3]),float(p[4]),float(p[5])
    mv=[None if p[6+6*d]=='NA' else [float(x) for x in p[6+6*d:12+6*d]] for d in range(4)]
    qs=[None if m is None else m[0] for m in mv]; qb=[None if m is None else m[2] for m in mv]
    c=dec(int(p[0],16)); a=am(qb); o=am(qs)
    if o is None: continue
    L=max(range(9),key=lambda i:c[i])
    if L in CORN:
        k=mclass(c,o); vstat['V* '+k]+=mo
        # an away move that leaves the big tile's row and column unchanged
        if k=='away':
            s2=slide(c,o); r,cc=divmod(L,3)
            rowsame=all(s2[r*3+j]==c[r*3+j] for j in range(3)); colsame=all(s2[j*3+cc]==c[j*3+cc] for j in range(3))
            vstat['V* away, corner row and column unchanged']+=mo*(rowsame and colsame)
        if a is not None:
            k2=mclass(c,a); vstat['pl '+k2]+=mb
            if k2=='away':
                s2=slide(c,a); r,cc=divmod(L,3)
                rowsame=all(s2[r*3+j]==c[r*3+j] for j in range(3)); colsame=all(s2[j*3+cc]==c[j*3+cc] for j in range(3))
                vstat['pl away, corner row and column unchanged']+=mb*(rowsame and colsame)
    if a is None or mb==0: continue
    dq=qs[o]-qs[a]
    if dq>1e-9 and L in CORN and mclass(c,a)=='away' and mclass(c,o)=='into': rows.append((mb*dq,c,a,o,qs,mb))
print({k:round(v,3) for k,v in vstat.items()})
rows.sort(key=lambda r:-r[0]); print('top share', sum(r[0] for r in rows[:10])/sum(r[0] for r in rows), 'of', 100*sum(r[0] for r in rows))
for w,c,a,o,qs,m in rows[:8]:
    print(f"{100*w:.3f} pts, mass {m:.4f}: {show(c)} | player {DN[a]} ({qs[a]:.3f}) V* {DN[o]} ({qs[o]:.3f}) | after player {show(slide(c,a))} | after V* {show(slide(c,o))}")
