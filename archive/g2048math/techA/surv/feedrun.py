# feed-run analysis (tech A 2026-11-23): on played boards in 26624..30719 that are not CUT/OFF, the snake frame of cutref.rs,
# LT = chain length (64 and up, strictly falling), LA = run of nonzero strictly falling tiles from the corner. Win rate by LA - LT
# (the feed run beyond the chain end) and by the slot after the chain end (empty, the needed E/2, smaller, other).
import numpy as np, sys, glob, collections, random
SN=[0,1,2,3,7,6,5,4,8,9,10,11,15,14,13,12]
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def syms(c):
    g=[c[i*4:i*4+4] for i in range(4)]; out=[]
    for t in range(2):
        m=g if t==0 else [list(r) for r in zip(*g)]
        for fv in range(2):
            m2=m if fv==0 else m[::-1]
            for fh in range(2):
                m3=m2 if fh==0 else [r[::-1] for r in m2]
                out.append([x for r in m3 for x in r])
    return out
def frame(c):
    mx=max(c); best=None
    for o in syms(c):
        if o[0]!=mx: continue
        s=[o[i] for i in SN]; lt=1
        while lt<16 and s[lt]>=6 and s[lt]<s[lt-1]: lt+=1
        la=1
        while la<16 and s[la]>0 and s[la]<s[la-1]: la+=1
        k=(lt,la,s[1:])
        if best is None or k>best[0]: best=(k,s)
    if best is None: return None
    (lt,la,_),s=best
    if lt>=16: return (lt,la,0,0,False)
    end=s[lt-1]; slot=s[lt]; need=end-1; cut=(need in c) and slot!=need
    return (lt,la,slot,need,cut)
random.seed(1); R=collections.defaultdict(lambda:[0,0])
files=sorted(glob.glob(sys.argv[1]))[:int(sys.argv[2])]
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]; B=g[0::2]
        if len(B)<10: continue
        mxs=[max(cells(int(b))) for b in B[-3:]]; won=max(mxs)>=15
        idx=[i for i in range(0,len(B),7)]
        for i in idx:
            c=cells(int(B[i])); s=sum(1<<x for x in c if x)
            if s<26624 or s>=30720: continue
            r=frame(c)
            if r is None: continue
            lt,la,slot,need,cut=r
            if cut: R['cut'][0]+=1; R['cut'][1]+=won; continue
            feed=min(la-lt,4); R[('feed',feed)][0]+=1; R[('feed',feed)][1]+=won
            sk='empty' if slot==0 else ('need' if slot==need else ('smaller' if slot<need else 'other'))
            R[('slot',sk)][0]+=1; R[('slot',sk)][1]+=won
            e=c.count(0); R[('slot',sk,'e<=2' if e<=2 else 'e>2')][0]+=1; R[('slot',sk,'e<=2' if e<=2 else 'e>2')][1]+=won
for k in sorted(R,key=str): n,w=R[k]; print(k,n,'%.2f'%(100*w/max(n,1)))
