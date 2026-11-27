# exitcmp.py TRACE_A TRACE_B [T]: the first board that holds the tile 2^T (default 13) in each game of two traced runs:
# what is left on the board, where the large tiles stand, and how the games go on from there.
import numpy as np, sys, collections
T=int(sys.argv[3]) if len(sys.argv)>3 else 13
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
CORN=(0,3,12,15); NB=[[j for j in (i-4,i+4,i-1 if i%4 else -1,i+1 if i%4<3 else -1) if 0<=j<16] for i in range(16)]
def read(f):
    b=np.fromfile(f,dtype=np.uint64); z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1]); R=[]
    for s,e in zip(starts,z):
        if e<=s: continue
        won=cells(b[e-1]).count(14)>=2; ex=None
        for i in range(s,e):
            c=cells(b[i])
            if T in c: ex=(i-s,c); break
        R.append((won,ex,e-s))
    return R
for name,f in (('A',sys.argv[1]),('B',sys.argv[2])):
    R=read(f); n=len(R); made=[r for r in R if r[1] is not None]
    cs=[r[1][1] for r in made]
    tiles=np.array([16-c.count(0) for c in cs]); small=np.array([sum(1<<v for v in c if 0<v<T-1 and v<12) for c in cs])
    home=np.array([c.index(14) in CORN and any(c[j]==T for j in NB[c.index(14)]) for c in cs])
    won=np.array([r[0] for r in made]); mv=np.array([r[1][0] for r in made])
    print(f"{name} {f.split('/')[-1]}: {n} games, {100*len(made)/n:.2f}% make the {1<<T}, win {100*np.mean([r[0] for r in R]):.2f}%")
    print(f"   first board with it: tiles on the board mean {tiles.mean():.2f} (share with 6 or more: {100*np.mean(tiles>=6):.1f}%), sum of the other tiles under 4096 mean {small.mean():.1f}, moves to get there mean {mv.mean():.1f}")
    print(f"   16384 in a corner with the {1<<T} beside it: {100*home.mean():.2f}%; win rate after it: {100*won.mean():.2f}% (home {100*won[home].mean():.2f}%, not home {100*won[~home].mean() if (~home).any() else float('nan'):.2f}%)")
    for k in sorted(set(tiles))[:8]: print(f"      {k} tiles: {100*np.mean(tiles==k):5.1f}% of the games, win after {100*won[tiles==k].mean():.1f}%")
