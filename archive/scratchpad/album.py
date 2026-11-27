# album.py G VALS LO HI N [SEED]: moves of our player with a large exact regret, on boards with tile sum in [LO, HI), not counting the finishing move
import numpy as np, sys, random
src=open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/regret.py').read()
exec(src.split("NAME='LRUD'")[0].replace("G=int(sys.argv[1]); vals=sys.argv[2]; show=int(sys.argv[3]) if len(sys.argv)>3 else 0","G=int(sys.argv[1]); vals=sys.argv[2]"))
LO,HI,N=int(sys.argv[3]),int(sys.argv[4]),int(sys.argv[5]); random.seed(int(sys.argv[6]) if len(sys.argv)>6 else 1)
NAME='LRUD'
def tsum(c): return sum(1<<v for v in c if v)
blun=[]; tot=0.0; nm=0; per={}
for s,e in zip(starts,ends):
    s=int(s); e=int(e); won=cells(b[e-1]).count(14)>=2
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c=turn(cells(k),sy); nx=turn(cells(b[i+1]),sy); ts=tsum(c)
        if not (LO<=ts<HI): continue
        played=None
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        a=move(c,played); nm+=1
        if a.count(G)>=2: continue          # the finishing move: the adjacency rule of the table is too strict there
        r=v-m[played]; tot+=r
        if r>0.03: blun.append((r,i,played,int(np.argmax(m)),v,m,won,c,nx))
print(f"{nm} moves in the range, total regret {tot:.1f} wins, {len(blun)} moves above 0.03 carry {sum(x[0] for x in blun):.1f}")
# what kind of move is the blunder: does the best move or the played move displace a chain tile?
def chain_moved(c,d):
    a=move(c,d); return any(v>=G and c.count(v)==1 and a.count(v)==1 and a.index(v)!=c.index(v) for v in range(G,15))
kinds={}
for r,i,pl,be,v,m,won,c,nx in blun:
    k=('played moves a chain tile' if chain_moved(c,pl) else 'played keeps the chain')+', '+('best moves a chain tile' if chain_moved(c,be) else 'best keeps the chain')
    kinds[k]=kinds.get(k,[0,0.0]); kinds[k][0]+=1; kinds[k][1]+=r
for k,(n,r) in sorted(kinds.items(),key=lambda x:-x[1][1]): print(f"   {k}: {n} moves, regret {r:.1f}")
for r,i,pl,be,v,m,won,c,nx in random.sample(blun,min(N,len(blun))):
    print(f"regret {r:.3f} (value {v:.3f}) played {NAME[pl]} {m[pl]:.3f}, best {NAME[be]} {m[be]:.3f}, all {[round(x,3) for x in m]} {'won' if won else 'LOST'} sum {tsum(c)}")
    print('   ',fmt(c)); print('  played ->',fmt(move(c,pl))); print('  best   ->',fmt(move(c,be)))
