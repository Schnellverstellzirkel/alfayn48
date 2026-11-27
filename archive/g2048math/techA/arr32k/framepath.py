# framepath.py: for the lowest 200 and top 200 arrivals, is every board from 31744 to the arrival in uni8q's frame (its chain of
# tiles of 256 and more in a listed arrangement, content half-sum at most 160)? First board out of the frame, and the move into it.
import numpy as np, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from frame import inframe, SH
from g import *
A=[l.split() for l in open('arrivals.txt')]; A.sort(key=lambda x:float(x[3]))
def content_half(b):
    b=np.asarray(b,dtype=np.uint64); c=((b[:,None]>>SH)&np.uint64(15)).astype(np.int64); return np.where((c>0)&(c<8),1<<c,0).sum(1)//2
def path(x):
    seed,gi,k0,k31=int(x[0]),int(x[1]),int(x[6]),int(x[8]); B,Af,won=game(seed,gi)
    b=np.array(B[k31:k0+1],dtype=np.uint64); f=inframe(b)&(content_half(b)<=160)
    return B,Af,k31,k0,f
if __name__=='__main__':
    from collections import Counter
    for name,S in (('lowest 200',A[:200]),('top 200',A[-200:])):
        nout=0; firsts=Counter(); frac=[]; ex=[]
        for x in S:
            B,Af,k31,k0,f=path(x); frac.append(f.mean())
            if not f.all():
                nout+=1; j=int(np.flatnonzero(~f)[0]); k=k31+j; firsts[(tsum(B[k])//128)*128]+=1
                if len(ex)<6: ex.append((x[0],x[1],x[3],tsum(B[k-1]),which(B[k-1],Af[k-1]),grid(B[k-1]),grid(B[k])))
        print(f"== {name}: {nout} games leave the frame between 31744 and the arrival; mean share of boards in the frame {np.mean(frac):.4f}")
        print('   first board out of the frame, by tile sum (128 bins):',sorted(firsts.items()))
        for e in ex: print('  ',e[0],e[1],e[2],e[3],e[4],'|',e[5],'->',e[6])
