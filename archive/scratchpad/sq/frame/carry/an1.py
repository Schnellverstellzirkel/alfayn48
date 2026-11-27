import pickle, numpy as np, collections
F="/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/frame/carry"
res=pickle.load(open(F+"/games.pkl","rb"))
def show(b): return " ".join("%2d"%(2**e if e else 0) for e in b[:4])+" / "+" ".join("%2d"%(2**e if e else 0) for e in b[4:8])
# value by free sum, for won and lost games
for S in (64,96,104,112,116,120,124,128):
    w=[next((v for s,v,b in t if s>=S),None) for t,o in res if o==1]; l=[next((v for s,v,b in t if s>=S),None) for t,o in res if o==0]
    w=[x for x in w if x is not None]; l=[x for x in l if x is not None]
    print(f"free sum >= {S}: won games {len(w)} mean V {np.mean(w):.3f}; lost games {len(l)} mean V {np.mean(l):.3f}, share of lost with V<0.05 {np.mean(np.array(l)<0.05):.3f}, won with V<0.05 {np.mean(np.array(w)<0.05):.4f}")
# boards at the first state with free sum >= 120
at=[(next(((s,v,b) for s,v,b in t if s>=120),None),o) for t,o in res]; at=[(x,o) for x,o in at if x]
vs=np.array([x[1] for x,o in at]); print("states at first sum>=120:", len(at), "value histogram", np.histogram(vs,bins=[0,1e-6,0.05,0.2,0.5,0.8,0.95,1.0001])[0])
c=collections.Counter(); cw=collections.Counter()
for (s,v,b),o in at:
    k=(b.index(6) if 6 in b else -1); c[k]+=1; cw[k]+= (v>1e-6)
print("cell of the 64 at sum>=120 (cells 0-3 top row, 4-7 second row, goal 7): count, share with V>0:", {k:(c[k],round(cw[k]/c[k],3)) for k in sorted(c)})
# most common lost and winning patterns
cl=collections.Counter(b for (s,v,b),o in at if v<=1e-6); cwn=collections.Counter(b for (s,v,b),o in at if v>1e-6)
print("lost (V=0) examples:"); [print("  ",show(b),n) for b,n in cl.most_common(6)]
print("winning examples:"); [print("  ",show(b),n) for b,n in cwn.most_common(6)]
