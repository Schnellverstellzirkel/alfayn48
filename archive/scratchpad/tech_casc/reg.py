import collections, numpy as np
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_casc/'
kv={}
for f in ('k7.txt','k8.txt'):
    for l in open(D+f): k,v=l.split(); kv[int(k)]=float(v)
pv={}
for f in ('v7.txt','v8.txt'):
    for l in open(D+f): k,v=l.split(); pv[int(k)]=float(v)
mv=collections.defaultdict(lambda: [0.0,0,0,None])  # (parent,move): sum p*v, n children, n covered, afterstate
for l in open(D+'kids_meta.txt'):
    k,d,c,p,a=l.split(); e=mv[(int(k),int(d))]; e[1]+=1; e[3]=a
    if int(c) in kv: e[0]+=float(p)*kv[int(c)]; e[2]+=1
meta=[l.split() for l in open(D+'pool_meta.txt') if ' loss ' in l]
games=collections.defaultdict(list)
for m in meta: games[(m[1],m[2])].append((int(m[4]),int(m[0]),int(m[7],16),int(m[5])))
tot=dict(reg=0.0,spawn=0.0,n=0,ncov=0,unc=0,neg=0,errsteps=0)
first=[]; regs=[]; perg=[]
for g,L in games.items():
    L.sort(); gr=gs=0.0
    for (o,k,b,left),(o2,k2,b2,_) in zip(L,L[1:]):
        if k not in pv: continue
        # played move: afterstate from which b2 is one spawn
        played=None
        for d in range(4):
            e=mv.get((k,d))
            if e is None: continue
            a=int(e[3],16); diff=[i for i in range(16) if (a>>(4*i))&15 != (b2>>(4*i))&15]
            if len(diff)==1 and (a>>(4*diff[0]))&15==0: played=d
        if played is None: continue
        tot['n']+=1; e=mv[(k,played)]
        full=[mv[(k,d)] for d in range(4) if (k,d) in mv and mv[(k,d)][2]==mv[(k,d)][1]]
        if e[2]<e[1]: tot['unc']+=1; continue
        tot['ncov']+=1
        best=max(x[0] for x in full); vp=e[0]; r=best-vp; vn=pv.get(k2,0.0)
        if r< -1e-4: tot['neg']+=1
        tot['reg']+=max(r,0); gr+=max(r,0); sp=vp-vn; tot['spawn']+=sp; gs+=sp
        if r>0.05: tot['errsteps']+=1; regs.append((left,round(best,3),round(vp,3)))
    perg.append((gr,gs))
print(f"steps {tot['n']}, played move fully in frames {tot['ncov']}, not {tot['unc']}; played move better than the frame best: {tot['neg']}")
print(f"summed over lost games: move regret {tot['reg']:.2f}, spawn loss {tot['spawn']:.2f}; regret share {100*tot['reg']/(tot['reg']+tot['spawn']):.1f}%")
print(f"steps with regret over 0.05: {tot['errsteps']}; moves before death of those: {sorted(r[0] for r in regs)[:40]}")
pg=np.array(perg); print(f"games with total regret over 0.1: {(pg[:,0]>0.1).sum()} of {len(pg)}; over 0.3: {(pg[:,0]>0.3).sum()}")
