# techfit.py VALS [STEP]: what each named technique feature of a move is worth, fitted on the exact values of the moves
# (each board is its own control: the value of a move minus the mean over the legal moves of that board)
import numpy as np, sys
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
step=int(sys.argv[2]) if len(sys.argv)>2 else 5
def cells(x): return [(x>>(4*i))&15 for i in range(16)]
def turn(c,s):
    o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=(q,r) if s&4 else (r,q)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            o[4*r2+c2]=c[4*r+q]
    return o
def line(l):
    t=[v for v in l if v]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(len(l)-len(o))
def move(c,d):
    o=[0]*16
    for k in range(4):
        idx=[4*k+j for j in range(4)] if d<2 else [4*j+k for j in range(4)]
        if d in (1,3): idx=idx[::-1]
        for i,v in zip(idx,line([c[i] for i in idx])): o[i]=v
    return o
NB=[[j for j in (i-4,i+4,i-1 if i%4 else -1,i+1 if i%4<3 else -1) if 0<=j<16] for i in range(16)]
def building(c):
    for v in range(14,0,-1):
        if c.count(v)!=1: return v
    return 0
NAMES=['one more empty cell','one more pair of equal tiles touching','a free cell next to the chain end','the largest working tile touches the chain end','a smaller tile touches the chain end and the largest working tile does not','each step of distance between the largest working tile and the chain end','a chain tile is off its place after the move','one more legal move afterwards','one more legal move that moves no chain tile','a small tile walled in by larger ones','a tile between two equal smaller ones (a b a)','roughness (sum of the gaps between touching small tiles)','the move makes the next chain tile','the two largest working tiles touch']
def feats(c,a,rung):
    f=[0.0]*len(NAMES)
    f[0]=a.count(0)
    small=[i for i in range(16) if 0<a[i]<=rung]
    f[1]=sum(1 for i in small for j in NB[i] if j>i and a[j]==a[i])
    tail=a.index(rung+1) if a.count(rung+1)==1 else None
    if tail is not None and small:
        w=max(a[i] for i in small); bi=[i for i in small if a[i]==w]
        f[2]=float(any(a[j]==0 for j in NB[tail]))
        badj=any(i in NB[tail] for i in bi); f[3]=float(badj)
        f[4]=float((not badj) and any(a[j] and a[j]<w for j in NB[tail]))
        f[5]=min(abs(i//4-tail//4)+abs(i%4-tail%4) for i in bi)
        rest=[i for i in small if a[i]<w]
        if rest:
            w2=max(a[i] for i in rest); f[13]=float(any(a[j]==w2 for i in bi for j in NB[i]))
    f[6]=float(any(v>rung and c.count(v)==1 and a.count(v)==1 and a.index(v)!=c.index(v) for v in range(rung+1,15)))
    legal=0; safe=0
    for d in range(4):
        m=move(a,d)
        if m!=a:
            legal+=1
            if all(m[i]==a[i] for i in range(16) if a[i]>rung): safe+=1
    f[7]=legal; f[8]=safe
    f[9]=sum(1 for i in small if all(a[j]>a[i] for j in NB[i]))
    sw=0
    for r in range(4):
        for L in ([4*r+k for k in range(4)],[4*k+r for k in range(4)]):
            for k in range(2):
                x,y,z=a[L[k]],a[L[k+1]],a[L[k+2]]
                if x and x==z and y>x and x<=rung: sw+=1
    f[10]=sw
    f[11]=sum(abs(a[i]-a[j]) for i in small for j in NB[i] if j>i and 0<a[j]<=rung)
    f[12]=float(rung<10 and a.count(rung)==1 and c.count(rung)==0)
    return f
X={9:[],8:[],7:[]}; Y={9:[],8:[],7:[]}; n=0
for ln,l in enumerate(open(sys.argv[1])):
    if ln%step: continue
    p=l.split(); k=int(p[0],16); m=[float(x) for x in p[2:6]]; sy=int(p[6]); c=turn(cells(k),sy); rung=building(c)
    if rung not in X: continue
    leg=[d for d in range(4) if m[d]>=0]
    if len(leg)<2 or max(m)<0.05: continue
    fs=[feats(c,move(c,d),rung) for d in leg]; ys=[m[d] for d in leg]
    mf=np.mean(fs,axis=0); my=np.mean(ys)
    for f,y in zip(fs,ys): X[rung].append(np.array(f)-mf); Y[rung].append(y-my)
    n+=1
print(n,'boards used')
for rung in (9,8,7):
    A=np.array(X[rung]); y=np.array(Y[rung])
    if len(y)<1000: continue
    sd=A.std(0); ok=sd>1e-9
    w=np.zeros(A.shape[1]); w[ok]=np.linalg.lstsq(A[:,ok],y,rcond=None)[0]
    r2=1-((y-A@w)**2).sum()/(y**2).sum()
    print(f"=== while building the {1<<rung}: {len(y)} moves; the features explain {100*r2:.0f}% of the differences between moves")
    for i in np.argsort(-np.abs(w*sd)):
        if ok[i]: print(f"   {NAMES[i]:82s} {100*w[i]:+7.2f} points of win chance")
np.save(S+'/techw.npy',w)
