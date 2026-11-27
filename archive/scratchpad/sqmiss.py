# sqmiss.py GAMES VALS [N]: the network's moves in a squeeze against the exact table, in board terms.
# Frame: the 16384 top left, the next large tile beside it. Row 2 is the row under the large tiles.
import numpy as np, sys, collections, random
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def line(l):
    t=[v for v in l if v]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(len(l)-len(o))
def move(c,d):
    o=[0]*16
    for k in range(4):
        idx=[4*k+j for j in range(4)] if d<2 else [4*j+k for j in range(4)]
        if d in (1,3): idx=idx[::-1]
        for i,v in zip(idx,line([c[i] for i in idx])): o[i]=v
    return o
def turn(c,s):
    o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=(q,r) if s&4 else (r,q)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            o[4*r2+c2]=c[4*r+q]
    return o
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
def frame(c):
    big=sorted(set(c),reverse=True)
    for s in range(8):
        t=turn(c,s)
        if t[0]==big[0] and t[1]==big[1]: return s
    return None
V={}
for l in open(sys.argv[2]):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
b=np.fromfile(sys.argv[1],dtype=np.uint64); z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1])
SMALL=4
def squat(c): return sum(1 for v in c[4:8] if 0<v<=SMALL)
def kind(cc,a):
    d='LRUD'[[q for q in range(4) if move(cc,q)==a][0]]
    top=a[0:4]!=cc[0:4]; ds=squat(a)-squat(cc)
    mg=[v for v in range(2,15) for _ in range(max(0,a.count(v)-cc.count(v)))]
    w='moves the top row' if top else ('adds a small tile to row 2' if ds>0 else ('clears a small tile from row 2' if ds<0 else ('changes row 2' if a[4:8]!=cc[4:8] else 'below row 2')))
    return d, w, ('merge %d'%(1<<max(mg)) if mg else 'no merge')
games=0; cl=collections.defaultdict(lambda:[0,0.0]); ex=collections.defaultdict(list); tot=0.0; nm=0; out=0
for s,e in zip(starts,z):
    if e-s<2: continue
    games+=1
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: out+=1; continue
        v,m,sy=V[k]; c0=cells(k); c=turn(c0,sy); nx=turn(cells(b[i+1]),sy); played=None
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        nm+=1; best=int(np.argmax(m)); r=v-m[played]
        if r<0.002: continue
        fr=frame(c0)
        if fr is None: continue
        inv=[q for q in range(8) if turn(c,q)==c0][0]; cc=turn(c0,fr)
        ap=turn(turn(move(c,played),inv),fr); ab=turn(turn(move(c,best),inv),fr)
        kp=kind(cc,ap); kb=kind(cc,ab)
        key=(f"network {kp[0]}: {kp[1]}", f"table {kb[0]}: {kb[1]}")
        cl[key][0]+=1; cl[key][1]+=r; tot+=r; ex[key].append((r,cc,ab,ap,m[best],m[played]))
print(games,'games,',nm,'moves scored,',out,'boards outside the table; loss',round(100*tot/games,2),'per 100 games')
for key,(cnt,rg) in sorted(cl.items(),key=lambda x:-x[1][1])[:12]:
    print(f"{100*rg/games:5.2f} per 100 games, {cnt:5d} moves, mean {rg/cnt:.3f} | {key[0]} | {key[1]}")
random.seed(3); N=int(sys.argv[3]) if len(sys.argv)>3 else 3
for key,(cnt,rg) in sorted(cl.items(),key=lambda x:-x[1][1])[:N]:
    print('==',key); l=sorted(ex[key],key=lambda x:-x[0])
    for r,cc,ab,ap,mb,mp in l[:2]+random.sample(l[2:],min(2,max(0,len(l)-2))):
        print(f"  loss {r:.3f} (table {mb:.3f}, network {mp:.3f})"); print('      board  ',fmt(cc)); print('      table  ',fmt(ab)); print('      network',fmt(ap))
