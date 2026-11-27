# hz.py TRACE OUT: last-stage death hazard per move by tile-sum band, all games (tech A failure study, 2026-11-24).
# For each band: moves spent there (won and lost games), deaths there, hazard = deaths per move, and the death sums of lost games.
import sys, numpy as np
won=[l.startswith('1') for l in open(sys.argv[2])]
E=[31744,32000,32256,32384,32512,32640,32704,32736,32752,32760,32764,32768,40000]
sh=np.arange(0,64,4,dtype=np.uint64); mv=np.zeros(len(E)-1); dd=np.zeros(len(E)-1); ds=[]
def game(g,w):
    if len(w)==0: return
    bs=w[0::2]; c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
    if s[-1]<31744 and not won[g]: return
    h=np.histogram(s,bins=E)[0]; mv[:]+=h
    if not won[g]: dd[np.searchsorted(E,s[-1],side='right')-1]+=1; ds.append(int(s[-1]))
f=open(sys.argv[1],'rb'); rest=np.zeros(0,dtype=np.uint64); g=0
while True:
    ch=np.fromfile(f,dtype=np.uint64,count=1<<22)
    if len(ch)==0: break
    a=np.concatenate([rest,ch]); z=np.flatnonzero(a==0); st=0
    for e in z: game(g,a[st:e]); g+=1; st=e+1
    rest=a[st:].copy()
for i in range(len(E)-1): print(f"sum {E[i]}-{E[i+1]-1}: moves {mv[i]:.0f} deaths {dd[i]:.0f} hazard per 1000 moves {1000*dd[i]/max(mv[i],1):.3f}")
ds=np.array(ds); print("lost-last death sums: n",len(ds)," share >=32736",(ds>=32736).mean().round(3)," >=32752",(ds>=32752).mean().round(3)," >=32760",(ds>=32760).mean().round(3)," >=32764",(ds>=32764).mean().round(3)," >=32768",(ds>=32768).mean().round(3))
u,cn=np.unique(ds[ds>=32740],return_counts=True); print("top death sums:",' '.join(f"{a}:{b}" for a,b in sorted(zip(u,cn),key=lambda x:-x[1])[:14]))
