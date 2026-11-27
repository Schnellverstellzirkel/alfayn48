# Exact 2x4 sub-game under the frozen rows 14 13 12 10 / 6 7 8 9: region = rows 2 and 3 (cells 0-3 row 2, 4-7 row 3).
# Moves L, R, U (D would pull row 1 down and is left out). Goal: a 64 at (2,0), which merges up with the 64 at (1,0).
import sys
sys.setrecursionlimit(10000)
GOAL=6
def rl(r):
    t=[x for x in r if x]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(len(r)-len(o))
def move(s,d):
    if d=='L': return tuple(rl(s[0:4])+rl(s[4:8]))
    if d=='R': return tuple(rl(s[3::-1])[::-1]+rl(s[7:3:-1])[::-1])
    o=list(s)
    for c in range(4):
        a,b=s[c],s[c+4]
        if a==0: o[c],o[c+4]=b,0
        elif a==b: o[c],o[c+4]=a+1,0
    return tuple(o)
def goal(s): return any(s[c]==GOAL+c or (s[c]==0 and s[c+4]==GOAL+c) for c in range(4))  # a region tile equal to the row-1 tile above it merges up
M={}
def V(s):
    if goal(s): return 1.0
    v=M.get(s)
    if v is not None: return v
    best=0.0
    for d in 'LRU':
        a=move(s,d)
        if a!=s: best=max(best,Q(a))
    M[s]=best; return best
def Q(a):  # afterstate value: spawn 2 (0.9) or 4 (0.1) in an empty cell
    e=[i for i in range(8) if a[i]==0]; t=0.0
    for i in e:
        for v,p in ((1,0.9),(2,0.1)):
            b=list(a); b[i]=v; t+=p*V(tuple(b))
    return t/len(e)
def qs(s): return {d:(Q(move(s,d)) if move(s,d)!=s else None) for d in 'LRU'}
if __name__=='__main__':
    import time; t=time.time()
    s=(5,4,2,1,0,1,2,2); print(s, V(s), qs(s), len(M), time.time()-t)
