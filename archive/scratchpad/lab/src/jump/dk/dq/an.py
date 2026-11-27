import sys, collections
f=sys.argv[1]
S=collections.defaultdict(lambda: collections.defaultdict(float))
segname={4:'build 16',3:'build 8',2:'build 4',1:'build 2'}
def am(v):
    best=None
    for d,x in enumerate(v):
        if x is None: continue
        if best is None or x>v[best]+1e-9: best=d
    return best
for l in open(f):
    p=l.rstrip('\n').split('\t'); sg=int(p[1]); ma=float(p[3]); mb=float(p[4])
    mv=[]
    for d in range(4):
        q=p[5+6*d:11+6*d]
        mv.append(None if q[0]=='NA' else [float(x) for x in q])
    col=lambda j:[None if m is None else m[j] for m in mv]
    qs,qa,qb,qax,qbx,mob=(col(j) for j in range(6))
    a6,a8,x8,x6=am(qa),am(qb),am(qbx),am(qax)
    if a6 is None: continue
    s=S[sg]; s['mass8']+=mb; s['n']+=1
    if a6==a8: continue
    dq=qs[a6]-qs[a8]          # V* advantage of the depth-6 move over the depth-8 move
    w=mb
    s['dis_mass']+=w; s['gain']+=w*dq
    k='6right' if dq>0 else '8right'
    s[k+'_mass']+=w; s[k+'_gain']+=w*dq
    i8=lambda d:(qb[d]-qbx[d])/2000.0
    s[k+'_dinfl8']+=w*(i8(a8)-i8(a6)); s[k+'_dmob']+=w*(mob[a8]-mob[a6])
    s[k+'_exact8_agrees6']+=w*(x8==a6); s[k+'_exact6_agrees6']+=w*(x6==a6)
for sg in sorted(S,reverse=True):
    s=S[sg]; print(f"{segname.get(sg,sg)}: boards {int(s['n'])}, mass {s['mass8']:.3f}, disagreement mass {s['dis_mass']:.4f}, gain of the depth-6 moves {100*s['gain']:+.4f} pts")
    for k in ('6right','8right'):
        m=s[k+'_mass']
        if m>0: print(f"   {k}: mass {m:.4f}, gain {100*s[k+'_gain']:+.4f} pts, inflation at depth 8 (8's move minus 6's) {s[k+'_dinfl8']/m:+.4f}, mobility {s[k+'_dmob']/m:+.3f}, exact depth 8 picks 6's move {s[k+'_exact8_agrees6']/m:.2f}, exact depth 6 picks it {s[k+'_exact6_agrees6']/m:.2f}")
