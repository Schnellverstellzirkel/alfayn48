import numpy as np, sys, collections
M='/mnt/steamlibrary/g2048math/pools/'
w=np.fromfile(M+'trace_f94_3ply_16384.bin',dtype=np.uint64)
z=np.flatnonzero(w==0); st=np.concatenate(([0],z[:-1]+1)); en=z
G=int(sys.argv[1]) if len(sys.argv)>1 else 7
# per board: exponents array (N,16)
E=np.zeros((len(w),16),dtype=np.int8)
for i in range(16): E[:,i]=(w>>np.uint64(4*i))&np.uint64(15)
S=np.where(E>0,1<<E.astype(np.int64),0).sum(1)
# breaks: sort chain tiles >= G descending; consecutive pairs (distinct ranks) must be adjacent on the board
pos=np.arange(16); R=pos//4; C=pos%4
def breaks(e):
    idx=[i for i in range(16) if e[i]>=G]
    idx.sort(key=lambda i:-e[i]); b=0
    for a,c in zip(idx,idx[1:]):
        if abs(R[a]-R[c])+abs(C[a]-C[c])!=1: b+=1
    return b
def corner(e):
    return int(e.argmax() in (0,3,12,15))
# sample every 10th board for speed
res=collections.defaultdict(lambda:[0,0]); onset=[]; ng=0; nd=0
prev=collections.Counter(); hz=collections.defaultdict(lambda:[0,0])
for a,b in zip(st,en):
    if b<=a: continue
    ng+=1; fs=S[b-1]; mx=E[b-1].max(); dead_mid = mx<15 and fs<31744
    L=b-a
    ks=list(range(0,L,10))
    br=[breaks(E[a+k]) for k in ks]
    for k,x in zip(ks,br):
        if S[a+k]>=31744: break
        rem=L-1-k
        dies=dead_mid and rem<=300
        hz[min(x,3)][0]+=1; hz[min(x,3)][1]+=int(dies)
    if dead_mid:
        nd+=1
        # breaks at offsets before death
        for off in (0,20,50,100,200,300,500,800):
            if off<L: res[off][0]+=1; res[off][1]+=int(breaks(E[b-1-off])>0)
        # onset: longest suffix with breaks>0 at the sampled points
        k=len(br)-1
        while k>=0 and br[k]>0: k-=1
        onset.append(L-1-ks[k+1] if k+1<len(ks) else 0)
print('G =',G,'|',ng,'games,',nd,'die below 31744')
for x in sorted(hz): n,d=hz[x]; print('  boards (every 10th, sum < 31744) with %d%s breaks: %7d (%.1f%%), game dies below 31744 within 300 moves: %.2f%%'%(x,'+' if x==3 else '',n,100*n/sum(v[0] for v in hz.values()),100*d/max(n,1)))
for off in sorted(res): n,d=res[off]; print('  lost games, %4d moves before the end: %d of %d have a break (%.0f%%)'%(off,d,n,100*d/n))
o=np.array(onset); print('  unbroken stretch of boards with a break before the death: median %d moves, quartiles %d %d, share over 100 moves %.0f%%, over 300 %.0f%%, zero %.0f%%'%(np.median(o),np.percentile(o,25),np.percentile(o,75),100*(o>100).mean(),100*(o>300).mean(),100*(o==0).mean()))
