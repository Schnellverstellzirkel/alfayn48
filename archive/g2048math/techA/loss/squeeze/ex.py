# ex.py: exact win probability (make 2^15) of near-final boards by memoized expectimax with a move cap; boards as 16 exponents.
import sys, functools, os
EMPTYWIN=int(os.environ.get('EMPTYWIN','4'))   # afterstates with this many empty cells count as won (the cascade has begun)
sys.setrecursionlimit(100000)
LN=[[[4*r+c for c in range(4)] for r in range(4)],[[4*r+c for c in range(3,-1,-1)] for r in range(4)],
    [[4*r+c for r in range(4)] for c in range(4)],[[4*r+c for r in range(3,-1,-1)] for c in range(4)]]
def mv(c,d):
    o=[0]*16
    for l in LN[d]:
        out=[]; merged=True
        for i in l:
            e=c[i]
            if e==0: continue
            if not merged and out[-1]==e: out[-1]=e+1; merged=True
            else: out.append(e); merged=False
        for j,i in enumerate(l): o[i]=out[j] if j<len(out) else 0
    return tuple(o)
@functools.lru_cache(maxsize=None)
def V(c,n):   # value of a board to move, n moves left in the cap
    if 15 in c: return 1.0
    if n==0: return 0.0
    best=0.0
    for d in range(4):
        a=mv(c,d)
        if a==c: continue
        best=max(best,A(a,n-1))
    return best
@functools.lru_cache(maxsize=None)
def A(a,n):   # afterstate: spawn
    z=[i for i in range(16) if a[i]==0]
    if 15 in a or len(z)>=EMPTYWIN: return 1.0
    s=0.0
    for i in z:
        for v,w in ((1,0.9),(2,0.1)):
            b=list(a); b[i]=v; s+=w*V(tuple(b),n)
    return s/len(z)
def parse(s):
    e={'.':0}; c=[]
    for t in s.replace('/',' ').split():
        c.append(0 if t=='.' else int(t).bit_length()-1)
    return tuple(c)
if __name__=='__main__':
    b=parse(sys.argv[1]); N="LRUD"
    for n in map(int,sys.argv[2].split(',')):
        r=[(N[d],round(A(mv(b,d),n-1),4)) for d in range(4) if mv(b,d)!=b]
        print("cap",n,"value",round(V(b,n),4),"moves",r)
