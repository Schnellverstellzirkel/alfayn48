# veto.py VALS: offline test of the blunder check. Technique prices fitted on half of the games; on the other half the
# network's move is replaced when another move scores more by a margin. Exact regret before and after.
import numpy as np, sys
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
src=open(S+'/techfit.py').read()
exec(src.split("X={9:[],8:[],7:[]}")[0].replace("step=int(sys.argv[2]) if len(sys.argv)>2 else 5","step=1"))
V={}
for l in open(sys.argv[1]):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
b=np.fromfile(S+'/trace31744.bin',dtype=np.uint64); z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1]); ends=z
rows=[]   # (game, rung, played index in legal, legal values, feature rows)
for g,(s,e) in enumerate(zip(starts,ends)):
    s=int(s); e=int(e)
    for i in range(s,e-1,3):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c=turn(cells(k),sy); nx=turn(cells(int(b[i+1])),sy); rung=building(c)
        if rung not in (9,8,7): continue
        leg=[d for d in range(4) if m[d]>=0]
        if len(leg)<2 or v<0.05: continue
        played=None
        for d in leg:
            a=move(c,d); diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        rows.append((g,rung,leg.index(played),np.array([m[d] for d in leg]),np.array([feats(c,move(c,d),rung) for d in leg])))
print(len(rows),'boards with the network move, the exact move values and the features')
out={}
for rung in (9,8,7):
    tr=[r for r in rows if r[1]==rung and r[0]%2==0]; te=[r for r in rows if r[1]==rung and r[0]%2==1]
    A=np.concatenate([r[4]-r[4].mean(0) for r in tr]); y=np.concatenate([r[3]-r[3].mean() for r in tr])
    ok=A.std(0)>1e-9; w=np.zeros(A.shape[1]); w[ok]=np.linalg.lstsq(A[:,ok],y,rcond=None)[0]; out[rung]=w
    base=sum(r[3].max()-r[3][r[2]] for r in te); ng=len(set(r[0] for r in te))
    tech=sum(r[3].max()-r[3][int(np.argmax(r[4]@w))] for r in te)
    print(f"=== while building the {1<<rung}: test half, {len(te)} boards of {ng} games. Exact loss per 100 games: network's own moves {100*base/ng:.2f}; technique terms alone {100*tech/ng:.2f}")
    for th in (0.01,0.02,0.03,0.05,0.08,0.12):
        tot=0.0; sw=0; good=0
        for r in te:
            sc=r[4]@w; j=int(np.argmax(sc)); p=r[2]
            if sc[j]-sc[p]>th: sw+=1; good+= r[3][j]>r[3][p]; p=j
            tot+=r[3].max()-r[3][p]
        print(f"   overrule when another move is priced {100*th:.0f} points higher: {sw} moves changed ({100*good/max(sw,1):.0f}% for the better), loss {100*tot/ng:.2f}")
np.save(S+'/techw_all.npy',np.array([out[9],out[8],out[7]]))
