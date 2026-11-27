# techniques agent A: for each lost game (last 200 moves), the move where the luck-adjusted value fell most. Value V = the player's
# search score at play depth (rung 4). Fall of move t = r + E_spawn[V(next board)] - V(b_t), so the spawn's luck is taken out.
# It splits into regret (Q(played) - V, zero when the search's own move is played) and horizon (r + E V(next) - Q(played)).
import collections, math
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_fall'
ENT=[16384,24576,28672,30720,31744,32256,32512,32640,32768]; BN=['8192','4096','2048','1024','512','256','128','cascade']
def ex(b): return [(b>>(4*i))&15 for i in range(16)]
def row(r):
    t=[v for v in r if v]; o=[]; i=0; sc=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); sc+=1<<(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o)), sc
def mv(c,d):
    n=[0]*16; sc=0
    for r in range(4):
        idx=[r*4+k for k in range(4)] if d<2 else [k*4+r for k in range(4)]
        if d in (1,3): idx=idx[::-1]
        o,s=row([c[i] for i in idx]); sc+=s
        for i,v in zip(idx,o): n[i]=v
    return n,sc
def enc(c): return sum(v<<(4*i) for i,v in enumerate(c))
sf=open(D+'/scores.txt')
def nxt():
    l=sf.readline(); p=l.split('|')[1].split(); v=[float(x) for x in p]
    return [None if math.isnan(x) else x for x in v]
best={}  # game -> (fall, info)
n=0
for l in open(D+'/index.txt'):
    s,gi,t,T,b,x,ne=l.split(); t=int(t); T=int(T); ne=int(ne); b=int(b,16); x=int(x,16)
    q=nxt(); V=max(v for v in q if v is not None)
    c=ex(b); dp=[d for d in range(4) if enc(mv(c,d)[0])==x and enc(mv(c,d)[0])!=b]; dp=dp[0]; r=mv(c,dp)[1]
    W=0.0
    for i in range(ne):
        v2=nxt(); v4=nxt()
        W+=(0.9*max([v for v in v2 if v is not None], default=0.0)+0.1*max([v for v in v4 if v is not None], default=0.0))/ne
    fall=(r+W-V)/max(V,1.0); reg=(q[dp]-V)/max(V,1.0); hor=(r+W-q[dp])/max(V,1.0)
    key=(s,gi)
    if key not in best or fall<best[key][0]:
        best[key]=(fall,reg,hor,t,T,b,x,dp,q.index(V),V)
    n+=1
print(n,'moves read,',len(best),'lost games')
# who decided and the pattern
def frame_dirs(c):
    p=c.index(max(c)); r,k=divmod(p,4); m2=max(v for v in c if v<max(c)); q=c.index(m2)
    by_row = q//4==r
    return by_row, r, k
def dirclass(c,d):
    by_row,r,k=frame_dirs(c)
    # d: 0 left 1 right 2 up 3 down
    if by_row:
        toward = (d==2 and r==0) or (d==3 and r==3)
        away = (d==3 and r==0) or (d==2 and r==3)
    else:
        toward = (d==0 and k==0) or (d==1 and k==3)
        away = (d==1 and k==0) or (d==0 and k==3)
    return 'toward the chain edge' if toward else 'away from the chain edge' if away else 'along the chain edge'
def chainmoved(c,y):
    return any(y[i]!=c[i] and c[i]>=11 for i in range(16))
P=collections.Counter(); W=collections.Counter(); allf=[]
for key,(fall,reg,hor,t,T,b,x,dp,ds,V) in best.items():
    c=ex(b); y=ex(x); ts=sum(1<<v for v in c if v); band=max(j for j in range(8) if ENT[j]<=ts) if max(c)==14 else -1
    who='search' if dp==ds else 'a layer (table, frame or envelope)'
    W[who]+=1; allf.append((fall,reg,hor,T-t))
    if who=='search':
        pat=(BN[band] if band>=0 else 'before the 16384', dirclass(c,dp), 'empty %d'%min(c.count(0),3), 'moves a chain tile' if chainmoved(c,y) else 'chain kept')
        P[pat]+=1
print('who decided the largest fall:', dict(W))
f=sorted(allf); m=lambda v: sum(v)/len(v)
md=lambda v: sorted(v)[len(v)//2]
print(f"largest fall per lost game, as a share of V: median {md([a[0] for a in allf]):.3f}; regret part median {md([a[1] for a in allf]):.3f}, horizon part median {md([a[2] for a in allf]):.3f}; moves before the end: median {md([a[3] for a in allf])}")
L=collections.Counter()
for key,(fall,reg,hor,t,T,b,x,dp,ds,V) in best.items():
    if dp==ds: continue
    c=ex(b); y=ex(x); ts=sum(1<<v for v in c if v); band=max(j for j in range(8) if ENT[j]<=ts) if max(c)==14 else -1
    L[(BN[band] if band>=0 else 'before the 16384', dirclass(c,dp), 'moves a chain tile' if chainmoved(c,y) else 'chain kept')]+=1
print('layer-decided largest falls by build and move kind (count, per game of 4,500):')
for pat,v in L.most_common(6): print(f"  {v:4d}  {v/4500:.3f}  {' | '.join(pat)}")
B=collections.Counter(); 
for key,(fall,reg,hor,t,T,b,x,dp,ds,V) in best.items():
    c=ex(b); ts=sum(1<<v for v in c if v); band=max(j for j in range(8) if ENT[j]<=ts) if max(c)==14 else -1; B[(BN[band] if band>=0 else 'before 16384', 'search' if dp==ds else 'layer')]+=1
print('by build:', ', '.join(f"{k[0]} {k[1]} {v}" for k,v in sorted(B.items())))
print('most frequent search-decided patterns (count, per lost game, per game of 4,500):')
for pat,v in P.most_common(8): print(f"  {v:4d}  {v/len(best):.3f}  {v/4500:.3f}  {' | '.join(pat)}")
