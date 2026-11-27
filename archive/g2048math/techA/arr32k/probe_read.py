# probe_read.py FILE...: move values of the slot-drop boards from repr_probeu --probe text output (board v L R U D turn,
# move values on the turned board). Maps them back to the real board's moves; prints, per board, the drop (uni8q's one move)
# and the best slot-keeping move with their values in each frame file, then the summary.
import sys, numpy as np
from g import *
from arr_sym import fsym
F=lambda b,k: int(fsym(np.uint64(b),k))
ev={}
for l in open('path_low.adv'):
    p=l.split()
    if len(p)<8 or p[5]!='|' or p[6]!='1' or len(p[7])!=1: continue
    b=int(p[0],16); s=int(p[3])
    if s<31744 or s>=32512: continue
    L=wall(b)
    if L is None or cells(b)[L[3]]!=11: continue
    d=NAMES.index(p[7]); a=mv(b,d); La=wall(a)
    if La is not None and cells(a)[La[3]]==11: continue
    ev[b]=(p[1],s,d,p[12] if len(p)>12 else '-')
def keeps(b,d):
    a=mv(b,d); L=wall(a); return L is not None and cells(a)[L[3]]==11
def mapped(b,vals,tn):
    for inv in (False,True):
        k=tn
        if inv: k=[j for j in range(8) if F(F(b,tn),j)==b][0] if False else tn
        bt=F(b,tn) if not inv else [x for x in [F(b,j) for j in range(8)] if F(x,tn)==b][0]
        out={}
        ok=True
        for d in legal(b):
            a=mv(b,d); at=F(a,tn) if not inv else [x for x in [F(a,j) for j in range(8)] if F(x,tn)==a][0]
            m=[dd for dd in range(4) if mv(bt,dd)==at and mv(bt,dd)!=bt]
            if len(m)!=1 or vals[m[0]]<0: ok=False; break
            out[d]=vals[m[0]]
        if ok: return out
    return None
R={}
for f in sys.argv[1:]:
    for l in open(f):
        p=l.split(); b=int(p[0],16)
        if b not in ev: continue
        m=mapped(b,[float(x) for x in p[2:6]],int(p[6]))
        R.setdefault(b,{})[f]=(float(p[1]),m)
fs=sys.argv[1:]
print('game sum u6x | per file: v, drop value, best keep value, keep-drop')
gaps={f:[] for f in fs}
for b,(gid,s,d,u6) in sorted(ev.items(),key=lambda x:x[1][1]):
    if b not in R: continue
    line=f'{gid} {s} u6x {u6:>4} |'
    for f in fs:
        if f not in R[b] or R[b][f][1] is None: line+=' -- |'; continue
        v,m=R[b][f]; ks=[(m[j],j) for j in m if keeps(b,j)]
        if not ks: line+=f' {v:.5f} no keep |'; continue
        kv,kj=max(ks); g=kv-m[d]; gaps[f].append(g)
        line+=f' {v:.5f} {NAMES[d]} {m[d]:.5f} {NAMES[kj]} {kv:.5f} {g:+.5f} |'
    print(line)
for f in fs:
    g=np.array(gaps[f])
    if len(g): print(f, len(g),'boards: keep minus drop mean %+.5f, median %+.5f, min %+.5f, max %+.5f, keep better on %d'%(g.mean(),np.median(g),g.min(),g.max(),(g>0).sum()))
