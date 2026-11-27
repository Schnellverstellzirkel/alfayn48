# disorder.py: how the second row gets out of order in the squeeze before the 8192 (f94 alone), and what it costs (exact)
import numpy as np, collections, random
exec(open('sqmiss.py').read().split("V={}")[0])
V={}
for l in open('sq13_vals.txt'):
    p=l.split(); V[int(p[0],16)]=float(p[1])
b=np.fromfile('sq13_games.bin',dtype=np.uint64); z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1])
def fr2(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==12: return s
    return None
def ordered(r):
    x=[v for v in r if v]; return x==sorted(x) or x==sorted(x,reverse=True)
cause=collections.Counter(); drop=collections.defaultdict(list); ex=collections.defaultdict(list); games=0; gdis=0; tot=collections.Counter()
for s,e in zip(starts,z):
    if e-s<3: continue
    q=fr2(cells(b[s]))
    if q is None: continue
    games+=1; B=[turn(cells(b[i]),q) for i in range(s,e)]; had=False
    for i in range(1,len(B)):
        a,c=B[i-1],B[i]
        if a[0:4]!=c[0:4] or c[0]!=14: continue
        if ordered(a[4:8]) and not ordered(c[4:8]):
            # which move, and where the new tile landed
            mv=None
            for d in range(4):
                m=move(a,d)
                if m==a: continue
                diff=[j for j in range(16) if m[j]!=c[j]]
                if len(diff)==1 and m[diff[0]]==0 and c[diff[0]] in (1,2): mv=(d,m,diff[0])
            if mv is None: continue
            d,m,sp=mv
            if not ordered(m[4:8]): k='the move itself: '+('up brings a tile into the second row' if d==2 else ('a merge or slide inside the second row' if d<2 else 'down'))
            else: k='the new tile lands in a hole of the second row after '+('a slide of that row' if d<2 and m[4:8]!=a[4:8] else ('up' if d==2 else 'another move'))
            cause[k]+=1; had=True
            va=V.get(int(b[s+i-1])); vc=V.get(int(b[s+i]))
            if va is not None and vc is not None: drop[k].append(va-vc)
            if len(ex[k])<2: ex[k].append((a,c))
    gdis+=had
print(games,'games;',gdis,'have a moment where the second row goes out of order;',sum(cause.values()),'such moments')
for k,n in cause.most_common():
    dv=drop[k]; print(f"   {n:5d}  {k:70s} exact value lost at that moment: mean {np.mean(dv) if dv else float('nan'):.4f} ({len(dv)} valued)")
    for a,c in ex[k]: print('          ',fmt(a),'  ->  ',fmt(c))
