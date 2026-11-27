# vtpool.py OUT NG K: value trace along lost games. Lost games whose six-tile arrival has shape 2_3_4_5 (c6.txt), NG of them spread
# over the trace; afterstates of our moves at dl = 0..60 step 4 moves before death and every 24 moves further back to the arrival.
# Writes points.txt (j game dl sum afterstate) and pool.bin with K copies each (board-major).
import sys, numpy as np
out,NG,K=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
L=[l.split() for l in open('c6.txt') if l.split()[1]=='0' and l.split()[5]=='2_3_4_5']
sel=[L[int(i)] for i in np.linspace(0,len(L)-1,NG)]
d=np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
P_=[]
for l in sel:
    gi=int(l[0]); g=d[st[gi]:z[gi]]; X=g[1::2]; G=g[0::2]; ka=len(G)-1-int(l[2]); nx=len(X)
    while nx>0 and int(X[nx-1])==0: nx-=1
    D=list(range(0,61,4))+list(range(72,nx-ka,24))
    for dl in D:
        k=nx-1-dl
        if k<ka: continue
        x=int(X[k]); s=sum(1<<((x>>(4*i))&15) for i in range(16) if (x>>(4*i))&15)
        P_.append((gi,dl,s,x))
with open(f'{out}/points.txt','w') as f:
    for j,p in enumerate(P_): f.write(f"{j} {p[0]} {p[1]} {p[2]} {p[3]:016x}\n")
np.repeat(np.array([p[3] for p in P_],dtype='<u8'),K).tofile(f'{out}/pool.bin')
print(len(sel),"games",len(P_),"points",len(P_)*K,"rollouts")
