import pickle, numpy as np, collections
F="/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/frame/carry"
res=pickle.load(open(F+"/games.pkl","rb"))
adj=[(a,b) for a in range(8) for b in range(8) if a<b and abs(a//4-b//4)+abs(a%4-b%4)==1]
def feats(b):
    e=sum(1 for x in b if x==0); m=sum(1 for a,c in adj if b[a] and b[a]==b[c])
    top=sum(1 for a,c in adj if a<4 and c<4 and b[a] and b[a]==b[c]); vert=sum(1 for a,c in adj if a<4<=c and b[a] and b[a]==b[c]); r1=sum(1 for a,c in adj if a>=4 and b[a] and b[a]==b[c])
    return e,m,top,vert,r1
at=[(next(((s,v,b) for s,v,b in t if s>=120),None),o) for t,o in res]; at=[(x,o) for x,o in at if x]
T=collections.defaultdict(lambda:[0,0,0.0])
for (s,v,b),o in at:
    e,m,top,vert,r1=feats(b); k=(min(e,2),min(m,2)); T[k][0]+=1; T[k][1]+=(v<=1e-6); T[k][2]+=v
print("at the first board with free sum >= 120: (empty cells, merging pairs) -> boards, share with V=0, mean V, real win")
W=collections.defaultdict(lambda:[0,0])
for (s,v,b),o in at:
    e,m,*_=feats(b); W[(min(e,2),min(m,2))][0]+=1; W[(min(e,2),min(m,2))][1]+=o
for k in sorted(T): n,z,sv=T[k]; print(f"  {k}: {n} boards, V=0 on {z/n:.3f}, mean V {sv/n:.3f}, win {W[k][1]/W[k][0]:.3f}")
# lost-for-sure boards: what is special among full boards with merges
full=[(b,v,o) for (s,v,b),o in at if feats(b)[0]==0]
print("full boards:",len(full),"V=0:",sum(v<=1e-6 for b,v,o in full))
c=collections.Counter(); cz=collections.Counter()
for b,v,o in full:
    e,m,top,vert,r1=feats(b); k=(min(top,1),min(vert,1),min(r1,1)); c[k]+=1; cz[k]+=(v<=1e-6)
print("  full boards by (pair in the top row, vertical pair, pair in the second row): count, share V=0")
for k in sorted(c): print("   ",k,c[k],round(cz[k]/c[k],3))
