import collections, glob, numpy as np
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_casc/'
off=int(open(D+'p2_split.txt').read()); val={}
for f in glob.glob(D+'w_*.txt'):
    for l in open(f): k,v=l.split(); val[int(k)]=float(v)
mv=collections.defaultdict(lambda: [0.0,0,0,None,{}])
allb=np.fromfile(D+'p2.bin','<u8')
for l in open(D+'k2_meta.txt'):
    k,d,c,p,a=l.split(); e=mv[(int(k),int(d))]; e[1]+=1; e[3]=a; c=int(c)+off
    e[4][int(allb[c])]=val.get(c, 0.0)
    if c in val: e[0]+=float(p)*val[c]; e[2]+=1
meta=[l.split() for l in open(D+'p2_meta.txt')]
ent={'win':[], 'loss':[]}; cov={'win':[0,0],'loss':[0,0]}
band=lambda s: '256 step (32256-32511)' if s<32512 else '128 step (32512-32639)'
T=collections.defaultdict(lambda: dict(reg=0.0,spawn=0.0,n=0,cov=0,big=0))
for m in meta:
    k=int(m[0]); res=m[3]; o=int(m[4]); s=int(m[6]); b=int(m[7],16); b2=int(m[8],16)
    if o==0:
        cov[res][1]+=1
        if k in val: cov[res][0]+=1; ent[res].append(val[k])
    if res!='loss' or k not in val or b2==0: continue
    played=None
    for d in range(4):
        e=mv.get((k,d))
        if e is None: continue
        a=int(e[3],16); diff=[i for i in range(16) if (a>>(4*i))&15 != (b2>>(4*i))&15]
        if len(diff)==1 and (a>>(4*diff[0]))&15==0: played=d
    t=T[band(s)]; t['n']+=1
    if played is None: continue
    e=mv[(k,played)]
    full=[mv[(k,d)] for d in range(4) if (k,d) in mv and mv[(k,d)][2]==mv[(k,d)][1]]
    if e[2]<e[1] or not full: continue
    t['cov']+=1; best=max(x[0] for x in full); r=max(best-e[0],0); t['reg']+=r
    if r>0.05: t['big']+=1
    # spawn loss: the played move's value minus the next board's value (0 if the next board lies in no frame and the game dies)
    t['spawn']+=e[0]-e[4].get(b2,0.0)
for r in ent:
    v=np.array(ent[r]); print(f"{r} entries at 32256: {cov[r][0]} of {cov[r][1]} in a frame, mean {v.mean():.3f}, median {np.median(v):.3f}, below 0.5 {100*(v<0.5).mean():.1f}%")
for b,t in sorted(T.items()):
    print(f"{b}: lost-game steps {t['n']}, played move inside the frames {t['cov']}; move regret {t['reg']:.2f}, spawn loss {t['spawn']:.2f}, regret share {100*t['reg']/max(t['reg']+t['spawn'],1e-9):.1f}%, steps with regret over 0.05: {t['big']}")
