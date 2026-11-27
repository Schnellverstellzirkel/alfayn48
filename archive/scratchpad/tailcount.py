# tail tables: number of fillings of n free cells (tiles below 2^g, no ceiling per cell) whose tile sum lies in a
# window below the goal sum 2^g (the free cells must build one more 2^g). Counted per window of tile sum.
import sys
def dist(n, g, S):
    vals=[0]+[1<<(d-1) for d in range(1,g)]   # half-sums
    dp=[0]*(S+1); dp[0]=1
    for _ in range(n):
        nd=[0]*(S+1)
        for s,c in enumerate(dp):
            if c:
                for v in vals:
                    if s+v<=S: nd[s+v]+=c
        dp=nd
    return dp
for (n,g,name) in [(12,11,"14 13 12 11 fixed"),(13,12,"14 13 12 fixed"),(14,13,"14 13 fixed"),(15,14,"14 fixed")]:
    top=1<<(g-1)            # half-sum of the goal tile
    S=top+48
    dp=dist(n,g,S)
    out=[]
    for w in (32,64,128,256,512,1024):   # window of TILE sum below the goal, plus 96 of tile sum above
        lo=top-w//2
        out.append("last %d: %.2e"%(w,sum(dp[lo:S+1])))
    print("%-20s n=%d  "%(name,n)+"  ".join(out))
