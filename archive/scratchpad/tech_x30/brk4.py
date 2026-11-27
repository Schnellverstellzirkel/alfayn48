# techniques agent A 2026-11-23: temporary chain breaks in our own play (rung-4 traces). After each of our moves,
# the K largest tiles (by value, ties: skip the board) form a chain if each is next to the following one.
# Per tile-sum band: share of afterstates with one or more links broken, which link, empty cells at the break,
# moves until the repair, and the win rate of games with and without breaks in the band.
import numpy as np, glob, sys, collections
K=int(sys.argv[1]); files=sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))[:int(sys.argv[2])]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
BANDS=[(8192,16384),(16384,20480),(20480,28672),(28672,30720),(30720,32256),(32256,32768)]
def band(s):
    for i,(a,b) in enumerate(BANDS):
        if a<=s<b: return i
    return None
st_n=collections.Counter(); st_b=collections.Counter(); link=collections.defaultdict(collections.Counter); emp=collections.defaultdict(collections.Counter)
dur=collections.defaultdict(collections.Counter); gb=collections.defaultdict(lambda:[[0,0],[0,0]])
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s[0]!=s[1] or s[0]>64: continue
        A=c[1::2]; sA=s[1::2]; won=bool(c.max()>=15); seen=set(); vis=set(); since=None; cur=0
        o=np.argsort(-A,axis=1,kind='stable')[:,:K+1]
        for t in range(len(A)):
            bi=band(sA[t])
            if bi is None: cur=0; since=None; continue
            vis.add(bi); row=A[t]; top=o[t,:K]; vals=row[top]
            if len(set(vals))<K or (K<16 and row[o[t,K]]==vals[-1]): continue
            br=[i+1 for i in range(K-1) if abs(top[i]//4-top[i+1]//4)+abs(top[i]%4-top[i+1]%4)!=1]
            st_n[bi]+=1; nb=len(br)
            if nb: st_b[bi]+=1
            if nb and cur==0:
                link[bi][tuple(br)]+=1; emp[bi][min(int((row==0).sum()),6)]+=1; since=t; seen.add(bi)
            if nb==0 and cur and since is not None: dur[bi][min(t-since,30)]+=1
            cur=nb
        for bi in vis:
            if bi in seen: gb[bi][1][int(won)]+=1
            else: gb[bi][0][int(won)]+=1
for bi,(a,b) in enumerate(BANDS):
    n=st_n[bi]
    if not n: continue
    d=dur[bi]; tot=sum(d.values()); quick=sum(v for k,v in d.items() if k<=3)
    G=gb[bi]
    print(f"{a}-{b}: afterstates {n}, with a broken link {100*st_b[bi]/n:.2f}% | breaks started {sum(link[bi].values())}, repaired within 3 moves {100*quick/max(tot,1):.0f}% of {tot}")
    print(f"   links broken (1 = top1-top2, ...): {link[bi].most_common(5)} | empty cells at the break: {sorted(emp[bi].items())}")
    print(f"   games with a break in the band: {sum(G[1])} won {100*G[1][1]/max(sum(G[1]),1):.1f}% | without: {sum(G[0])} won {100*G[0][1]/max(sum(G[0]),1):.1f}%")
