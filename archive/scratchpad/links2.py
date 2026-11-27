import numpy as np, collections
exec(open('sqmiss.py').read().split("V={}")[0])
V={}
for l in open('sq13_vals.txt'):
    p=l.split(); V[int(p[0],16)]=float(p[1])
NB=[[j for j in (i-4,i+4,i-1 if i%4 else -1,i+1 if i%4<3 else -1) if 0<=j<16] for i in range(16)]
def fr2(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==12: return t
    return None
def between(t,p,q):
    """cells strictly between p and q when they share a row or a column, else None"""
    if p//4==q//4: a,bb=sorted((p,q)); return [t[i] for i in range(a+1,bb)]
    if p%4==q%4: a,bb=sorted((p,q)); return [t[i] for i in range(a+4,bb,4)]
    return None
by=collections.defaultdict(list); kind=collections.defaultdict(list); ex=collections.defaultdict(list)
for k,v in V.items():
    c=cells(k); S=sum(1<<x for x in c if x)
    if not (24544<=S<24576): continue
    t=fr2(c)
    if t is None: continue
    brk=[]
    for w in range(12,1,-1):
        if t.count(w)!=1 or t.count(w-1)!=1: break
        if w-1<=8 and t.index(w-1) not in NB[t.index(w)]: brk.append(w-1)
    if len(brk)==0: by['no broken pair'].append(v)
    elif len(brk)==1:
        w=brk[0]; by[f'only the {1<<(w+1)} and the {1<<w} do not touch'].append(v)
        p,q=t.index(w+1),t.index(w); bt=between(t,p,q)
        kk='same line, only empty cells between' if bt is not None and all(x==0 for x in bt) else ('same line, a tile between' if bt is not None else 'not on one line')
        kind[kk].append(v)
        if len(ex[kk])<3 and v<0.9: ex[kk].append((v,t))
    else: by['two or more'].append(v)
print('real boards, tile sum 24544 to 24574, exact chance to make the 8192:')
for k,v in sorted(by.items(),key=lambda x:-len(x[1])): print(f"   {k:48s} {len(v):6d} boards  {np.mean(v):.4f}")
print('one broken pair, by how the two tiles stand:')
for k,v in sorted(kind.items(),key=lambda x:-len(x[1])):
    print(f"   {k:40s} {len(v):6d} boards  {np.mean(v):.4f}")
    for vv,t in ex[k]: print('        %.3f  %s'%(vv,fmt(t)))
