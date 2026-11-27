import pickle, numpy as np, collections
F="/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/frame/carry"
res=pickle.load(open(F+"/games.pkl","rb"))
lost=[t for t,o in res if o==0]; won=[t for t,o in res if o==1]
def q(a): a=np.array(a); return f"median {np.median(a):.0f}, quartiles {np.percentile(a,25):.0f} to {np.percentile(a,75):.0f}"
for th in (0.5,0.2,0.05):
    mb=[len(t)-1-next(i for i,(s,v,b) in enumerate(t) if v<th) for t in lost if any(v<th for s,v,b in t)]
    sm=[next(s for s,v,b in t if v<th) for t in lost if any(v<th for s,v,b in t)]
    print(f"lost games: first board under V {th}: moves before the death {q(mb)}; free sum there {q(sm)}; {len(mb)} of {len(lost)}")
# the largest single drop (one spawn) in each lost game
dr=[]; 
for t in lost:
    j=max(range(1,len(t)),key=lambda i:t[i-1][1]-t[i][1]); dr.append((t[j-1][1]-t[j][1],len(t)-1-j,t[j-1][0],sum(1 for x in t[j-1][2] if x==0)))
d=np.array(dr); print(f"largest one-step drop in a lost game: mean size {d[:,0].mean():.3f}; moves before the death {q(d[:,1])}; free sum before it {q(d[:,2])}; empty cells before the move {q(d[:,3])}")
print("share of the value lost in the last k moves (lost games, mean V k moves before the death):", {k: round(float(np.mean([t[max(0,len(t)-1-k)][1] for t in lost])),3) for k in (1,2,3,4,6,8,12,20)})
print("won games, mean V k moves before the win:", {k: round(float(np.mean([t[max(0,len(t)-1-k)][1] for t in won])),3) for k in (1,2,3,4,6,8,12,20)})
