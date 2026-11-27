# feat2.py: the two moves relative to the end of the chain (the smallest tile of the two full upper rows)
import sys, numpy as np
from collections import Counter
sys.path.insert(0, sys.argv[1]); import cases as c
S=sys.argv[1]
def load(f):
    B=[];Sc=[]
    for l in open(f):
        a,s=l.split('|'); B.append(int(a.split()[1],16)); Sc.append([float(v) for v in s.split()])
    return B,np.array(Sc)
B,s3=load(S+'/gap_sample_p3.txt'); _,s4=load(S+'/gap_sample_p4.txt'); _,s5=load(S+'/gap_sample_p5.txt'); i=np.arange(len(B))
a3,a4,a5=[np.nanargmax(s,1) for s in (s3,s4,s5)]; ok=(a3!=a4)&(a4==a5); loss=s5[i,a5]-s5[i,a3]
def feats(b,d):
    k,cb=c.canon(b); x=c.cells(cb)
    if not all(x[:8]): return None
    e=min(range(8),key=lambda j:x[j]); ecol=e%4; erow=e//4; ev=x[e]
    ca=c.sym(c.mv(b,d),k); y=c.cells(ca); cd=c.cdir(b,d,k)
    kind='up' if cd==2 else 'down' if cd==3 else ('toward the end' if (cd==1)==(ecol>=2) else 'away from the end')
    adj=lambda z: [z[q] for q in ([e-1] if ecol>0 else [])+([e+1] if ecol<3 else [])+([e+4] if e+4<16 else [])+([e-4] if e>=4 else [])]
    under=lambda z: z[e+4] if e+4<16 else 0
    return dict(kind=kind, end_grew=y[e]>ev and y[:8]!=x[:8], upper_kept=y[:8]==x[:8], twin_adj_before=ev in adj(x), twin_adj_after=(y[:8]==x[:8]) and ev in adj(y), twin_under_after=(y[:8]==x[:8]) and under(y)==ev,
                feeder_under_after=(y[:8]==x[:8]) and under(y)==ev-1, under_empty_after=(y[:8]==x[:8]) and under(y)==0, under_bigger_after=(y[:8]==x[:8]) and under(y)>ev,
                end_in_second=erow==1, lower_merges=(sum(1 for v in x[8:] if v)-sum(1 for v in y[8:] if v)) if y[:8]==x[:8] else 0)
def table(idx,title):
    P=[(feats(B[j],a3[j]),feats(B[j],a4[j])) for j in idx]; P=[p for p in P if p[0] is not None]
    print(f"{title}: {len(P)} boards with both upper rows full"); print("  what the move does                          3-ply move   deeper move")
    for kd in ('toward the end','away from the end','up','down'): print(f"  slides {kd:36s} {100*np.mean([p[0]['kind']==kd for p in P]):6.1f}%     {100*np.mean([p[1]['kind']==kd for p in P]):6.1f}%")
    for n,t in (('upper_kept','keeps both upper rows'),('end_grew','merges into the end tile'),('twin_adj_after','leaves a twin of the end tile next to it'),('twin_under_after','leaves a twin under the end tile'),('feeder_under_after','leaves a tile one size smaller under the end'),('under_empty_after','leaves the cell under the end empty'),('under_bigger_after','leaves a larger tile under the end')):
        print(f"  {t:43s} {100*np.mean([p[0][n] for p in P]):6.1f}%     {100*np.mean([p[1][n] for p in P]):6.1f}%")
    print(f"  merges in the two lower rows per move        {np.mean([p[0]['lower_merges'] for p in P]):6.2f}      {np.mean([p[1]['lower_merges'] for p in P]):6.2f}")
    cnt=Counter((p[0]['kind'],p[1]['kind']) for p in P); print("  pairs (3-ply, deeper):", ', '.join(f"{a} -> {b} {100*n/len(P):.0f}%" for (a,b),n in cnt.most_common(5)))
idx=np.where(ok)[0]; table(idx,"all boards where 4-ply and 5-ply agree against 3-ply")
table(idx[np.argsort(-loss[idx])[:190]],"the tenth where the 3-ply move gives up most")
table(idx[np.argsort(-loss[idx])[:60]],"the 60 where it gives up most")
