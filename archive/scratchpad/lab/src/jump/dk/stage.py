import sys, collections
sys.path.insert(0, sys.argv[0].rsplit('/',1)[0])
from shape import dec, slide, CORN, am
DN=['left','right','up','down']
def show(c): return ' / '.join(' '.join(f"{(1<<v) if v else 0:>3}" for v in c[r*3:r*3+3]) for r in range(3))
def keep(x):
    L=max(range(9),key=lambda i:x[i])
    if L not in CORN: return False
    v2=max(x[i] for i in range(9) if i!=L)
    if v2==0: return True
    r,c=divmod(L,3); nb=[(r+dr)*3+(c+dc) for dr,dc in ((1,0),(-1,0),(0,1),(0,-1)) if 0<=r+dr<3 and 0<=c+dc<3]
    return any(x[i]==v2 for i in nb)
name={107:'stage 128',106:'stage 64',7:'build 128',6:'build 64'}
f=sys.argv[1]
st=collections.defaultdict(lambda: collections.defaultdict(float)); ex=collections.defaultdict(list)
for l in open(f):
    p=l.rstrip('\n').split('\t'); sg=int(p[1]); ma,mb,mo=float(p[3]),float(p[4]),float(p[5])
    mv=[None if p[6+6*d]=='NA' else [float(x) for x in p[6+6*d:12+6*d]] for d in range(4)]
    qs=[None if m is None else m[0] for m in mv]; qb=[None if m is None else m[2] for m in mv]
    c=dec(int(p[0],16)); o=am(qs)
    if o is None: continue
    ks=[d for d in range(4) if qs[d] is not None and keep(slide(c,d))]
    s=st[sg]; s['V* visits']+=mo; s['board keeps']+=mo*keep(c)
    # two largest tiles equal (the pair that makes the next tile)
    vals=sorted(c,reverse=True); s['top two equal']+=mo*(vals[0]==vals[1])
    if ks and o not in ks:
        bk=max(ks,key=lambda d:qs[d]); loss=qs[o]-qs[bk]
        s['V* move breaks the filter']+=mo; s['loss if forced']+=mo*loss
        ex[sg].append((mo*loss,c,o,bk,qs))
for sg in (106,107,7,6):
    if sg not in st: continue
    s=st[sg]; t=s['V* visits']
    print(f"== {name[sg]}: V* visits {t:.2f}; board satisfies the filter {s['board keeps']/t:.2f}; two largest tiles equal {s['top two equal']/t:.2f}; V* move breaks the filter {s['V* move breaks the filter']/t:.3f}; loss to V* if forced {100*s['loss if forced']:.3f} pts")
    for w,c,o,bk,qs in sorted(ex[sg],key=lambda r:-r[0])[:5]:
        print(f"   {100*w:.3f}: {show(c)} | V* {DN[o]} ({qs[o]:.3f}) -> {show(slide(c,o))} | filter {DN[bk]} ({qs[bk]:.3f}) -> {show(slide(c,bk))}")
