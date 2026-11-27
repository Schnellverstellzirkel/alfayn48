# rungreg.py VALS: exact regret of our player's moves over the whole last stage, by the tile being built, with the kinds of the large errors
import numpy as np, sys
src=open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/regret.py').read()
sys.argv=[sys.argv[0],'8',sys.argv[1]]
exec(src.split("NAME='LRUD'")[0])
def building(c):
    for v in range(14,0,-1):
        if c.count(v)!=1: return v
    return 0
def chain_moved(c,d,G=10):
    a=move(c,d); return any(c.count(v)==1 and a.count(v)==1 and a.index(v)!=c.index(v) for v in range(G,15))
per={}; kinds={}; games=0; ent=[]
for s,e in zip(starts,ends):
    s=int(s); e=int(e); games+=1
    if int(b[s]) in V: ent.append(V[int(b[s])][0])
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c=turn(cells(k),sy); nx=turn(cells(b[i+1]),sy); played=None
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        r=v-m[played]; t=building(c); p=per.setdefault(t,[0,0.0,0,0.0]); p[0]+=1; p[1]+=r
        if r>0.03:
            p[2]+=1; p[3]+=r; be=int(np.argmax(m))
            kd=('our move displaces a tile of 1024 or more' if chain_moved(c,played) else 'our move keeps the large tiles')+' / '+('the best move displaces one' if chain_moved(c,be) else 'the best move keeps them')
            q=kinds.setdefault(kd,[0,0.0]); q[0]+=1; q[1]+=r
print(f"{games} games, exact value of their first board (mean) {np.mean(ent):.4f}")
tot=sum(p[1] for p in per.values())
print("tile being built | moves | regret in wins per 100 games | share | moves above 0.03 | their regret")
for t in sorted(per,reverse=True):
    n,r,nb,rb=per[t]; print(f"   {1<<t:5d} | {n:7d} | {100*r/games:6.2f} | {100*r/tot:4.1f}% | {nb:5d} | {100*rb/games:5.2f}")
print(f"   total regret {100*tot/games:.2f} wins per 100 games")
for k,(n,r) in sorted(kinds.items(),key=lambda x:-x[1][1]): print(f"   {k}: {n} moves, {100*r/games:.2f} wins per 100 games")
