# number of fillings of n free cells with tiles below 2^g (digit 0 = empty) and half-sum of the tiles <= S
import sys
from functools import lru_cache
def count(n, g, S):
    # polynomial DP over half-sum (units of 2): value of digit d>0 is 2^(d-1)
    vals=[0]+[1<<(d-1) for d in range(1,g)]
    dp=[0]*(S+1); dp[0]=1
    for _ in range(n):
        nd=[0]*(S+1)
        for s,c in enumerate(dp):
            if c:
                for v in vals:
                    if s+v<=S: nd[s+v]+=c
        dp=nd
    return sum(dp)
for (n,g) in [(12,11),(13,11),(13,12),(14,12),(11,10),(10,9),(9,8),(8,7)]:
    full=g**n
    row=[]
    for f in (1.0,1.125,1.25,1.5):
        S=int((1<<(g-1))*f)
        row.append("%.2f: %.3e"%(f,count(n,g,S)))
    print("n=%d g=%d  all %.3e | half-sum <= f*2^(g-1): "%(n,g,full)+"  ".join(row))
