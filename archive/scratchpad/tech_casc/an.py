import numpy as np, collections
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_casc/'
val={}
for f in ('v7.txt','v8.txt'):
    for l in open(D+f): k,v=l.split(); val[int(k)]=float(v)
meta=[l.split() for l in open(D+'pool_meta.txt')]
ent={'win':[], 'loss':[]}; cov={'win':[0,0],'loss':[0,0]}
games=collections.defaultdict(list)
for m in meta:
    k=int(m[0]); g=(m[1],m[2]); res=m[3]; off=int(m[4]); left=int(m[5])
    if off==0:
        cov[res][1]+=1
        if k in val: cov[res][0]+=1; ent[res].append(val[k])
    if res=='loss': games[g].append((off,left,val.get(k),m[7]))
for r in ent:
    v=np.array(ent[r]); print(f"{r}: entry boards in a frame {cov[r][0]} of {cov[r][1]}, mean {v.mean():.3f}, median {np.median(v):.3f}, below 0.5 {100*(v<0.5).mean():.1f}%, below 0.8 {100*(v<0.8).mean():.1f}%")
# lost games: first board (in frame) where value drops below 0.5, measured as moves before death; and where frame coverage ends
drops=[]; fallsout=[]; never=0; ncov=0
for g,L in games.items():
    L.sort(); e=L[0]
    if e[2] is None: continue
    ncov+=1
    if e[2]<0.5: drops.append(('at entry',e[1])); continue
    prev=e
    found=False
    for x in L[1:]:
        if x[2] is None: fallsout.append(prev[1]); found=True; break
        if x[2] < prev[2]-0.2: drops.append(('drop',x[1],prev[2],x[2])); found=True; break
        prev=x
    if not found: never+=1
print(f"lost games with the entry in a frame: {ncov}; already below 0.5 at entry: {sum(1 for d in drops if d[0]=='at entry')}")
dd=[d for d in drops if d[0]=='drop']
print(f"  value falls by 0.2 or more in one move inside the frames: {len(dd)}, moves before death at that move: median {np.median([d[1] for d in dd]) if dd else '-'}; values {[(round(d[2],2),round(d[3],2)) for d in dd[:12]]}")
print(f"  leave the frames (no frame holds the next board): {len(fallsout)}, moves before death median {np.median(fallsout) if fallsout else '-'}")
print(f"  no drop seen and stay in frames to the end: {never}")
