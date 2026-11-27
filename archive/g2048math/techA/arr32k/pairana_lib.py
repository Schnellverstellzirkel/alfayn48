from g import *
def pairs(b):
    c=cells(b); n=0
    for r in range(4):
        for k in range(4):
            v=c[4*r+k]
            if not v: continue
            if k<3 and c[4*r+k+1]==v: n+=1
            if r<3 and c[4*r+k+4]==v: n+=1
    return n
def spawn_min_pairs(a):
    c=cells(a); e=[i for i in range(16) if c[i]==0]
    return min(pairs(a|(v<<(4*i))) for i in e for v in (1,2)) if e else pairs(a)
