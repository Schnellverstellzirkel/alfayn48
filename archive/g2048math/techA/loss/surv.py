# surv.py HEX...: exact survival over 1 and 4 new tiles (best play for survival, as luck's shield_surv) of every legal move
import sys
from functools import lru_cache
exec(open('/mnt/steamlibrary/g2048math/techA/loss/lfmake.py').read().split("K=int(sys.argv[2])")[0].split("import sys, struct")[1])
@lru_cache(maxsize=None)
def S(x,k):
    c=cells(x); emp=[i for i in range(16) if c[i]==0]; ne=len(emp)
    if ne>k: return 1.0
    if ne==0: return 0.0
    tot=0.0
    for i in emp:
        for e,p in ((1,0.9),(2,0.1)):
            b=x|(e<<(4*i)); best=0.0
            for d in 'LRUD':
                y=mv(b,d)
                if y!=b: best=max(best,1.0 if k==1 else S(y,k-1))
            tot+=p*best
    return tot/ne
for h in sys.argv[1:]:
    x=int(h,16); print(h,' '.join(f"{d}: S1 {S(mv(x,d),1):.3f} S4 {S(mv(x,d),4):.3f}" for d in 'LRUD' if mv(x,d)!=x))
