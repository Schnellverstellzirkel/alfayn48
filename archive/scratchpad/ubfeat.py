import sys, collections
sys.argv=[sys.argv[0]]+sys.argv[1:]
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def slide(line):
    t=[x for x in line if x]; o=[]; i=0; sc=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); sc+=2**(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o)), sc
def move(cs,d):
    o=cs[:]; s=0
    for i in range(4):
        idx=[4*i+c for c in range(4)] if d==0 else [4*i+3-c for c in range(4)] if d==1 else [4*r+i for r in range(4)] if d==2 else [4*(3-r)+i for r in range(4)]
        new,sc=slide([cs[j] for j in idx]); s+=sc
        for j,v in zip(idx,new): o[j]=v
    return o,s
C={0,3,12,15}
def feat(cs):
    m=max(cs); return dict(corner=cs.index(m) in C and cs.count(m)==1, empt=cs.count(0), big=sorted(cs,reverse=True)[:6])
N=['L','R','U','D']
st=collections.Counter(); show=int(sys.argv[2]) if len(sys.argv)>2 else 0
rows=[l.split() for l in open(sys.argv[1])]
for k,x in enumerate(rows):
    b=int(x[3],16); bd,nd=int(x[5]),int(x[6]); cs=cells(b)
    ta,ts=move(cs,bd); sa,ss=move(cs,nd); f0,ft,fs=feat(cs),feat(ta),feat(sa)
    st['n']+=1; st['corner before']+=f0['corner']; st['table keeps corner']+=ft['corner']; st['search keeps corner']+=fs['corner']
    st['table merges']+=ts>0; st['search merges']+=ss>0; st['search scores more']+=ss>ts
    st['table empties']+=ft['empt']; st['search empties']+=fs['empt']; st['dup top']+= len(set(f0['big'][:4]))<4
    st['has 16384']+= 14 in cs; st['two 8192 or more equal']+= any(cs.count(v)>1 for v in range(11,15))
    st['pair '+N[bd]+N[nd]]+=1
    if k<show:
        print(x[4], 'table',N[bd],'search',N[nd],'gap %.0f'%(float(x[8])-float(x[7])))
        for r in range(4): print('   ', ' '.join('%5d'%(2**v if v else 0) for v in cs[4*r:4*r+4]), ' | ', ' '.join('%5d'%(2**v if v else 0) for v in ta[4*r:4*r+4]), ' | ', ' '.join('%5d'%(2**v if v else 0) for v in sa[4*r:4*r+4]))
n=st['n']
for k,v in st.items():
    if k=='n': continue
    print('%-26s %.3f'%(k, v/n))
