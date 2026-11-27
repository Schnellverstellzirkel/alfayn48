# feat.py: what the 3-ply move and the deeper move differ in, in the terms of the technique book
import sys, numpy as np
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
    k,cb=c.canon(b); ca=c.sym(c.mv(b,d),k); x=c.cells(cb); y=c.cells(ca); cd=c.cdir(b,d,k)
    twin=lambda z: sum(1 for j in range(4) if z[j] and z[4+j]==z[j]); feed=lambda z: sum(1 for j in range(4) if z[j]>1 and z[4+j]==z[j]-1)
    big=lambda z: sum(1 for j in range(4) if z[4+j]>z[j])   # a second-row tile larger than the tile above it
    full=lambda z,r: all(z[4*r+j] for j in range(4))
    return dict(up=cd==2,left=cd==0,right=cd==1,down=cd==3, top_kept=x[:4]==y[:4], top_merge=sorted(x[:4])!=sorted(y[:4]) and sum(1 for v in y[:4] if v)<=sum(1 for v in x[:4] if v) and max(y[:4])>=max(x[:4]) and x[:4]!=y[:4] and sum(1<<v for v in y[:4] if v)>=sum(1<<v for v in x[:4] if v),
        top_opened=full(x,0) and not full(y,0), top_grew=sum(1<<v for v in y[:4] if v)>sum(1<<v for v in x[:4] if v), top_lost=sum(1<<v for v in y[:4] if v)<sum(1<<v for v in x[:4] if v),
        second_kept=x[4:8]==y[4:8], twin_more=twin(y)>twin(x), twin_after=twin(y)>0, feeder_more=feed(y)>feed(x), feeder_after=feed(y)>0, bigger_below_after=big(y)>0,
        merges=sum(1 for v in x if v)-sum(1 for v in y if v), corner_kept=y[0]==x[0])
names=['up','left','right','down','top_kept','top_opened','top_grew','top_lost','second_kept','twin_more','twin_after','feeder_more','feeder_after','bigger_below_after','corner_kept','merges']
def table(idx,title):
    F3=[feats(B[j],a3[j]) for j in idx]; F4=[feats(B[j],a4[j]) for j in idx]
    print(f"{title}: {len(idx)} boards"); print("  feature                3-ply move   deeper move")
    for n in names:
        v3=np.mean([f[n] for f in F3]); v4=np.mean([f[n] for f in F4]); print(f"  {n:20s}  {v3*(1 if n=='merges' else 100):8.1f}{'' if n=='merges' else '%'}   {v4*(1 if n=='merges' else 100):8.1f}{'' if n=='merges' else '%'}")
    # joint: direction pairs
    from collections import Counter
    nm=['left','right','up','down']; cnt=Counter()
    for j in idx:
        k,cb=c.canon(B[j]); cnt[(nm[c.cdir(B[j],a3[j],k)],nm[c.cdir(B[j],a4[j],k)])]+=1
    print("  most frequent (3-ply move, deeper move):", ', '.join(f"{a}->{b} {100*n/len(idx):.0f}%" for (a,b),n in cnt.most_common(6)))
idx=np.where(ok)[0]; table(idx,"all boards where 4-ply and 5-ply agree against 3-ply")
top=idx[np.argsort(-loss[idx])[:190]]; table(top,"the tenth of them where the 3-ply move gives up most (1,244 points or more)")
