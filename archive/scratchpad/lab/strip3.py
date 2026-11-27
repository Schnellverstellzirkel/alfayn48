from oracle import *
import collections
L='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab'
o=Oracle(f'{L}/s24_7',2,4,7); rng=random.Random(5)
# after each move of best play: the value if the new tile is a 2 against a 4, by what the board holds
D=collections.defaultdict(list); decl=collections.Counter(); declex=[]; cellcost=collections.defaultdict(list)
for g in range(2500):
    won,hist,last=o.play(rng)
    for t,d in hist:
        mv=o.moves(t); val,a,w,mg=mv[d]
        if w: continue
        e=[j for j in range(8) if a[j]==0]
        v2=np.mean([o.val(a[:j]+[1]+a[j+1:]) for j in e]); v4=np.mean([o.val(a[:j]+[2]+a[j+1:]) for j in e])
        has4=a.count(2); has2=a.count(1); small=min([v for v in a[:4] if v] or [0])
        key=('a 4 already stands' if has4 else 'no 4 on the board')+(', and a lone 2' if has2==1 else (', no 2' if has2==0 else ', two 2s or more'))
        D[key].append((v2,v4))
        for j in e: cellcost[('register row' if j<4 else 'feeder row')].append(o.val(a[:j]+[2]+a[j+1:])-o.val(a[:j]+[1]+a[j+1:]))
        # declined merges
        if any(x[3] for x in mv.values()) and not mg:
            best_merge=max((x[0] for x in mv.values() if x[3]),default=0)
            decl['declined']+=1
            if val-best_merge>0.03 and len(declex)<5: declex.append((val-best_merge,t,d,{k:round(x[0],3) for k,x in mv.items()}))
print('value after the move if the new tile is a 2, and if it is a 4 (2 by 4 strip, build the 128, best play):')
for k,v in sorted(D.items(),key=lambda x:-len(x[1])):
    a=np.array(v); print(f"   {k:44s} {len(a):6d} moves: a 2 gives {a[:,0].mean():.3f}, a 4 gives {a[:,1].mean():.3f} (the 4 costs {100*(a[:,0].mean()-a[:,1].mean()):.1f} points)")
for k,v in cellcost.items(): print(f"   a 4 instead of a 2 landing in the {k}: {100*np.mean(v):+.1f} points on average")
print('merges that best play declines by a margin above 0.03:')
for g,t,d,m in declex: print('   ',o.fmt(t),'plays',d,m)
