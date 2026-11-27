import numpy as np, sys, collections
exec(open('sqmiss.py').read().split("V={}")[0])
V={}
for l in open('sq13_vals.txt'):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
# the full trace, to know how each game ends
T=np.fromfile('/mnt/steamlibrary/g2048math/pools/trace_f94_3ply_16384.bin',dtype=np.uint64); zt=np.where(T==0)[0]; stt=np.concatenate([[0],zt[:-1]+1])
def moved_big(c,a): return [v for v in (14,12,11,10) if c.count(v)==1 and a.count(v)==1 and c.index(v)!=a.index(v)]
res=collections.Counter(); n=0; tot=collections.Counter()
for s,e in zip(stt,zt):
    made=False; drop=False; dropbad=False; dropS=None; wrong=False
    for i in range(s,e-1):
        c0=cells(T[i])
        if c0.count(13)>=1: made=True; break
        if c0.count(14)!=1: continue
        S=sum(1<<x for x in c0 if x)
        if S<24476: continue
        k=int(T[i])
        nxc=cells(T[i+1])
        # the move played
        pl=None
        for d in range(4):
            a=move(c0,d)
            if a==c0: continue
            diff=[j for j in range(16) if a[j]!=nxc[j]]
            if len(diff)==1 and a[diff[0]]==0 and nxc[diff[0]] in (1,2): pl=a
        if pl is None: continue
        if moved_big(c0,pl):
            drop=True
            if k in V:
                v,m,sy=V[k]
                if v>=0.5: dropbad=True   # the table had a good quiet move
    if not made and all(cells(T[j]).count(13)==0 for j in range(s,e)): pass
    died=not any(cells(T[j]).count(13)>=1 for j in range(s,e))
    # only games that reach 24476 with no 8192
    reach=any(cells(T[j]).count(13)==0 and cells(T[j]).count(14)==1 and sum(1<<x for x in cells(T[j]) if x)>=24476 for j in range(s,e))
    if not reach: continue
    n+=1; key=('a large tile moved while the table valued the board 0.5 or more' if dropbad else ('a large tile moved from a board the table valued under 0.5 or did not know' if drop else 'no large tile moved'))
    tot[key]+=1; res[key]+=died
print(n,'games reach tile sum 24476 without the 8192')
for k in tot: print(f"   {k:78s} {tot[k]:5d} games, {res[k]:3d} die before the 8192 ({100*res[k]/tot[k]:.1f}%)")
